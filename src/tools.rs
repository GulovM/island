//! Инструменты свёрнутого острова: превью скриншота, пипетка цвета и уведомление о заряде
//! Bluetooth-наушников.
//!
//! **Скриншот.** Клавиша скриншота (PrtSc, Win+Shift+S) «взводит» ожидание; следующее
//! изображение в буфере обмена в течение `SHOT_ARM` считается снимком. Миниатюра и PNG без
//! шифрования готовятся в фоновом потоке (файл во временной папке — его можно перетащить наружу),
//! затем под чёлкой появляется капсула: «Сохранить» (копия в «Изображения\Screenshots»),
//! «В быстрый доступ», × и перетаскивание миниатюры. Каждый снимок резервирует своё имя файла
//! (создание с `create_new`) и получает номер поколения: поздно закончивший старый снимок не подменит
//! новый и не тронет чужой файл. Временный файл удаляется, когда превью закрыли или сменили другим
//! тостом (если его не открыли и не перетащили), когда показан следующий снимок и при запуске.
//! Папку целиком чистит только запуск: во время работы удаляются лишь отслужившие файлы.
//!
//! **Пипетка.** Низкоуровневые хуки мыши и клавиатуры ставятся только на время выбора и только
//! когда её тост виден: движение мыши обновляет цвет, клик (его хук съедает) копирует `#RRGGBB`,
//! Esc или правый клик — отмена. Хуки снимаются, если тост пипетки сменился другим, при блокировке
//! сеанса и через `PICK_TIMEOUT_MS`. Что сделать, хуки сообщают через флаги в памяти процесса, а
//! `WM_PICK` лишь будит окно: чужое сообщение `WM_PICK` ничего не выберет и не запустит.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicU32, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use windows::Win32::Graphics::Gdi::{GetDC, GetPixel, ReleaseDC, CLR_INVALID};
use windows::Win32::System::SystemInformation::GetLocalTime;

use super::*;
use crate::live::{ShotHit, ShotPreview, Toast};

/// Сколько после клавиши скриншота ждать картинку в буфере обмена (выбор области может затянуться).
const SHOT_ARM: std::time::Duration = std::time::Duration::from_secs(60);
/// Максимальный размер миниатюры, физические пиксели (капсула ~88×48 при масштабе до 2×).
const THUMB_MAX: (u32, u32) = (176, 96);
/// Будит главное окно: у пипетки есть запросы в `PICK_REQ`. Параметры сообщения не читаются.
pub(crate) const WM_PICK: u32 = WM_APP + 9;
/// Запросы пипетки (биты `PICK_REQ`).
const PICK_MOVE: u32 = 1;
const PICK_TAKE: u32 = 2;
const PICK_CANCEL: u32 = 4;
const PICK_START: u32 = 8;
/// Таймер самозакрытия пипетки.
pub(crate) const PICK_TIMER: usize = 18;
const PICK_TIMEOUT_MS: u32 = 60_000;
/// Горячая клавиша пипетки (номер для `RegisterHotKey`).
pub(crate) const PICKER_HOTKEY_ID: i32 = 3;

/// Состояние инструментов в `App`.
#[derive(Default)]
pub(crate) struct Tools {
    /// До какого момента картинка в буфере считается скриншотом.
    shot_armed_until: Option<Instant>,
    /// Где нажали на миниатюру (пиксели окна): тянут наружу или просто кликают.
    shot_press: Option<(i32, i32)>,
    /// Копия текущего снимка в «Изображения\Screenshots», если её уже сделали.
    shot_saved: Option<PathBuf>,
    /// Временный файл текущего снимка открыли или перетащили наружу: не удалять его при закрытии
    /// превью (программа-получатель может читать его позже). Уберётся при следующем снимке или запуске.
    shot_keep: bool,
    /// Файл последнего показанного превью: его удалит следующее превью (если раньше не удалили).
    shot_current: Option<PathBuf>,
    /// Пипетка: последний показанный цвет.
    pick_rgb: u32,
}

impl Tools {
    /// Захват мыши потерян: нажатие на миниатюру больше не продолжится ни кликом, ни перетаскиванием.
    pub(crate) fn clear_shot_press(&mut self) {
        self.shot_press = None;
    }
}

// ---------- Скриншот: фоновая подготовка ----------

/// Номер поколения снимка: выдаётся, когда картинка пришла в буфер обмена (порядок снимков).
static SHOT_GEN: AtomicU64 = AtomicU64::new(1);
/// Готовое превью и номер последнего опубликованного поколения (он не сбрасывается, когда превью
/// забрали: поздний старый снимок не опубликуется поверх нового).
static SHOT_READY: Mutex<(u64, Option<ShotPreview>)> = Mutex::new((0, None));

/// Временная папка снимков для перетаскивания.
fn shot_dir() -> PathBuf {
    std::env::temp_dir().join("Kite Island Screenshots")
}

/// Очищает временную папку при запуске: превью прошлого сеанса уже нет, а потоки снимков ещё не
/// запущены. Во время работы папку целиком не чистим — там могут быть файлы ещё не опубликованных снимков.
pub(crate) fn clean_shots() {
    let Ok(rd) = std::fs::read_dir(shot_dir()) else { return };
    for e in rd.flatten() {
        let _ = std::fs::remove_file(e.path());
    }
}

/// Резервирует свободное имя в `dir`: «имя.png», затем «имя (2).png»… Файл создаётся сразу
/// (`create_new` — атомарно), поэтому два одновременных снимка не получат один путь.
fn reserve_path(dir: &Path, name: &str) -> Option<PathBuf> {
    let stem = name.strip_suffix(".png").unwrap_or(name);
    (1..1000).find_map(|n| {
        let p = if n == 1 { dir.join(name) } else { dir.join(format!("{stem} ({n}).png")) };
        std::fs::OpenOptions::new().write(true).create_new(true).open(&p).ok().map(|_| p)
    })
}

/// Публикует превью поколения `gen`, если оно новее уже опубликованного. `false` — опоздало.
fn publish_shot(slot: &mut (u64, Option<ShotPreview>), shot: ShotPreview) -> bool {
    if shot.key <= slot.0 {
        return false;
    }
    slot.0 = shot.key;
    slot.1 = Some(shot);
    true
}

/// «Скриншот 2026-11-30 14.05.12.png» по местному времени.
fn shot_file_name() -> String {
    // SAFETY: без аргументов, возвращает структуру по значению.
    let t = unsafe { GetLocalTime() };
    format!(
        "{} {:04}-{:02}-{:02} {:02}.{:02}.{:02}.png",
        crate::i18n::pick("Скриншот", "Screenshot"),
        t.wYear,
        t.wMonth,
        t.wDay,
        t.wHour,
        t.wMinute,
        t.wSecond
    )
}

/// Размер миниатюры, вписанной в `max` с сохранением пропорций (не меньше 1×1).
pub(crate) fn thumb_size(w: u32, h: u32, max: (u32, u32)) -> (u32, u32) {
    if w == 0 || h == 0 {
        return (1, 1);
    }
    let k = (max.0 as f64 / w as f64).min(max.1 as f64 / h as f64).min(1.0);
    (((w as f64 * k).round() as u32).max(1), ((h as f64 * k).round() as u32).max(1))
}

/// Уменьшение BGRA усреднением по прямоугольникам исходных пикселей (непрозрачная картинка).
pub(crate) fn downscale(w: u32, h: u32, px: &[u8], tw: u32, th: u32) -> Vec<u8> {
    let (w, h, tw, th) = (w as usize, h as usize, tw as usize, th as usize);
    let mut out = vec![255u8; tw * th * 4];
    if px.len() < w * h * 4 || tw == 0 || th == 0 {
        return out;
    }
    for ty in 0..th {
        let (y0, y1) = (ty * h / th, ((ty + 1) * h / th).max(ty * h / th + 1).min(h));
        for tx in 0..tw {
            let (x0, x1) = (tx * w / tw, ((tx + 1) * w / tw).max(tx * w / tw + 1).min(w));
            let mut acc = [0u64; 3];
            // Крупные снимки: по прямоугольнику берём не больше 8×8 точек — достаточно для миниатюры.
            let sy = ((y1 - y0) / 8).max(1);
            let sx = ((x1 - x0) / 8).max(1);
            let mut n = 0u64;
            for y in (y0..y1).step_by(sy) {
                let row = y * w * 4;
                for x in (x0..x1).step_by(sx) {
                    let o = row + x * 4;
                    acc[0] += px[o] as u64;
                    acc[1] += px[o + 1] as u64;
                    acc[2] += px[o + 2] as u64;
                    n += 1;
                }
            }
            let o = (ty * tw + tx) * 4;
            for c in 0..3 {
                out[o + c] = (acc[c] / n.max(1)) as u8;
            }
        }
    }
    out
}

/// Готовит снимок в фоне: PNG во временной папке и миниатюра. Результат забирает `take_ready_shot`.
fn prepare_shot(w: u32, h: u32, px: Vec<u8>) {
    let gen = SHOT_GEN.fetch_add(1, Ordering::Relaxed);
    let name = shot_file_name();
    let spawned = std::thread::Builder::new().name("island-shot".into()).spawn(move || {
        let dir = shot_dir();
        let _ = std::fs::create_dir_all(&dir);
        // Своё имя у каждого снимка: файл показанного сейчас превью и соседних потоков не трогаем.
        let Some(path) = reserve_path(&dir, &name) else {
            log::error("скриншот: не удалось создать файл во временной папке");
            return;
        };
        // SAFETY: WIC в этом потоке; `px` — w×h×4 байт из разбора DIB.
        let ok = unsafe {
            let _ = windows::Win32::System::Com::CoInitializeEx(None, windows::Win32::System::Com::COINIT_MULTITHREADED);
            crate::img::write_png(&path, w, h, &px).is_some()
        };
        if !ok {
            log::error("скриншот: не удалось сохранить PNG во временную папку");
            let _ = std::fs::remove_file(&path);
            return;
        }
        let (tw, th) = thumb_size(w, h, THUMB_MAX);
        let thumb = Arc::new(downscale(w, h, &px, tw, th));
        let shot = ShotPreview { key: gen, path: path.clone(), w, h, tw, th, thumb };
        let published = SHOT_READY.lock().is_ok_and(|mut r| publish_shot(&mut r, shot));
        if published {
            bg::notify();
        } else {
            // Пока кодировали, успел появиться более новый снимок.
            let _ = std::fs::remove_file(&path);
        }
    });
    if let Err(e) = spawned {
        log::error(&format!("скриншот: не удалось запустить поток: {e}"));
    }
}

/// Копирует снимок в «Изображения\Screenshots» (имя файла то же). `None` — не вышло.
fn save_copy(src: &Path) -> Option<PathBuf> {
    let dir = sys::pictures_dir()?.join("Screenshots");
    std::fs::create_dir_all(&dir).ok()?;
    let mut dst = dir.join(src.file_name()?);
    // Снимки в одну секунду: «… (2).png».
    let mut n = 2;
    while dst.exists() {
        let stem = src.file_stem()?.to_string_lossy().into_owned();
        dst = dir.join(format!("{stem} ({n}).png"));
        n += 1;
    }
    std::fs::copy(src, &dst).ok()?;
    Some(dst)
}

/// Открывает Проводник с выделенным файлом.
unsafe fn reveal(path: &Path) {
    let args = sys::wz(&format!("/select,\"{}\"", path.display()));
    ShellExecuteW(None, w!("open"), w!("explorer.exe"), PCWSTR(args.as_ptr()), PCWSTR::null(), SW_SHOWNORMAL);
}

// ---------- Пипетка: хуки ----------

static MOUSE_HOOK: AtomicIsize = AtomicIsize::new(0);
static KEY_HOOK: AtomicIsize = AtomicIsize::new(0);
/// Сообщение о движении мыши уже в очереди: следующие не шлём, пока главный поток его не разберёт.
static MOVE_PENDING: AtomicBool = AtomicBool::new(false);
/// Запросы пипетки от хуков и кнопок (биты `PICK_*`): их ставит только этот процесс.
static PICK_REQ: AtomicU32 = AtomicU32::new(0);

fn post_pick(kind: u32) {
    PICK_REQ.fetch_or(kind, Ordering::AcqRel);
    let main = MAIN_WND.with(|w| w.get());
    if !main.0.is_null() {
        // SAFETY: окно этого потока; только постановка сообщения в очередь.
        unsafe {
            let _ = PostMessageW(Some(main), WM_PICK, WPARAM(0), LPARAM(0));
        }
    }
}

/// Пипетка сейчас ждёт клика (хуки стоят).
pub(crate) fn picker_active() -> bool {
    MOUSE_HOOK.load(Ordering::Acquire) != 0
}

/// Просит главное окно открыть пипетку (плитка на вкладке Controls, меню трея).
pub(crate) fn request_picker() {
    post_pick(PICK_START);
}

unsafe extern "system" fn pick_mouse_hook(code: i32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    if code >= 0 {
        match wp.0 as u32 {
            WM_MOUSEMOVE => {
                if !MOVE_PENDING.swap(true, Ordering::AcqRel) {
                    post_pick(PICK_MOVE);
                }
            }
            // Нажатие съедаем целиком, чтобы клик не достался окну под курсором.
            WM_LBUTTONDOWN | WM_RBUTTONDOWN => return LRESULT(1),
            WM_LBUTTONUP => {
                post_pick(PICK_TAKE);
                return LRESULT(1);
            }
            WM_RBUTTONUP => {
                post_pick(PICK_CANCEL);
                return LRESULT(1);
            }
            _ => {}
        }
    }
    CallNextHookEx(None, code, wp, lp)
}

unsafe extern "system" fn pick_key_hook(code: i32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    if code >= 0 && (wp.0 as u32 == WM_KEYDOWN || wp.0 as u32 == WM_SYSKEYDOWN) {
        let vk = (*(lp.0 as *const KBDLLHOOKSTRUCT)).vkCode;
        if vk == VK_ESCAPE.0 as u32 {
            post_pick(PICK_CANCEL);
            return LRESULT(1);
        }
        if vk == VK_RETURN.0 as u32 {
            post_pick(PICK_TAKE);
            return LRESULT(1);
        }
    }
    CallNextHookEx(None, code, wp, lp)
}

/// Цвет экрана в точке курсора, `0xRRGGBB`.
unsafe fn color_under_cursor() -> Option<u32> {
    let mut p = POINT::default();
    GetCursorPos(&mut p).ok()?;
    let dc = GetDC(None);
    if dc.is_invalid() {
        return None;
    }
    let c = GetPixel(dc, p.x, p.y);
    ReleaseDC(None, dc);
    (c.0 != CLR_INVALID).then(|| {
        let v = c.0;
        ((v & 0xFF) << 16) | (v & 0xFF00) | ((v >> 16) & 0xFF)
    })
}

impl App {
    // ---------- Скриншот ----------

    /// Нажата клавиша скриншота: ближайшая картинка в буфере — снимок для превью.
    pub(crate) fn arm_shot_preview(&mut self) {
        if self.cfg.screenshot_preview {
            self.tools.shot_armed_until = Some(Instant::now() + SHOT_ARM);
        }
    }

    /// Ждём ли картинку скриншота в буфере обмена.
    pub(crate) fn shot_waiting(&self) -> bool {
        self.tools.shot_armed_until.is_some_and(|t| Instant::now() < t)
    }

    /// В буфер обмена пришла картинка. Если ждали скриншот — готовим превью.
    pub(crate) fn on_clipboard_shot(&mut self, w: u32, h: u32, px: &[u8]) {
        let armed = self.tools.shot_armed_until.take().is_some_and(|t| Instant::now() < t);
        if armed && self.cfg.screenshot_preview && w > 0 && h > 0 {
            prepare_shot(w, h, px.to_vec());
        }
    }

    /// Фоновый поток подготовил снимок: показать капсулу. `true` — нужен кадр.
    pub(crate) unsafe fn take_ready_shot(&mut self) -> bool {
        let Some(shot) = SHOT_READY.lock().ok().and_then(|mut r| r.1.take()) else { return false };
        if !self.cfg.screenshot_preview || !self.cfg.live_toasts || self.expanded || self.hidden || self.gfx.is_none() {
            // Показать негде — незачем и хранить незашифрованный снимок.
            let _ = std::fs::remove_file(&shot.path);
            return false;
        }
        // Новое превью заменяет старое: тост сменился (файл неоткрытого превью уходит), а файл
        // прошлого превью, если его открывали или перетаскивали, больше не нужен. Удаляем только его —
        // файлы потоков, которые ещё не опубликовали снимок, остаются.
        self.before_toast(Toast::Shot);
        if let Some(old) = self.tools.shot_current.take().filter(|p| *p != shot.path) {
            let _ = std::fs::remove_file(old);
        }
        self.tools.shot_current = Some(shot.path.clone());
        self.tools.shot_saved = None;
        self.tools.shot_press = None;
        self.tools.shot_keep = false;
        self.live.show_shot(shot);
        SetTimer(Some(self.hwnd), TOAST_TIMER, Toast::Shot.lifetime().as_millis() as u32, None);
        self.retarget();
        true
    }

    /// Что на капсуле превью под точкой окна `(px, py)` (пиксели окна).
    pub(crate) fn shot_hit(&self, px: i32, py: i32) -> Option<ShotHit> {
        if self.expanded {
            return None;
        }
        let p = (px as f32 / self.scale, py as f32 / self.scale);
        self.live.shot_hit(self.toast_rect(), p)
    }

    /// Нажатие на капсулу превью. `true` — нужен кадр.
    pub(crate) unsafe fn on_shot_down(&mut self, hit: ShotHit, x: i32, y: i32) -> bool {
        let Some(path) = self.live.shot().map(|s| s.path.clone()) else { return false };
        match hit {
            ShotHit::Close => {
                self.dismiss_toast();
            }
            ShotHit::Save => {
                let saved = self.saved_shot(&path);
                self.dismiss_toast();
                match saved {
                    Some(p) => reveal(&p),
                    None => log::error("скриншот: не удалось сохранить копию в «Изображения»"),
                }
            }
            ShotHit::Pin => {
                let saved = self.saved_shot(&path);
                self.dismiss_toast();
                match saved {
                    Some(p) => {
                        let added = self.tabs.add_quick(&[p.display().to_string()]);
                        dnd::set_full(self.tabs.quick_full());
                        self.show_drop_result(crate::dragdrop::result_msg(&added));
                    }
                    None => log::error("скриншот: не удалось сохранить копию для «Быстрого доступа»"),
                }
            }
            ShotHit::Thumb => self.tools.shot_press = Some((x, y)),
            ShotHit::Body => {}
        }
        true
    }

    /// Превью скриншота закрывается: временный файл удаляется, если его не открыли и не перетащили
    /// (сохранённые копии к этому моменту уже сделаны). Вызывается из `dismiss_toast` и `before_toast`.
    pub(crate) fn discard_shot_file(&mut self) {
        let Some(path) = self.live.shot().map(|s| s.path.clone()) else { return };
        if !self.tools.shot_keep {
            let _ = std::fs::remove_file(&path);
            if self.tools.shot_current.as_ref() == Some(&path) {
                self.tools.shot_current = None;
            }
        }
    }

    /// Вызывается прямо перед тем, как на месте текущего тоста появится `next`: превью скриншота,
    /// сменённое другим тостом, удаляет свой временный файл, а пипетка, чей тост сменился, сразу
    /// снимает хуки — чтобы следующий клик достался новому тосту или окну под курсором.
    pub(crate) unsafe fn before_toast(&mut self, next: Toast) {
        if !matches!(next, Toast::Shot) {
            self.discard_shot_file();
        }
        if !matches!(next, Toast::Picker { .. }) && picker_active() {
            self.stop_picker_hooks();
        }
    }

    /// Копия снимка в «Изображения\Screenshots» (одна на снимок, даже если нажать обе кнопки).
    fn saved_shot(&mut self, tmp: &Path) -> Option<PathBuf> {
        if let Some(p) = self.tools.shot_saved.as_ref().filter(|p| p.exists()) {
            return Some(p.clone());
        }
        let p = save_copy(tmp)?;
        self.tools.shot_saved = Some(p.clone());
        Some(p)
    }

    /// Мышь двигается с нажатой миниатюрой: дальше `DRAG_SLOP` — перетаскивание файла наружу.
    /// `true` — капсулу нужно перерисовать (подсветка кнопок под курсором).
    pub(crate) unsafe fn on_shot_move(&mut self) -> bool {
        let Some(shot) = self.live.shot() else {
            self.tools.shot_press = None;
            return false;
        };
        let Some((px, py)) = self.tools.shot_press else { return true };
        let mut p = POINT::default();
        if GetCursorPos(&mut p).is_err() {
            return true;
        }
        let moved = ((p.x - self.win_x - px) as f32).hypot((p.y - self.win_y - py) as f32);
        if moved > 6.0 * self.scale {
            self.tools.shot_press = None;
            let file = shot.path.display().to_string();
            // Получатель может читать файл и после отпускания — оставляем до следующего снимка.
            self.tools.shot_keep = true;
            let _ = KillTimer(Some(self.hwnd), TOAST_TIMER);
            self.run_drag_out(dnd::Out::Files(vec![file]));
            self.dismiss_toast();
        }
        true
    }

    /// Кнопку отпустили: клик по миниатюре без перетаскивания открывает снимок.
    pub(crate) unsafe fn on_shot_up(&mut self) -> bool {
        if self.tools.shot_press.take().is_none() {
            return false;
        }
        // Отпустили там же, на миниатюре (а не увели курсор с неё).
        let mut p = POINT::default();
        if GetCursorPos(&mut p).is_err() || self.shot_hit(p.x - self.win_x, p.y - self.win_y) != Some(ShotHit::Thumb) {
            return false;
        }
        let Some(path) = self.live.shot().map(|s| s.path.clone()) else { return false };
        self.hover_suppress_until = Some(Instant::now() + std::time::Duration::from_millis(800));
        // Снимок открыт в просмотрщике — файл должен остаться.
        self.tools.shot_keep = true;
        self.dismiss_toast();
        sys::open(&path.display().to_string());
        true
    }

    // ---------- Пипетка ----------

    /// Включает пипетку; повторный вызов (та же горячая клавиша) её закрывает. `true` — нужен кадр.
    pub(crate) unsafe fn start_picker(&mut self) -> bool {
        if picker_active() {
            return self.cancel_picker();
        }
        if self.hidden {
            return false;
        }
        if self.expanded {
            self.collapse_after_action();
        }
        // Сначала тост: если его не показать (уведомления выключены, полоска), невидимая пипетка
        // не должна перехватывать клики — хуки тогда не ставим вовсе.
        self.tools.pick_rgb = color_under_cursor().unwrap_or(0);
        if !self.show_toast(Toast::Picker { rgb: self.tools.pick_rgb, done: false }) {
            log::info("пипетка: тост не показать — пипетка не включена");
            return false;
        }
        let hinst = GetModuleHandleW(None).ok().map(HINSTANCE::from);
        let mouse = SetWindowsHookExW(WH_MOUSE_LL, Some(pick_mouse_hook), hinst, 0);
        let key = SetWindowsHookExW(WH_KEYBOARD_LL, Some(pick_key_hook), hinst, 0);
        let (mouse, key) = match (mouse, key) {
            (Ok(m), Ok(k)) => (m, k),
            (m, k) => {
                log::error("пипетка: не удалось поставить хуки мыши и клавиатуры");
                for h in [m, k].into_iter().flatten() {
                    let _ = UnhookWindowsHookEx(h);
                }
                self.dismiss_toast();
                return false;
            }
        };
        MOUSE_HOOK.store(mouse.0 as isize, Ordering::Release);
        KEY_HOOK.store(key.0 as isize, Ordering::Release);
        MOVE_PENDING.store(false, Ordering::Release);
        // Запросы прошлой пипетки к новой не относятся.
        PICK_REQ.store(0, Ordering::Release);
        // Без таймера самозакрытия хуки могли бы остаться надолго — тогда пипетку не включаем.
        if SetTimer(Some(self.hwnd), PICK_TIMER, PICK_TIMEOUT_MS, None) == 0 {
            log::error("пипетка: не удалось завести таймер самозакрытия");
            self.stop_picker_hooks();
            self.dismiss_toast();
            return false;
        }
        true
    }

    /// Снимает хуки пипетки (если стоят).
    pub(crate) unsafe fn stop_picker_hooks(&mut self) {
        let _ = KillTimer(Some(self.hwnd), PICK_TIMER);
        for slot in [&MOUSE_HOOK, &KEY_HOOK] {
            let h = slot.swap(0, Ordering::AcqRel);
            if h != 0 {
                let _ = UnhookWindowsHookEx(HHOOK(h as *mut _));
            }
        }
    }

    /// `WM_PICK`: разбирает запросы пипетки из `PICK_REQ` (параметры сообщения не читаются).
    /// `true` — нужен кадр.
    pub(crate) unsafe fn on_pick(&mut self) -> bool {
        let req = PICK_REQ.swap(0, Ordering::AcqRel);
        if req & PICK_MOVE != 0 {
            MOVE_PENDING.store(false, Ordering::Release);
        }
        if req & PICK_START != 0 {
            return self.start_picker();
        }
        if !picker_active() || req == 0 {
            return false;
        }
        // Тост пипетки сменился другим (громкость, уведомление): клик больше не про цвет — отпускаем ввод.
        if !self.live.picking() {
            self.stop_picker_hooks();
            return false;
        }
        if req & PICK_CANCEL != 0 {
            return self.cancel_picker();
        }
        if req & PICK_TAKE == 0 {
            let Some(rgb) = color_under_cursor() else { return false };
            if rgb == self.tools.pick_rgb {
                return false;
            }
            self.tools.pick_rgb = rgb;
            self.live.show(Toast::Picker { rgb, done: false });
            return true;
        }
        // Клик (или Enter): берём цвет под курсором.
        let rgb = color_under_cursor().unwrap_or(self.tools.pick_rgb);
        self.stop_picker_hooks();
        let hex = format!("#{rgb:06X}");
        if !sys::set_clipboard_text(self.hwnd, &hex) {
            log::error("пипетка: не удалось записать цвет в буфер обмена");
        }
        // Свои записи в буфер слушатель пропускает — в историю кладём сами.
        self.tabs.on_clipboard(hex);
        self.dismiss_toast();
        self.show_toast(Toast::Picker { rgb, done: true });
        true
    }

    /// Закрывает пипетку без выбора (Esc, правый клик, таймаут). `true` — нужен кадр.
    pub(crate) unsafe fn cancel_picker(&mut self) -> bool {
        self.stop_picker_hooks();
        if self.live.picking() {
            return self.dismiss_toast();
        }
        false
    }

    // ---------- Наушники ----------

    /// Подключились наушники с известным зарядом: короткое уведомление. `true` — нужен кадр.
    pub(crate) unsafe fn show_headset(&mut self, name: String, percent: u8) -> bool {
        if !self.cfg.headset_battery || !self.cfg.live_toasts || self.expanded || self.hidden || self.gfx.is_none() || self.live.alert() {
            return false;
        }
        let t = Toast::Headset { percent };
        if self.stripped() {
            return false;
        }
        self.before_toast(t);
        self.live.show_headset(name, percent);
        SetTimer(Some(self.hwnd), TOAST_TIMER, t.lifetime().as_millis() as u32, None);
        self.retarget();
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn thumb_keeps_aspect_and_never_upscales() {
        assert_eq!(thumb_size(1920, 1080, (176, 96)), (171, 96));
        assert_eq!(thumb_size(1080, 1920, (176, 96)), (54, 96));
        assert_eq!(thumb_size(100, 50, (176, 96)), (100, 50));
        assert_eq!(thumb_size(0, 10, (176, 96)), (1, 1));
        assert_eq!(thumb_size(5000, 2, (176, 96)), (176, 1));
    }

    #[test]
    fn downscale_averages_blocks() {
        // 2×2: чёрный, белый / белый, чёрный → одна серая точка.
        let px = [0, 0, 0, 255, 255, 255, 255, 255, 255, 255, 255, 255, 0, 0, 0, 255];
        let out = downscale(2, 2, &px, 1, 1);
        assert_eq!(&out[..3], &[127, 127, 127]);
        assert_eq!(out[3], 255);
        // Короткий буфер не паникует.
        assert_eq!(downscale(4, 4, &px, 2, 2).len(), 16);
    }

    fn shot(key: u64) -> ShotPreview {
        ShotPreview { key, path: PathBuf::from(format!("{key}.png")), w: 1, h: 1, tw: 1, th: 1, thumb: Arc::new(vec![0; 4]) }
    }

    #[test]
    fn late_older_screenshot_never_replaces_newer() {
        let mut slot = (0, None);
        assert!(publish_shot(&mut slot, shot(2)));
        // Поколение 1 закончило кодирование позже — не публикуется.
        assert!(!publish_shot(&mut slot, shot(1)));
        assert_eq!(slot.1.as_ref().map(|s| s.key), Some(2));
        // Превью забрали — номер остаётся, старое всё так же не проходит.
        slot.1 = None;
        assert!(!publish_shot(&mut slot, shot(1)));
        assert!(publish_shot(&mut slot, shot(3)));
    }

    #[test]
    fn reserve_path_never_hands_out_the_same_name_twice() {
        let dir = std::env::temp_dir().join(format!("island-test-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        // Без записи в файл между вызовами: имя занято уже самим резервированием.
        let first = reserve_path(&dir, "Скриншот 1.png").unwrap();
        let second = reserve_path(&dir, "Скриншот 1.png").unwrap();
        assert_eq!(first, dir.join("Скриншот 1.png"));
        assert_eq!(second, dir.join("Скриншот 1 (2).png"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn shot_name_is_a_png_without_path_separators() {
        let n = shot_file_name();
        assert!(n.ends_with(".png"));
        assert!(!n.contains(['/', '\\', ':']));
    }
}
