//! Вкладка Controls: Wi-Fi, Bluetooth, звук, ночной свет (ярлык в Параметры), тёмная тема,
//! громкость, медиаплеер. Раскладка снята с макета 1:1 (панель 400×242).
//! Медленные вызовы (WinRT, COM) идут в фоновом потоке `bg`; здесь только снимок состояния.

use std::time::{Duration, Instant};

use windows::Win32::Graphics::Direct2D::Common::D2D1_COLOR_F;

use crate::anim::Spring;
use crate::bg::{self, Cmd, DevItem, ListKind, Media, Timeline};
use crate::sys;
use crate::ios::SysColor;
use crate::ui::{hue, icon, ios_green, ios_slider_fill, mix, on_color, slider_fill, Align, Canvas, Chevron, Rect, Submit, Ui, chip_bg, dim, ink, txt, WHITE};

use super::grid::{Grid, Item};
use super::layout::{sz, Size, HIDDEN, Spec, TabSpec, CELL, GAP, TALL, WIDE};
use super::{id, CONTROLS};

/// Сколько после перетаскивания слайдера не принимать громкость из снимка (иначе ползунок дёргается).
const HOLD: Duration = Duration::from_millis(250);
/// Сколько после клика по плитке радио удерживать выбранное состояние, пока Windows переключает драйвер.
const RADIO_HOLD: Duration = Duration::from_millis(2000);

// Номера виджетов в `SPEC` (они же биты маски недоступных виджетов).
const WIFI: usize = 0;
const BLUETOOTH: usize = 1;
const AUDIO: usize = 2;
const NIGHT: usize = 3;
const DARK: usize = 4;
const VOLUME: usize = 5;
const BRIGHTNESS: usize = 6;
const MEDIA: usize = 7;
const AIRPLANE: usize = 8;
const SAVER: usize = 9;
/// Перенесена со «Статистики»: там широкая карточка раздвигала сетку до 12 колонок.
const BATTERY: usize = 10;
const DND: usize = 11;
/// Пипетка цвета: плитка запускает выбор цвета на экране (сам выбор — в `tools`).
const PICKER: usize = 12;

/// Высота формы ввода пароля и минимально желаемая высота при расширении очень низкого острова.
const LIST_H: f32 = 116.0;
/// Минимальная высота адаптируемого списка устройств (шапка + строка + полоса прокрутки),
/// при которой остров не удлиняется ради оверлея.
const MIN_LIST_H: f32 = 48.0;
/// ID ползунка и кнопки звука строки микшера — от ключа программы, а не от номера строки: когда
/// программа пропадает из списка, начатое перетаскивание не переходит на соседнюю строку.
fn mixer_ids(key: &str) -> (u32, u32) {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    key.hash(&mut h);
    // Верхняя половина номеров вкладки (0x8000..0xFFFF) свободна; чётный — ползунок, нечётный — кнопка.
    let base = 0x8000 | (((h.finish() as u32) & 0x3FFF) << 1);
    (id(CONTROLS, base), id(CONTROLS, base | 1))
}

/// Микшер в списке «Аудио»: высота заголовка «ПРИЛОЖЕНИЯ» и строки программы.
const MIX_HEAD: f32 = 20.0;
const MIX_ROW: f32 = 24.0;

/// Плитки: значок (1×1), компактная и широкие плитки с подписью.
static TILE: [Size; 4] = [sz(1, 1), sz(2, 1), sz(3, 1), sz(4, 1)];
/// Ползунки: длина произвольная — лёжа от 2 ячеек до ширины острова, стоя от 2 ячеек до высоты
/// сетки (ширина — одна ячейка). По умолчанию лёжа 3×1 (второй размер списка).
static SLIDER: [Size; 2] = [sz(WIDE + 2, 1), sz(1, TALL + 2)];
/// Плеер: высота 2 ячейки (или полоса в один ряд), ширина произвольная — от 3 (4 у полосы) ячеек
/// до ширины острова. По умолчанию 3×2 (первый размер списка).
static PLAYER: [Size; 2] = [sz(WIDE + 3, 2), sz(WIDE + 4, 1)];
/// Батарея: 1×1 (кольцо 48×48) и 2×1 (карточка 104×48 со значком батареи).
static BATTERY_SIZES: [Size; 2] = [sz(1, 1), sz(2, 1)];

/// Сетка вкладки: до 10 колонок и 6 рядов крупных ячеек (шаг CELL=56, зазор GAP=8; рядов до 5 — под список устройств). По умолчанию в первом
/// ряду три плитки по 2 ячейки, во втором — две по 3, ниже плеер 3×2 и два ползунка 3×1 рядом с ним.
///
/// Статический `min_rows = 1` задаёт компактный размер при скрытых виджетах или пустой вкладке.
/// Выпадающий список устройств LIST_H = 116 px запрашивает место динамически через `overlay_rows`.
pub static SPEC: TabSpec = TabSpec {
    cols: 10,
    rows: 6,
    min_cols: 2,
    min_rows: 1,
    specs: &[
        Spec { key: "wifi", title: "Wi-Fi", sizes: &TILE, size: 1, col: 0, row: 0 },
        Spec { key: "bluetooth", title: "Bluetooth", sizes: &TILE, size: 1, col: 2, row: 0 },
        Spec { key: "audio", title: "Аудио", sizes: &TILE, size: 1, col: 4, row: 0 },
        Spec { key: "night", title: "Ночной свет", sizes: &TILE, size: 2, col: 0, row: 1 },
        Spec { key: "dark", title: "Тёмная тема", sizes: &TILE, size: 2, col: 3, row: 1 },
        Spec { key: "volume", title: "Громкость", sizes: &SLIDER, size: 1, col: 3, row: 2 },
        Spec { key: "brightness", title: "Яркость", sizes: &SLIDER, size: 1, col: 3, row: 3 },
        Spec { key: "media", title: "Плеер", sizes: &PLAYER, size: 0, col: 0, row: 2 },
        Spec { key: "airplane", title: "Режим полёта", sizes: &TILE, size: 1, col: 0, row: HIDDEN },
        Spec { key: "saver", title: "Энергосбережение", sizes: &TILE, size: 1, col: 0, row: HIDDEN },
        Spec { key: "battery", title: "Батарея", sizes: &BATTERY_SIZES, size: 0, col: 0, row: HIDDEN },
        Spec { key: "dnd", title: "Не беспокоить", sizes: &TILE, size: 1, col: 0, row: HIDDEN },
        Spec { key: "picker", title: "Пипетка", sizes: &TILE, size: 1, col: 0, row: HIDDEN },
    ],
};

/// Вычисляет дополнительное число рядов сетки для выпадающего списка устройств.
/// Если над или под виджетом-источником уже помещается хотя бы `min_h` px (с зазором `GAP`),
/// остров не удлиняется (`0`). Иначе расширяется под список высотой не меньше `LIST_H`.
#[inline]
pub fn controls_overlay_rows(base_h: f32, anchor_top: f32, anchor_bot: f32, min_h: f32) -> u8 {
    let space_above = (anchor_top - GAP).max(0.0);
    let space_below = (base_h - (anchor_bot + GAP)).max(0.0);
    if space_above >= min_h || space_below >= min_h {
        return 0;
    }
    let needed = anchor_bot + 2.0 * GAP + min_h.max(LIST_H);
    (needed / CELL).ceil().max(0.0) as u8
}

/// Прозрачность выпадающего списка: пружина, которой у `Default` нет.
struct Fade(Spring);

impl Default for Fade {
    fn default() -> Self {
        Fade(Spring::unit(0.0, 420.0, 34.0))
    }
}

/// Аккумулятор и плавно доезжающий уровень заряда.
struct BatteryState {
    status: Option<sys::BatteryStatus>,
    /// Показываемый уровень заряда 0..1: плавно доезжает до реального (при показе вкладки заполняется с нуля).
    level: Spring,
}

impl Default for BatteryState {
    fn default() -> Self {
        // Опрос сразу: без него виджет считался бы недоступным до первого показа вкладки.
        let mut s = BatteryState {
            status: sys::battery_status(),
            level: Spring::unit(0.0, 70.0, 14.0),
        };
        s.aim_level();
        s
    }
}

impl BatteryState {
    /// Перечитывает состояние питания; `true` — что-то изменилось.
    fn poll(&mut self) -> bool {
        let next = sys::battery_status();
        let changed = next != self.status;
        self.status = next;
        self.aim_level();
        changed
    }

    /// Цель показываемого уровня — реальный заряд (пружина сама доедет до него).
    fn aim_level(&mut self) {
        if let Some(b) = self.status {
            self.level.target = f32::from(b.percent.min(100)) / 100.0;
        }
    }
}

fn state(on: bool) -> &'static str {
    if on {
        "Вкл"
    } else {
        "Выкл"
    }
}

/// Форматирует время в секундах в строку «M:SS» или «H:MM:SS».
fn format_time(secs: f32) -> String {
    if !secs.is_finite() || secs <= 0.0 {
        return "0:00".into();
    }
    let s = secs as u32;
    let h = s / 3600;
    let m = (s % 3600) / 60;
    let s = s % 60;
    if h > 0 {
        format!("{h}:{m:02}:{s:02}")
    } else {
        format!("{m}:{s:02}")
    }
}

/// Пересчитывает координату курсора `click_x` вдоль прогресс-бара шириной `bar_w` от `bar_x`
/// в позицию трека (в секундах) с зажимом в границы `min_seek` и `max_seek`.
#[cfg(test)]
fn seek_position(click_x: f32, bar_x: f32, bar_w: f32, dur: f32, min_seek: f32, max_seek: f32) -> f32 {
    Timeline { pos: 0.0, dur, min_seek, max_seek, can_seek: true }.seek_to(click_x, bar_x, bar_w)
}

/// Смещает позицию трека на `offset` секунд (например, −10.0 или +10.0) с зажимом в допустимые границы.
#[cfg(test)]
fn seek_relative(current_pos: f32, offset: f32, dur: f32, min_seek: f32, max_seek: f32) -> f32 {
    Timeline { pos: current_pos, dur, min_seek, max_seek, can_seek: true }.relative(offset)
}

#[derive(Default)]
pub struct Controls {
    wifi: bool,
    bluetooth: bool,
    /// Режим полёта: все радио выключены.
    airplane: bool,
    /// Режим энергосбережения; `None` — батареи нет, плитка скрыта.
    saver: Option<bool>,
    dark: bool,
    /// Ночной свет; `None` — запись в реестре незнакомая, переключать нельзя (плитка открывает Параметры).
    night: Option<bool>,
    /// Режим «Не беспокоить» (Focus Assist / Do Not Disturb).
    dnd: bool,
    muted: bool,
    volume: f32,
    hold_until: Option<Instant>,
    brightness: f32,
    bright_hold: Option<Instant>,
    wifi_hold: Option<(bool, Instant)>,
    bt_hold: Option<(bool, Instant)>,
    airplane_hold: Option<(bool, Instant)>,
    saver_hold: Option<(bool, Instant)>,
    dnd_hold: Option<(bool, Instant)>,
    rev: u64,
    media: Option<Media>,
    /// Защита от возврата ползунка трека назад сразу после перемотки.
    seek_hold: Option<Instant>,
    /// Ключ трека, на котором началось перетаскивание ползунка (отменяет перемотку при смене трека).
    seek_drag_key: Option<u64>,
    ssid: Option<String>,
    audio: Option<String>,
    /// Раскрытый выпадающий список (занимает место громкости и плеера).
    open: Option<ListKind>,
    list: Vec<DevItem>,
    /// Секунд с открытия списка Bluetooth (его обновляем реже: перечисление дорогое).
    open_ticks: u32,
    /// Сеть Wi-Fi, для которой вводится пароль (вместо списка показывается поле).
    join: Option<DevItem>,
    /// Последний введённый пароль короче 8 символов (подсказка под полем).
    short_key: bool,
    /// Какой список рисуется (и пока гаснет после закрытия) и насколько он проявлен.
    shown: Option<ListKind>,
    list_t: Fade,
    battery: BatteryState,
    /// Микшер под устройствами вывода в списке «Аудио»: громкость программ.
    apps: Vec<bg::AppVol>,
    /// Программа, чей ползунок только что тянули: до этого момента её громкость из снимка не берём.
    app_hold: Option<(String, Instant)>,
}

impl Controls {
    #[inline]
    fn list_widget(kind: ListKind) -> usize {
        match kind {
            ListKind::Wifi => WIFI,
            ListKind::Bluetooth => BLUETOOTH,
            ListKind::Audio => AUDIO,
        }
    }

    pub fn show(&mut self) -> bool {
        self.dark = sys::dark_mode();
        self.night = sys::night_light();
        self.saver = sys::energy_saver();
        self.battery.poll();
        self.seek_hold = None;
        self.seek_drag_key = None;
        self.list_t.0.target = 0.0;
        self.list_t.0.snap();
        bg::send(Cmd::Refresh);
        self.sync();
        true
    }

    /// Вкладка скрыта или её начали править: список закрывается.
    pub fn hide(&mut self) {
        self.open = None;
        self.shown = None;
        self.list_t.0.target = 0.0;
        self.list_t.0.snap();
        self.join = None;
        self.seek_hold = None;
        self.seek_drag_key = None;
        // При следующем показе батарея 2×2 снова заполняется с нуля до текущего заряда.
        self.battery.level.value = 0.0;
    }

    pub fn step(&mut self, dt: f32) {
        self.list_t.0.step(dt);
        self.battery.level.step(dt);
    }

    pub fn animating(&self) -> bool {
        !self.list_t.0.settled() || !self.battery.level.settled()
    }

    /// Открывает/закрывает список устройств по стрелке плитки.
    fn toggle(&mut self, kind: ListKind) {
        self.join = None;
        if self.open == Some(kind) {
            self.open = None;
        } else {
            self.open = Some(kind);
            self.list = bg::list(kind);
            self.apps = if kind == ListKind::Audio { bg::mixer_apps() } else { Vec::new() };
            self.open_ticks = 0;
            bg::send(Cmd::List(kind));
        }
    }

    pub fn poll(&mut self) -> bool {
        bg::send(Cmd::Tick);
        // Ночной свет могут переключить и из Windows (центр уведомлений, расписание): чтение реестра дешёвое.
        let night = sys::night_light();
        let night_changed = night != self.night;
        self.night = night;
        // Энергосбережение тоже переключается из Windows; чтение состояния питания дешёвое.
        let saver = sys::energy_saver();
        let saver_changed = if let Some((expected, until)) = self.saver_hold {
            if saver == Some(expected) || Instant::now() >= until {
                self.saver_hold = None;
                let changed = saver != self.saver;
                self.saver = saver;
                changed
            } else {
                false
            }
        } else {
            let changed = saver != self.saver;
            self.saver = saver;
            changed
        };
        // Заряд и подключение питания: тот же дешёвый вызов GetSystemPowerStatus.
        let battery_changed = self.battery.poll();
        if let Some(kind) = self.open {
            self.open_ticks += 1;
            if kind != ListKind::Bluetooth || self.open_ticks % 6 == 0 {
                bg::send(Cmd::List(kind));
            }
        }
        // Сообщение о подключении гаснет по времени — перерисовываем, пока оно есть.
        let status = self.open.is_some_and(|k| bg::status(k).is_some());
        // Прогресс трека двигается и между обновлениями снимка.
        night_changed || saver_changed || battery_changed || status || self.media.as_ref().is_some_and(|m| m.playing)
    }

    /// Забирает свежий снимок фонового потока. `true` — что-то изменилось.
    pub fn sync(&mut self) -> bool {
        self.sync_from(bg::snapshot())
    }

    fn sync_from(&mut self, s: bg::Snapshot) -> bool {
        if s.rev == self.rev {
            return false;
        }
        self.rev = s.rev;
        Self::sync_radio(&mut self.wifi, s.wifi, &mut self.wifi_hold);
        Self::sync_radio(&mut self.bluetooth, s.bluetooth, &mut self.bt_hold);
        Self::sync_radio(&mut self.airplane, s.airplane, &mut self.airplane_hold);
        Self::sync_radio(&mut self.dnd, Some(s.dnd_active), &mut self.dnd_hold);
        self.muted = s.muted;
        let holding = self.hold_until.is_some_and(|t| Instant::now() < t);
        if let (Some(v), false) = (s.volume, holding) {
            self.volume = v;
        }
        let holding = self.bright_hold.is_some_and(|t| Instant::now() < t);
        if let (Some(v), false) = (s.brightness, holding) {
            self.brightness = v;
        }
        // Позиция трека у приложений приходит неточной: пока трек тот же и расхождение мало,
        // оставляем свой отсчёт, иначе время дёргается назад-вперёд.
        // Если только что была перемотка — удерживаем установленную позицию, пока плеер применяет её.
        let seeking = self.seek_hold.is_some_and(|t| Instant::now() < t);
        self.media = match (s.media, self.media.take()) {
            (Some(mut new), Some(old)) if new.key == old.key => {
                // Браузер между опросами на миг отдаёт пустой таймлайн: без этого ползунок перемотки
                // пропадал через секунду после наведения. Пока трек тот же, держим последний известный.
                if new.dur <= 0.0 && old.dur > 0.0 {
                    new.dur = old.dur;
                    new.can_seek = old.can_seek;
                    new.min_seek = old.min_seek;
                    new.max_seek = old.max_seek;
                    new.pos = old.position_now();
                    new.at = Instant::now();
                }
                if seeking || (new.playing && old.playing && new.rate == old.rate && (new.position_now() - old.position_now()).abs() < 2.0) {
                    new.pos = old.pos;
                    new.at = old.at;
                }
                Some(new)
            }
            (new, _) => new,
        };
        self.ssid = s.ssid.filter(|id| !id.is_empty());
        if self.ssid.is_some() && self.wifi_hold.is_none() {
            self.wifi = true;
        }
        self.audio = s.audio;
        if let Some(kind) = self.open {
            self.list = bg::list(kind);
            if kind == ListKind::Audio {
                self.sync_apps(bg::mixer_apps());
            }
        }
        true
    }

    /// Берёт свежий список микшера, сохраняя значение ползунка, который пользователь только что тянул.
    fn sync_apps(&mut self, mut incoming: Vec<bg::AppVol>) {
        if let Some((key, until)) = &self.app_hold {
            if Instant::now() < *until {
                if let (Some(old), Some(new)) = (self.apps.iter().find(|a| &a.key == key), incoming.iter_mut().find(|a| &a.key == key)) {
                    new.volume = old.volume;
                    new.muted = old.muted;
                }
            } else {
                self.app_hold = None;
            }
        }
        self.apps = incoming;
    }

    fn sync_radio(dst: &mut bool, incoming: Option<bool>, hold: &mut Option<(bool, Instant)>) {
        if let Some((expected, until)) = *hold {
            if incoming == Some(expected) || Instant::now() >= until {
                *hold = None;
            } else {
                *dst = expected;
                return;
            }
        }
        if let Some(v) = incoming {
            *dst = v;
        }
    }

    /// Рисует вкладку: виджеты по сетке, а поверх них — выпадающий список устройств. `h` — высота
    /// панели (с полосой правки).
    pub unsafe fn draw(&mut self, ui: &mut Ui, cv: &Canvas, grid: &mut Grid, w: f32, h: f32) {
        let rows = self.prepare(grid);
        grid.set_overlay_rows(rows);
        let anchor = self.anchor(grid);
        let area = grid.area(w, h);
        let skip = [BRIGHTNESS, SAVER, BATTERY].iter().filter(|&&i| self.unavailable(i)).fold(0u32, |m, &i| m | 1 << i);
        // Виджеты под списком гаснут и не принимают нажатий (иначе они перехватят их у строк списка).
        let cover = self.cover(area, w, anchor);
        grid.draw(ui, cv, area, skip, |ui, cv, it| self.widget(ui, cv, it, cover));
        self.overlay(ui, cv, area, w, anchor);
    }

    /// Состояние списка устройств на кадр: сколько рядов сетки он дополнительно требует,
    /// если не помещается ни над виджетом-источником, ни под ним.
    /// Нужно и вкладке Controls, и собственным вкладкам, на которых лежат её плитки.
    pub fn prepare(&mut self, grid: &Grid) -> u8 {
        if let Some(kind) = self.open {
            self.shown = Some(kind);
        }
        self.list_t.0.target = if self.open.is_some() { 1.0 } else { 0.0 };
        if self.open.is_none() && self.list_t.0.settled() {
            self.shown = None;
        }
        let list_active = self.open.is_some() || (self.shown.is_some() && self.list_t.0.value > 0.0);
        if !list_active {
            return 0;
        }
        let base_win = grid.base_window();
        let Some((a_top, a_bot)) = self.shown.and_then(|k| grid.entry_y_span(Self::list_widget(k), base_win)) else {
            return 0;
        };
        let min_h = if self.join.is_some() { LIST_H } else { MIN_LIST_H };
        controls_overlay_rows(base_win.content_h(), a_top, a_bot, min_h)
    }

    /// Вертикальные границы виджета-источника текущего списка относительно `grid.window()`.
    pub fn anchor(&self, grid: &Grid) -> Option<(f32, f32)> {
        self.shown.and_then(|k| grid.entry_y_span(Self::list_widget(k), grid.window()))
    }

    /// Область, которую закрывает список; `None`, пока он не открыт.
    pub fn cover(&self, area: Rect, w: f32, anchor: Option<(f32, f32)>) -> Option<Rect> {
        (self.list_t.0.value > 0.004).then(|| self.list_rect(area, w, anchor).0)
    }

    /// Насколько проявлено то, что под списком (1 — список закрыт).
    pub fn cover_visible(&self) -> f32 {
        1.0 - self.list_t.0.value.clamp(0.0, 1.0)
    }

    /// Рисует поверх сетки выпадающий список устройств.
    pub unsafe fn finish(&mut self, ui: &mut Ui, cv: &Canvas, area: Rect, w: f32, anchor: Option<(f32, f32)>) {
        self.overlay(ui, cv, area, w, anchor);
    }

    /// Положение и размер списка устройств `(rect, placed_above)` с привязкой к виджету-источнику:
    /// растягивается по ширине раскрытой панели (не уже сетки) и открывается под виджетом,
    /// если снизу не меньше места, чем сверху (включая равное место посередине), либо над виджетом,
    /// если виджет внизу — не перекрывая его и не удлиняя остров без необходимости.
    fn list_rect(&self, area: Rect, w: f32, anchor: Option<(f32, f32)>) -> (Rect, bool) {
        let x = area.x.min(super::PAD);
        let width = (w - 2.0 * x).max(area.w);
        if let Some((a_top, a_bot)) = anchor {
            let top_abs = area.y + a_top;
            let bot_abs = area.y + a_bot;
            let space_below = (area.bottom() - (bot_abs + GAP)).max(0.0);
            let space_above = ((top_abs - GAP) - area.y).max(0.0);
            if space_below >= space_above {
                (Rect::new(x, bot_abs + GAP, width, space_below), false)
            } else {
                (Rect::new(x, area.y, width, space_above), true)
            }
        } else {
            (Rect::new(x, area.y, width, area.h), false)
        }
    }

    unsafe fn overlay(&mut self, ui: &mut Ui, cv: &Canvas, area: Rect, w: f32, anchor: Option<(f32, f32)>) {
        let t = self.list_t.0.value.clamp(0.0, 1.0);
        let Some(kind) = self.shown.filter(|_| t > 0.01) else { return };
        let (mut r, above) = self.list_rect(area, w, anchor);
        if above {
            r.y += (1.0 - t) * 6.0;
        } else {
            r.y -= (1.0 - t) * 6.0;
        }
        let ocv = Canvas { g: cv.g, alpha: cv.alpha * t, accent: cv.accent };
        // Закрывающийся список уже не принимает нажатий.
        let prev = if self.open.is_none() { Some(ui.mute()) } else { None };
        self.device_list(ui, &ocv, r, kind);
        if let Some(p) = prev {
            ui.unmute(p);
        }
    }

    /// Один виджет сетки; если его закрывает открытый список, он гаснет и становится немым.
    pub unsafe fn widget(&mut self, ui: &mut Ui, cv: &Canvas, it: &Item, cover: Option<Rect>) {
        let covered = cover.is_some_and(|c| c.intersects(&it.rect));
        let k = if covered { 1.0 - self.list_t.0.value.clamp(0.0, 1.0) } else { 1.0 };
        if k < 0.004 {
            return;
        }
        let sub = Canvas { g: cv.g, alpha: cv.alpha * k, accent: cv.accent };
        let prev = if covered { Some(ui.mute()) } else { None };
        self.paint(ui, &sub, it);
        if let Some(p) = prev {
            ui.unmute(p);
        }
    }

    /// Виджета нет на этом ПК (нет датчика яркости или батареи): на сетке его не рисуем.
    pub fn unavailable(&self, idx: usize) -> bool {
        match idx {
            BRIGHTNESS => !crate::bright::available(),
            SAVER => self.saver.is_none(),
            BATTERY => self.battery.status.is_none(),
            _ => false,
        }
    }

    unsafe fn paint(&mut self, ui: &mut Ui, cv: &Canvas, it: &Item) {
        let r = it.rect;
        match it.idx {
            WIFI => {
                let sub = if self.wifi { self.ssid.as_deref().filter(|s| !s.is_empty()).unwrap_or("Вкл").to_owned() } else { "Выкл".into() };
                let hit = ui.tile_wide(cv, id(CONTROLS, 0), r, icon::WIFI, "Wi-Fi", &sub, &mut self.wifi, Chevron::Divided, hue(SysColor::Blue, cv.accent));
                if hit.toggled {
                    self.wifi_hold = Some((self.wifi, Instant::now() + RADIO_HOLD));
                    bg::send(Cmd::Wifi(self.wifi));
                }
                if hit.chevron {
                    self.toggle(ListKind::Wifi);
                }
            }
            BLUETOOTH => {
                let hit = ui.tile_wide(cv, id(CONTROLS, 1), r, icon::BLUETOOTH, "Bluetooth", state(self.bluetooth), &mut self.bluetooth, Chevron::Divided, hue(SysColor::Blue, cv.accent));
                if hit.toggled {
                    self.bt_hold = Some((self.bluetooth, Instant::now() + RADIO_HOLD));
                    bg::send(Cmd::Bluetooth(self.bluetooth));
                }
                if hit.chevron {
                    self.toggle(ListKind::Bluetooth);
                }
            }
            AUDIO => {
                let mut sound = !self.muted;
                let sub = if sound { self.device() } else { "Без звука".into() };
                let hit = ui.tile_wide(cv, id(CONTROLS, 3), r, icon::VOLUME, "Аудио", &sub, &mut sound, Chevron::Divided, hue(SysColor::Pink, cv.accent));
                if hit.toggled {
                    self.muted = !sound;
                    bg::send(Cmd::Mute(self.muted));
                }
                if hit.chevron {
                    self.toggle(ListKind::Audio);
                }
            }
            NIGHT => {
                // Ночной свет переключается через реестр, стрелка открывает Параметры.
                let mut night = self.night.unwrap_or(false);
                let sub = match self.night {
                    Some(on) => state(on),
                    None => "Параметры",
                };
                let hit = ui.tile_wide(cv, id(CONTROLS, 4), r, icon::MOON, "Ночной свет", sub, &mut night, Chevron::Plain, hue(SysColor::Orange, cv.accent));
                if hit.chevron || (hit.toggled && self.night.is_none()) {
                    sys::open("ms-settings:nightlight");
                } else if hit.toggled {
                    if !sys::set_night_light(night) {
                        crate::log::error("не удалось переключить ночной свет");
                    }
                    self.night = sys::night_light();
                }
            }
            AIRPLANE => {
                let hit = ui.tile_wide(cv, id(CONTROLS, 5), r, icon::AIRPLANE, "Режим полёта", state(self.airplane), &mut self.airplane, Chevron::None, hue(SysColor::Orange, cv.accent));
                if hit.toggled {
                    self.airplane_hold = Some((self.airplane, Instant::now() + RADIO_HOLD));
                    bg::send(Cmd::Airplane(self.airplane));
                }
            }
            SAVER => {
                let mut on = self.saver.unwrap_or(false);
                let hit = ui.tile_wide(cv, id(CONTROLS, 6), r, icon::BATTERY, "Энергосбережение", state(on), &mut on, Chevron::None, hue(SysColor::Green, cv.accent));
                if hit.toggled {
                    // Запись схемы питания не в потоке интерфейса; состояние подхватит `poll`.
                    self.saver = Some(on);
                    self.saver_hold = Some((on, Instant::now() + RADIO_HOLD));
                    std::thread::spawn(move || {
                        if !sys::set_energy_saver(on) {
                            crate::log::error("не удалось переключить энергосбережение");
                        }
                    });
                }
            }
            DARK => {
                let hit = ui.tile_wide(cv, id(CONTROLS, 2), r, icon::CONTRAST, "Тёмная тема", state(self.dark), &mut self.dark, Chevron::None, hue(SysColor::Indigo, cv.accent));
                if hit.toggled {
                    let dark = self.dark;
                    // Рассылка WM_SETTINGCHANGE может занять время — не в потоке интерфейса.
                    std::thread::spawn(move || sys::set_dark_mode(dark));
                }
            }
            DND => {
                let hit = ui.tile_wide(cv, id(CONTROLS, 7), r, icon::DND, "Не беспокоить", state(self.dnd), &mut self.dnd, Chevron::None, hue(SysColor::Indigo, cv.accent));
                if hit.toggled {
                    self.dnd_hold = Some((self.dnd, Instant::now() + RADIO_HOLD));
                    bg::send(Cmd::Dnd(self.dnd));
                }
            }
            VOLUME => {
                let g = match self.volume {
                    _ if self.muted => icon::MUTE,
                    v if v < 0.01 => icon::MUTE,
                    v if v < 0.34 => icon::VOLUME1,
                    v if v < 0.67 => icon::VOLUME2,
                    _ => icon::VOLUME3,
                };
                let moved = if r.h > r.w {
                    ui.slider_bar_v(cv, id(CONTROLS, 10), r, g, &mut self.volume, ios_slider_fill(cv.accent))
                } else {
                    ui.slider_bar(cv, id(CONTROLS, 10), r, g, &mut self.volume, ios_slider_fill(cv.accent))
                };
                if moved {
                    self.hold_until = Some(Instant::now() + HOLD);
                    // Как в Windows: громкость выше нуля снимает «без звука».
                    if self.muted && self.volume > 0.0 {
                        self.muted = false;
                        bg::send(Cmd::Mute(false));
                    }
                    bg::send(Cmd::Volume(self.volume));
                }
            }
            BRIGHTNESS => {
                let moved = if r.h > r.w {
                    ui.slider_bar_v(cv, id(CONTROLS, 11), r, icon::BRIGHTNESS, &mut self.brightness, ios_slider_fill(cv.accent))
                } else {
                    ui.slider_bar(cv, id(CONTROLS, 11), r, icon::BRIGHTNESS, &mut self.brightness, ios_slider_fill(cv.accent))
                };
                if moved {
                    self.bright_hold = Some(Instant::now() + HOLD);
                    bg::send(Cmd::Brightness(self.brightness));
                }
            }
            MEDIA => {
                let device = self.device();
                self.media_card(ui, cv, r, it.size, &device);
            }
            BATTERY => self.battery_card(cv, r, it.size),
            PICKER => {
                let mut off = false;
                let hit = ui.tile_wide(cv, id(CONTROLS, 8), r, icon::COLOR, "Пипетка", "#RRGGBB", &mut off, Chevron::None, hue(SysColor::Teal, cv.accent));
                if hit.toggled || hit.chevron {
                    // Остров свернётся, а цвет под курсором покажет тост; клик копирует его.
                    crate::tools::request_picker();
                }
            }
            _ => {}
        }
    }

    /// Батарея по макету: 1×1 (48×48) — кольцо заряда с процентом внутри, 2×1 (104×48) — подпись
    /// («СЕТЬ» / «БАТАРЕЯ»), крупный процент слева и горизонтальный значок батареи справа.
    unsafe fn battery_card(&self, cv: &Canvas, r: Rect, size: usize) {
        use crate::ui::track;
        let f = &cv.g.fonts;
        cv.card(r);
        let Some(b) = self.battery.status else {
            if size == 0 {
                cv.ring(r.cx(), r.cy(), 15.5, 3.8, 0.0, track());
                cv.line("—", &f.body, r.x + 4.0, r.w - 8.0, r.cy(), Align::Center, dim());
            } else {
                let tx = r.x + 10.0;
                cv.line(crate::i18n::pick("БАТАРЕЯ", "BATTERY"), &f.caps, tx, 48.0, r.y + 16.0, Align::Leading, dim());
                cv.line("—", &f.title, tx, 48.0, r.y + 33.0, Align::Leading, dim());
            }
            return;
        };
        let col = if b.ac_online { ios_green() } else { ios_slider_fill(cv.accent) };
        let shown = self.battery.level.value.clamp(0.0, 1.0);
        let big = b.percent.to_string();
        if size == 0 {
            cv.ring(r.cx(), r.cy(), 15.5, 3.8, shown, col);
            let font_sz = if b.percent >= 100 { 11.5 } else { 13.5 };
            cv.digits(&big, r.x + 4.0, r.w - 8.0, r.cy(), font_sz, 600, Align::Center, txt());
            return;
        }

        let tx = r.x + 10.0;
        let label = if b.ac_online {
            crate::i18n::pick("СЕТЬ", "AC")
        } else {
            crate::i18n::pick("БАТАРЕЯ", "BATTERY")
        };
        cv.line(label, &f.caps, tx, 48.0, r.y + 15.0, Align::Leading, dim());

        let num_sz = if b.percent >= 100 { 18.0 } else { 20.0 };
        let dw = cv.digits_w(&big, num_sz, 600);
        cv.digits(&big, tx, dw + 2.0, r.y + 32.5, num_sz, 600, Align::Leading, txt());
        cv.line("%", &f.small_b, tx + dw + 1.5, 16.0, r.y + 33.5, Align::Leading, dim());

        // Горизонтальный значок батареи справа.
        let (bx, bw) = (r.right() - 40.0, 28.0);
        let body = Rect::new(bx, r.cy() - 7.5, bw, 15.0);
        cv.rr(body, 4.5, track());
        let mut edge = dim();
        edge.a *= 0.24;
        cv.rr_line(body, 4.5, edge, 1.0);

        let mut nub = dim();
        nub.a *= 0.72;
        cv.rr(Rect::new(body.right() + 1.8, body.cy() - 2.8, 2.2, 5.6), 1.1, nub);

        let inner = body.inset(2.0);
        let fw = (inner.w * shown).max(if shown > 0.01 { 3.5 } else { 0.0 }).min(inner.w);
        if fw > 0.0 {
            let fill = Rect::new(inner.x, inner.y, fw, inner.h);
            cv.rr(fill, 2.8, col);
            if crate::theme::glass() {
                let top = D2D1_COLOR_F { a: 0.14, ..crate::theme::get().rim_hi };
                cv.gradient_stops(fill, 2.8, &[(0.0, top), (0.65, D2D1_COLOR_F { a: 0.0, ..top })], false);
            }
        }
    }

    /// Устройство вывода звука для подписей.
    fn device(&self) -> String {
        self.audio.clone().unwrap_or_else(|| "Динамики".into())
    }

    /// Выпадающий список устройств вместо громкости и плеера.
    unsafe fn device_list(&mut self, ui: &mut Ui, cv: &Canvas, r: Rect, kind: ListKind) {
        const ROW: f32 = 22.0;
        cv.card(r);
        let f = &cv.g.fonts;
        let (title, glyph, settings, empty) = match kind {
            ListKind::Wifi => ("СЕТИ WI-FI", icon::WIFI, "ms-settings:network-wifi", "Сети не найдены (Wi-Fi выключен?)"),
            ListKind::Bluetooth => ("BLUETOOTH", icon::BLUETOOTH, "ms-settings:bluetooth", "Нет сопряжённых устройств"),
            ListKind::Audio => ("УСТРОЙСТВА ВЫВОДА", icon::VOLUME, "ms-settings:sound", "Устройства не найдены"),
        };
        let title_w = (r.w - 100.0).max(40.0);
        match bg::status(kind) {
            Some(st) => cv.text(&st, Rect::new(r.x + 11.0, r.y + 3.0, title_w, 16.0), &f.small_b, cv.accent),
            None => cv.text(title, Rect::new(r.x + 11.0, r.y + 3.0, title_w, 16.0), &f.caps, dim()),
        }
        let link = Rect::new(r.right() - 82.0, r.y + 3.0, 74.0, 16.0);
        let (_, open_settings) = ui.click_area(id(CONTROLS, 40), link);
        let hv = ui.hover_of(id(CONTROLS, 40));
        cv.text("Параметры", link, &f.small_r, mix(dim(), txt(), hv));
        if open_settings {
            sys::open(settings);
        }

        if kind == ListKind::Wifi && self.join.is_some() {
            self.join_form(ui, cv, r);
            return;
        }

        let view = Rect::new(r.x + 5.0, r.y + 21.0, (r.w - 10.0).max(0.0), (r.h - 25.0).max(0.0));
        let items = self.list.clone();
        let sid = id(CONTROLS, 41);
        let mixer_h = if kind == ListKind::Audio && !self.apps.is_empty() { MIX_HEAD + self.apps.len() as f32 * MIX_ROW } else { 0.0 };
        let off = ui.scroll_begin(cv, sid, view, items.len() as f32 * ROW + mixer_h);
        let mut chosen = None;
        for (i, it) in items.iter().enumerate() {
            let y = view.y + i as f32 * ROW - off;
            if y + ROW < view.y || y > view.bottom() {
                continue;
            }
            let row = Rect::new(view.x, y, view.w - 4.0, ROW - 2.0);
            let lead = match kind {
                _ if it.active => icon::CHECK,
                // Сеть, для которой нужен пароль.
                ListKind::Wifi if it.id.is_empty() && it.extra.starts_with("WPA") => icon::LOCK,
                _ => glyph,
            };
            // Плашка значка — цветом функции, подключённое устройство — зелёной с галочкой.
            let tint = match kind {
                _ if it.active => hue(SysColor::Green, cv.accent),
                ListKind::Audio => hue(SysColor::Pink, cv.accent),
                ListKind::Wifi | ListKind::Bluetooth => hue(SysColor::Blue, cv.accent),
            };
            if ui.row_compact_tinted(cv, id(CONTROLS, 100 + i as u32), row, lead, true, &it.name, &it.sub, 4.0, it.active, false, Some(tint)) {
                chosen = Some(i);
            }
        }
        if mixer_h > 0.0 {
            self.mixer(ui, cv, view, view.y + items.len() as f32 * ROW - off);
        }
        ui.scroll_end(cv, sid);
        if items.is_empty() && view.h > 4.0 {
            let empty_r = Rect::new(
                r.x + 11.0,
                view.y + ((view.h - 18.0) / 2.0).max(0.0),
                (r.w - 22.0).max(20.0),
                18.0_f32.min(view.h),
            );
            cv.text(empty, empty_r, &f.small, dim());
        }
        if let Some(i) = chosen {
            let it = &items[i];
            let busy = bg::status(kind).is_some_and(|s| s.ends_with('…'));
            match kind {
                _ if busy => {}
                ListKind::Wifi => {
                    if it.active {
                        bg::send(Cmd::WifiDisconnect);
                    } else if !it.id.is_empty() {
                        bg::send(Cmd::WifiConnect(it.name.clone(), it.id.clone()));
                    } else if it.extra == "open|none" {
                        bg::send(Cmd::WifiJoin(it.name.clone(), it.extra.clone(), String::new()));
                    } else if !it.extra.is_empty() {
                        // Новая защищённая сеть: пароль вводится прямо в острове.
                        let field = id(CONTROLS, 50);
                        ui.set_field_text(field, "");
                        ui.set_secret(field, true);
                        ui.focus = Some(field);
                        ui.caret_on = true;
                        self.join = Some(it.clone());
                        self.short_key = false;
                    } else {
                        // Корпоративная сеть (логин и сертификат) — только через Параметры.
                        sys::open(settings);
                    }
                }
                ListKind::Audio => {
                    if !it.extra.is_empty() {
                        // Отключённые Bluetooth-наушники: подключить и сделать основными.
                        bg::send(Cmd::BtAudio(it.extra.clone(), true));
                    } else if !it.active {
                        bg::send(Cmd::AudioDefault(it.id.clone()));
                    }
                }
                ListKind::Bluetooth => {
                    if it.extra.is_empty() {
                        // Не аудио (мышь, клавиатура…): публичного API подключения нет.
                        sys::open(settings);
                    } else {
                        bg::send(Cmd::BtAudio(it.extra.clone(), !it.active));
                    }
                }
            }
        }
    }

    /// Микшер под устройствами вывода: заголовок «ПРИЛОЖЕНИЯ» и по строке на программу
    /// (иконка, название, ползунок громкости, кнопка звука). `top` — где начинается заголовок.
    unsafe fn mixer(&mut self, ui: &mut Ui, cv: &Canvas, view: Rect, top: f32) {
        let f = &cv.g.fonts;
        if top + MIX_HEAD > view.y && top < view.bottom() {
            cv.text("ПРИЛОЖЕНИЯ", Rect::new(view.x + 6.0, top + 3.0, view.w - 12.0, 14.0), &f.caps, dim());
        }
        let apps = self.apps.clone();
        for (i, app) in apps.iter().enumerate() {
            let y = top + MIX_HEAD + i as f32 * MIX_ROW;
            if y + MIX_ROW < view.y || y > view.bottom() {
                continue;
            }
            let row = Rect::new(view.x, y, view.w - 4.0, MIX_ROW - 2.0);
            let tile = Rect::new(row.x + 6.0, row.cy() - 8.5, 17.0, 17.0);
            let bmp = app.icon.as_ref().and_then(|px| {
                use std::hash::{Hash, Hasher};
                let mut hs = std::collections::hash_map::DefaultHasher::new();
                app.key.hash(&mut hs);
                let key = (0x4Du64 << 56) | (hs.finish() >> 8);
                ui.cache.get(&cv.g.dc, key, crate::icons::SIZE_PX, crate::icons::SIZE_PX, || px.to_vec())
            });
            match bmp {
                Some(b) => cv.bitmap(&b, tile, if app.muted { 0.5 } else { 1.0 }),
                None => {
                    let tint = hue(SysColor::Pink, cv.accent);
                    cv.rr(tile, 4.5, tint);
                    cv.symbol(icon::SPEAKER, tile, 13.0, on_color(tint));
                }
            }
            let name_w = (row.w * 0.34).clamp(60.0, 150.0);
            let name_c = if app.muted { dim() } else { txt() };
            cv.text_styled(&app.name, Rect::new(tile.right() + 8.0, row.y, name_w, row.h), &f.body, name_c, None);
            let btn = Rect::new(row.right() - 26.0, row.cy() - 10.0, 22.0, 20.0);
            let bar = Rect::new(tile.right() + 16.0 + name_w, row.cy() - 6.0, (btn.x - 12.0 - (tile.right() + 16.0 + name_w)).max(20.0), 12.0);
            let (slider_id, mute_id) = mixer_ids(&app.key);
            let mut v = if app.muted { 0.0 } else { app.volume };
            if ui.slider_thin(cv, slider_id, bar, &mut v) {
                self.app_hold = Some((app.key.clone(), Instant::now() + HOLD));
                if let Some(a) = self.apps.iter_mut().find(|a| a.key == app.key) {
                    a.volume = v;
                    a.muted = false;
                }
                bg::send(Cmd::AppVolume(app.key.clone(), v));
            }
            let glyph = if app.muted || app.volume < 0.01 { icon::MUTE } else { icon::VOLUME2 };
            let tip = if app.muted { "Включить звук" } else { "Выключить звук" };
            if ui.icon_button_tinted(cv, mute_id, btn, glyph, app.muted, hue(SysColor::Red, cv.accent), tip) {
                let muted = !app.muted;
                self.app_hold = Some((app.key.clone(), Instant::now() + HOLD));
                if let Some(a) = self.apps.iter_mut().find(|a| a.key == app.key) {
                    a.muted = muted;
                }
                bg::send(Cmd::AppMute(app.key.clone(), muted));
            }
        }
    }

    /// Ввод пароля новой сети Wi-Fi на месте списка. Enter или «Подключить» — подключение.
    unsafe fn join_form(&mut self, ui: &mut Ui, cv: &Canvas, r: Rect) {
        let Some(net) = self.join.clone() else { return };
        let f = &cv.g.fonts;
        let field = id(CONTROLS, 50);
        cv.glyph(icon::WIFI, Rect::new(r.x + 11.0, r.y + 22.0, 14.0, 16.0), false, dim());
        cv.text(&net.name, Rect::new(r.x + 30.0, r.y + 22.0, r.w - 40.0, 16.0), &f.body, txt());
        ui.text_field_ex(cv, field, Rect::new(r.x + 8.0, r.y + 43.0, r.w - 16.0, 26.0), "Пароль сети", icon::LOCK, Submit::Keep);
        let mut go = ui.take_submitted(field);
        let bw = ((r.w - 30.0) / 2.0).clamp(60.0, 92.0);
        let by = r.bottom() - 32.0;
        if ui.solid_button(cv, id(CONTROLS, 51), Rect::new(r.right() - 8.0 - bw, by, bw, 24.0), "Подключить", cv.accent, ink(), 8.0) {
            go = Some(ui.field_text(field));
        }
        if ui.solid_button(cv, id(CONTROLS, 52), Rect::new(r.right() - 14.0 - 2.0 * bw, by, bw, 24.0), "Отмена", chip_bg(), txt(), 8.0) {
            self.join = None;
            ui.blur();
            return;
        }
        let hint_w = r.w - 2.0 * bw - 36.0;
        match go {
            // У WPA пароль 8–63 символа: короче система всё равно не примет.
            Some(key) if key.chars().count() < 8 => {
                self.short_key = true;
                ui.focus = Some(field);
            }
            Some(key) => {
                bg::send(Cmd::WifiJoin(net.name.clone(), net.extra.clone(), key));
                ui.set_field_text(field, "");
                ui.blur();
                self.join = None;
                self.short_key = false;
                return;
            }
            None => {}
        }
        if hint_w >= 110.0 {
            let hint = Rect::new(r.x + 11.0, by + 4.0, hint_w, 16.0);
            let (msg, color) = if self.short_key { ("Нужно не меньше 8 символов", cv.accent) } else { ("Enter — подключить", dim()) };
            cv.text(msg, hint, &f.small, color);
        }
    }

    /// Круглая кнопка плеера. `true` — нажата.
    #[allow(clippy::too_many_arguments)]
    unsafe fn round_button(ui: &mut Ui, cv: &Canvas, id: u32, cx: f32, cy: f32, rad: f32, glyph: &str, fill: D2D1_COLOR_F, fg: D2D1_COLOR_F) -> bool {
        let r = Rect::new(cx - rad, cy - rad, 2.0 * rad, 2.0 * rad);
        let (_, clicked) = ui.click_area(id, r);
        let hv = ui.hover_of(id);
        cv.circle(cx, cy, rad + 0.8 * hv, mix(fill, crate::ui::fg(), 0.1 * hv));
        cv.glyph(glyph, r, false, fg);
        clicked
    }

    /// Плеер в трёх вариантах (`size` — индекс в `PLAYER`): 0 — низкая полоса без времени и имени
    /// устройства, 1 — узкая карточка с кнопками во втором ряду, 2 — полная.
    unsafe fn media_card(&mut self, ui: &mut Ui, cv: &Canvas, r: Rect, size: usize, device: &str) {
        // Вид определяется формой карточки, а не номером размера: полоса в один ряд, узкая (до 4 ячеек)
        // с кнопками во втором ряду и полная.
        let _ = size;
        let compact = r.h < 72.0;
        let narrow = !compact && r.w < 230.0;
        cv.card(r);
        let f = &cv.g.fonts;
        // Содержимое двухрядных карточек скомпоновано под 88 px высоты: лишнее место делится поровну.
        let mut dy = if compact { 0.0 } else { ((r.h - 88.0) / 2.0).max(0.0) };
        if !compact {
            // Шапка: источник звука («Firefox», «Spotify»), если он известен, иначе устройство вывода,
            // и стрелки перелистывания, когда источников несколько.
            let head_y = if narrow { r.y + 4.0 } else { r.y + dy + 4.0 };
            let sessions = self.media.as_ref().map_or(0, |m| m.session_count);
            let arrows_w = if sessions > 1 { 40.0 } else { 0.0 };
            let source = self.media.as_ref().map(|m| m.source_name.as_str()).filter(|s| !s.is_empty()).unwrap_or(device);
            cv.glyph(icon::VOLUME, Rect::new(r.x + 8.0, head_y, 12.0, 14.0), false, dim());
            let name_w = (r.w - 29.0 - arrows_w).clamp(20.0, 150.0);
            cv.text(source, Rect::new(r.x + 21.0, head_y, name_w, 14.0), &f.small, dim());
            if sessions > 1 {
                let prev_r = Rect::new(r.right() - 38.0, head_y - 1.0, 16.0, 16.0);
                let next_r = Rect::new(r.right() - 22.0, head_y - 1.0, 16.0, 16.0);
                if ui.icon_button(cv, id(CONTROLS, 24), prev_r, icon::LEFT, false, crate::i18n::pick("Предыдущий источник", "Previous source")) {
                    bg::send(Cmd::PrevSession);
                }
                if ui.icon_button(cv, id(CONTROLS, 25), next_r, icon::RIGHT, false, crate::i18n::pick("Следующий источник", "Next source")) {
                    bg::send(Cmd::NextSession);
                }
            }
            // Узкой карточке раньше шапка не помещалась: опускаем обложку, текст и кнопки под неё.
            if narrow {
                dy += 6.0;
            }
        }

        let art = if compact {
            Rect::new(r.x + 10.0, r.cy() - 18.0, 36.0, 36.0)
        } else if narrow {
            Rect::new(r.x + 10.0, r.y + dy + 9.0, 36.0, 36.0)
        } else {
            Rect::new(r.x + 11.0, r.y + dy + 24.0, 36.0, 36.0)
        };
        let cover = self.media.as_ref().and_then(|m| m.art.clone().map(|px| (m.key, px)));
        let mut has_cover = false;
        if let Some((key, px)) = cover {
            let key = (0x4Du64 << 56) | (key >> 8);
            if let Some(bmp) = ui.cache.get(&cv.g.dc, key, bg::ART, bg::ART, || px.to_vec()) {
                cv.bitmap_quad(Some(&bmp), art, 0.0, 1.0);
                has_cover = true;
            }
        }
        if !has_cover {
            let (top, bottom) = (D2D1_COLOR_F { r: 0.35, g: 0.22, b: 0.47, a: 1.0 }, D2D1_COLOR_F { r: 0.76, g: 0.42, b: 0.60, a: 1.0 });
            cv.gradient_rr(art, 6.0, top, bottom);
        }

        let (title, artist, playing) = match &self.media {
            Some(m) => (m.title.as_str(), m.artist.as_str(), m.playing),
            None => ("Ничего не играет", "", false),
        };
        let mut tl = self.media.as_ref().map_or(Timeline::empty(), |m| m.timeline());
        if self.seek_hold.is_some_and(|t| Instant::now() < t) {
            if let Some(m) = &self.media {
                tl.pos = m.pos;
            }
        }
        if !has_cover {
            cv.glyph(icon::MUSIC, art, false, D2D1_COLOR_F { a: 0.7, ..WHITE });
        }
        let (tx, ty, tw) = if compact {
            let right_limit = r.right() - 95.0;
            (r.x + 56.0, r.cy() - 17.0, (right_limit - (r.x + 56.0)).max(40.0))
        } else if narrow {
            (r.x + 56.0, r.y + dy + 10.0, r.w - 66.0)
        } else {
            let right_limit = r.right() - 95.0;
            (r.x + 56.0, r.y + dy + 25.0, (right_limit - (r.x + 56.0)).max(40.0))
        };
        cv.text(title, Rect::new(tx, ty, tw, 20.0), &f.title, txt());
        cv.text(artist, Rect::new(tx, ty + 18.0, tw, 14.0), &f.small, dim());

        // Кнопки плеера: prev, play/pause, next; перемотка только по полосе прогресса и колесу мыши.
        let (cy, xs) = if narrow {
            (r.y + dy + 57.0, [r.cx() - 30.0, r.cx(), r.cx() + 30.0])
        } else {
            (if compact { r.cy() } else { r.y + dy + 40.0 }, [r.right() - 75.0, r.right() - 45.0, r.right() - 16.0])
        };

        let btn_rad = if narrow { 9.0 } else { 9.5 };
        let play_rad = if narrow { 13.0 } else { 14.0 };

        if Self::round_button(ui, cv, id(CONTROLS, 20), xs[0], cy, btn_rad, icon::PREV, chip_bg(), txt()) {
            bg::send(Cmd::Prev);
        }
        let toggle = if playing { icon::PAUSE } else { icon::PLAY_SOLID };
        if Self::round_button(ui, cv, id(CONTROLS, 21), xs[1], cy, play_rad, toggle, slider_fill(cv.accent), on_color(slider_fill(cv.accent))) {
            bg::send(Cmd::PlayPause);
        }
        if Self::round_button(ui, cv, id(CONTROLS, 22), xs[2], cy, btn_rad, icon::NEXT, chip_bg(), txt()) {
            bg::send(Cmd::Next);
        }

        // Прогресс и время.
        if compact {
            let bar_r = Rect::new(r.x + 10.0, r.bottom() - 7.0, r.w - 20.0, 2.0);
            self.draw_seek_bar(ui, cv, id(CONTROLS, 23), bar_r, tl);
            return;
        }

        let py = r.y + dy + 76.0;
        let time_w = if tl.dur >= 3600.0 { 44.0 } else { 32.0 };
        let left_rect = Rect::new(r.x + 9.0, py - 6.0, time_w, 12.0);
        let right_rect = Rect::new(r.right() - 9.0 - time_w, py - 6.0, time_w, 12.0);
        let bar_x = left_rect.right() + 5.0;
        let bar_w = (right_rect.x - 5.0 - bar_x).max(10.0);
        let bar_r = Rect::new(bar_x, py - 1.0, bar_w, 2.0);

        let display_pos = self.draw_seek_bar(ui, cv, id(CONTROLS, 23), bar_r, tl);

        cv.text(&format_time(display_pos), left_rect, &f.small, dim());
        cv.text(&format_time(tl.dur), right_rect, &f.small_r, dim());
    }

    fn apply_seek(&mut self, target_pos: f32) {
        if let Some(m) = &mut self.media {
            m.pos = target_pos;
            m.at = Instant::now();
        }
        self.seek_hold = Some(Instant::now() + HOLD);
        bg::send(Cmd::Seek(target_pos));
    }

    /// Обрабатывает взаимодействие с прогресс-баром: при перетаскивании обновляет только
    /// предпросмотр позиции, а команду перемотки возвращает после отпускания ползунка.
    fn step_seek_bar(&mut self, ui: &mut Ui, id: u32, bar: Rect, tl: Timeline) -> (f32, Option<f32>, bool) {
        let hit = Rect::new(bar.x, bar.cy() - 7.0, bar.w, 14.0);
        let (hover, _) = ui.click_area(id, hit);
        let dragging = ui.is_dragging(id);
        let drag_released = ui.is_drag_released(id);
        let current_key = self.media.as_ref().map(|m| m.key);

        if dragging {
            if self.seek_drag_key.is_none() {
                self.seek_drag_key = current_key;
            }
            if self.seek_drag_key == current_key {
                let target = tl.seek_to(ui.pointer().0, bar.x, bar.w);
                return (target, None, true);
            }
            return (tl.pos, None, false);
        }

        if drag_released {
            let same_track = self.seek_drag_key.take().is_none_or(|k| Some(k) == current_key);
            if same_track {
                let target = tl.seek_to(ui.pointer().0, bar.x, bar.w);
                return (target, Some(target), false);
            }
            return (tl.pos, None, false);
        }

        self.seek_drag_key = None;
        if hover && ui.wheel.abs() > 0.01 {
            let delta = ui.wheel.signum() * 10.0;
            let target = tl.relative(delta);
            return (target, Some(target), false);
        }

        (tl.pos, None, false)
    }

    /// Интерактивный прогресс-бар: клик, перетаскивание ползунка (применение при отпускании),
    /// колесо мыши над дорожкой. Возвращает отображаемую позицию трека в секундах.
    unsafe fn draw_seek_bar(
        &mut self,
        ui: &mut Ui,
        cv: &Canvas,
        id: u32,
        bar: Rect,
        tl: Timeline,
    ) -> f32 {
        if !tl.can_seek || tl.dur <= 0.0 {
            self.seek_drag_key = None;
            // Сессия не поддерживает перемотку — безопасная деградация в статический прогресс-бар.
            cv.progress(bar, tl.frac(), if tl.dur > 0.0 { slider_fill(cv.accent) } else { dim() });
            return tl.pos;
        }

        let (display_pos, commit_pos, active_drag) = self.step_seek_bar(ui, id, bar, tl);
        if let Some(target) = commit_pos {
            self.apply_seek(target);
        }

        let hv = ui.hover_of(id);
        let frac = (display_pos / tl.dur).clamp(0.0, 1.0);

        let h = 2.0 + 1.0 * hv;
        let track_rect = Rect::new(bar.x, bar.cy() - h / 2.0, bar.w, h);
        cv.rr(track_rect, h / 2.0, mix(crate::ui::track(), crate::ui::fg(), 0.04 * hv));

        let fw = (bar.w * frac).max(h);
        let fill_rect = Rect::new(bar.x, bar.cy() - h / 2.0, fw, h);
        cv.rr(fill_rect, h / 2.0, slider_fill(cv.accent));

        let active = hv.max(if active_drag { 1.0 } else { 0.0 });
        if active > 0.01 {
            let thumb_r = 3.2 + 1.6 * active;
            let thumb_x = (bar.x + bar.w * frac).clamp(bar.x, bar.right());
            cv.circle(thumb_x, bar.cy(), thumb_r, slider_fill(cv.accent));
            if crate::theme::glass() {
                cv.circle(thumb_x, bar.cy(), thumb_r * 0.4, WHITE);
            }
        }

        display_pos
    }
}

#[cfg(feature = "gallery")]
impl Controls {
    /// Демо-данные галереи: Wi-Fi и ночной свет включены, Bluetooth выключен, играет трек.
    pub fn demo(&mut self) {
        self.wifi = true;
        self.ssid = Some("Home-5G".into());
        self.bluetooth = false;
        self.dark = false;
        self.night = Some(true);
        self.dnd = true;
        self.volume = 0.62;
        self.brightness = 0.8;
        self.audio = Some("Наушники AirPods".into());
        self.battery.status = Some(sys::BatteryStatus { ac_online: false, charging: false, saver_on: false, percent: 78 });
        self.battery.aim_level();
        self.battery.level.snap();
        self.media = Some(Media {
            title: "Blinding Lights".into(),
            artist: "The Weeknd".into(),
            playing: true,
            pos: 74.0,
            dur: 200.0,
            at: Instant::now(),
            rate: 0.0,
            art: None,
            key: 1,
            can_seek: true,
            min_seek: 0.0,
            max_seek: 200.0,
            source_name: "Spotify".into(),
            session_count: 2,
        });
    }

    /// Один виджет вне сетки: номер в `SPEC`, индекс размера и прямоугольник.
    pub unsafe fn gallery(&mut self, ui: &mut Ui, cv: &Canvas, idx: usize, size: usize, rect: Rect) {
        self.paint(ui, cv, &Item { idx, size, rect });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn format_time_zero_and_negative() {
        assert_eq!(format_time(0.0), "0:00");
        assert_eq!(format_time(-15.0), "0:00");
        assert_eq!(format_time(f32::NAN), "0:00");
        assert_eq!(format_time(f32::INFINITY), "0:00");
    }

    #[test]
    fn format_time_seconds_and_minutes() {
        assert_eq!(format_time(5.0), "0:05");
        assert_eq!(format_time(59.0), "0:59");
        assert_eq!(format_time(60.0), "1:00");
        assert_eq!(format_time(75.0), "1:15");
        assert_eq!(format_time(599.0), "9:59");
        assert_eq!(format_time(600.0), "10:00");
        assert_eq!(format_time(3599.0), "59:59");
    }

    #[test]
    fn format_time_hours() {
        assert_eq!(format_time(3600.0), "1:00:00");
        assert_eq!(format_time(3665.0), "1:01:05");
        assert_eq!(format_time(7325.0), "2:02:05");
    }

    #[test]
    fn seek_position_within_bounds() {
        assert_eq!(seek_position(100.0, 100.0, 200.0, 100.0, 0.0, 100.0), 0.0);
        assert_eq!(seek_position(200.0, 100.0, 200.0, 100.0, 0.0, 100.0), 50.0);
        assert_eq!(seek_position(300.0, 100.0, 200.0, 100.0, 0.0, 100.0), 100.0);
        assert_eq!(seek_position(150.0, 100.0, 200.0, 100.0, 0.0, 100.0), 25.0);
    }

    #[test]
    fn seek_position_clamps_outside_range() {
        assert_eq!(seek_position(50.0, 100.0, 200.0, 100.0, 0.0, 100.0), 0.0);
        assert_eq!(seek_position(350.0, 100.0, 200.0, 100.0, 0.0, 100.0), 100.0);
    }

    #[test]
    fn seek_position_respects_min_max_seek() {
        assert_eq!(seek_position(100.0, 100.0, 200.0, 100.0, 20.0, 80.0), 20.0);
        assert_eq!(seek_position(120.0, 100.0, 200.0, 100.0, 20.0, 80.0), 20.0);
        assert_eq!(seek_position(200.0, 100.0, 200.0, 100.0, 20.0, 80.0), 50.0);
        assert_eq!(seek_position(280.0, 100.0, 200.0, 100.0, 20.0, 80.0), 80.0);
        assert_eq!(seek_position(300.0, 100.0, 200.0, 100.0, 20.0, 80.0), 80.0);
    }

    #[test]
    fn seek_position_invalid_inputs() {
        assert_eq!(seek_position(150.0, 100.0, 0.0, 100.0, 0.0, 100.0), 0.0);
        assert_eq!(seek_position(150.0, 100.0, 200.0, 0.0, 0.0, 0.0), 0.0);
        assert_eq!(seek_position(150.0, 100.0, 200.0, -10.0, 0.0, 0.0), 0.0);
        assert_eq!(seek_position(f32::NAN, 100.0, 200.0, 100.0, 0.0, 100.0), 0.0);
    }

    #[test]
    fn seek_relative_forward_backward() {
        assert_eq!(seek_relative(50.0, 10.0, 100.0, 0.0, 100.0), 60.0);
        assert_eq!(seek_relative(50.0, -10.0, 100.0, 0.0, 100.0), 40.0);
    }

    #[test]
    fn seek_relative_clamps_to_boundaries() {
        assert_eq!(seek_relative(5.0, -10.0, 100.0, 0.0, 100.0), 0.0);
        assert_eq!(seek_relative(95.0, 10.0, 100.0, 0.0, 100.0), 100.0);
        assert_eq!(seek_relative(25.0, -10.0, 100.0, 20.0, 80.0), 20.0);
        assert_eq!(seek_relative(75.0, 10.0, 100.0, 20.0, 80.0), 80.0);
    }

    #[test]
    fn seek_relative_invalid_inputs() {
        assert_eq!(seek_relative(10.0, 10.0, 0.0, 0.0, 0.0), 0.0);
        assert_eq!(seek_relative(10.0, 10.0, -50.0, 0.0, 0.0), 0.0);
    }

    #[test]
    fn controls_default_layout_and_device_list_fit() {
        use crate::tabs::layout::{CELL, GAP, Layout};
        let spec = crate::tabs::layout::resolve_full(&SPEC, 8);
        let lay = Layout::default_for(spec);
        let p = lay.pack(spec, 0);
        assert_eq!(p.len(), 8);

        // Проверяем отсутствие пересечений
        for (i, a) in p.iter().enumerate() {
            for b in &p[i + 1..] {
                let cols = a.col < b.col + b.w && b.col < a.col + a.w;
                let rows = a.row < b.row + b.h && b.row < a.row + a.h;
                assert!(!(cols && rows), "виджеты {} и {} пересекаются", a.idx, b.idx);
            }
        }

        // Проверяем размеры плитки: 2 ячейки = 104 px ширина, 1 ячейка = 48 px высота
        let wifi = lay.entry(WIFI).unwrap();
        let wifi_sz = SPEC.specs[WIFI].sizes[wifi.size];
        assert_eq!(wifi_sz.pixel_w(), 104.0);
        assert_eq!(wifi_sz.pixel_h(), 48.0);

        // Проверяем выпадающий список для плитки в верхнем ряду (row 0 -> 0..48 px) на 4-рядной сетке (base_h = 216 px):
        // места снизу (216 - 56 = 160 px) достаточно без удлинения острова.
        let base_h = 4.0 * CELL - GAP;
        assert_eq!(controls_overlay_rows(base_h, 0.0, CELL - GAP, MIN_LIST_H), 0);
        assert_eq!(controls_overlay_rows(base_h, 0.0, CELL - GAP, LIST_H), 0);
    }

    #[test]
    fn test_controls_overlay_rows_for_all_positions() {
        // 4-рядная сетка (216 px): сверху или снизу хватает места без расширения острова.
        assert_eq!(controls_overlay_rows(216.0, 0.0, 48.0, MIN_LIST_H), 0);
        assert_eq!(controls_overlay_rows(216.0, 168.0, 216.0, MIN_LIST_H), 0);
        // 3-рядная сетка (160 px), виджет посередине (row 1 -> 56..104 px): сверху и снизу по 48 px.
        assert_eq!(controls_overlay_rows(160.0, 56.0, 104.0, MIN_LIST_H), 0);
        // Однорядная сетка (48 px): места нет ни сверху, ни снизу — остров расширяется под LIST_H.
        assert_eq!(controls_overlay_rows(48.0, 0.0, 48.0, MIN_LIST_H), 4);
    }

    #[test]
    fn list_rect_adapts_to_widget_anchor_and_island_size() {
        let ctrl = Controls::default();
        // Виджет сверху (row 0 на 4-рядной сетке): список открывается под ним до низа области.
        let area4 = Rect::new(100.0, 38.0, 104.0, 216.0);
        let (r, above) = ctrl.list_rect(area4, 400.0, Some((0.0, 48.0)));
        assert!(!above);
        assert_eq!(r.x, crate::tabs::PAD);
        assert_eq!(r.w, 400.0 - 2.0 * crate::tabs::PAD);
        assert_eq!(r.y, area4.y + 56.0);
        assert_eq!(r.bottom(), area4.bottom());

        // Виджет в самом низу (row 3 на 4-рядной сетке): список открывается над ним и не закрывает его.
        let (r, above) = ctrl.list_rect(area4, 400.0, Some((168.0, 216.0)));
        assert!(above);
        assert_eq!(r.y, area4.y);
        assert_eq!(r.bottom(), area4.y + 160.0);
        assert!(!r.intersects(&Rect::new(area4.x, area4.y + 168.0, area4.w, 48.0)));

        // Виджет посередине 3-рядной сетки (равное место сверху и снизу — по 48 px): открывается снизу в адаптированном размере.
        let area3 = Rect::new(100.0, 38.0, 104.0, 160.0);
        let (r, above) = ctrl.list_rect(area3, 400.0, Some((56.0, 104.0)));
        assert!(!above);
        assert_eq!(r.y, area3.y + 112.0);
        assert_eq!(r.h, 48.0);
        assert_eq!(r.bottom(), area3.bottom());
    }

    #[test]
    fn sync_from_preserves_radios_on_none_and_holds_user_toggle() {
        let mut c = Controls::default();

        // Первый снимок: Wi-Fi включён и подключён, Bluetooth включён.
        c.sync_from(bg::Snapshot {
            rev: 1,
            wifi: Some(true),
            bluetooth: Some(true),
            airplane: Some(false),
            ssid: Some("Office".into()),
            ..Default::default()
        });
        assert!(c.wifi);
        assert!(c.bluetooth);
        assert!(!c.airplane);
        assert_eq!(c.ssid.as_deref(), Some("Office"));

        // Сбой опроса (None) не должен сбрасывать текущее состояние в false.
        c.sync_from(bg::Snapshot {
            rev: 2,
            wifi: None,
            bluetooth: None,
            airplane: None,
            ssid: Some("Office".into()),
            ..Default::default()
        });
        assert!(c.wifi);
        assert!(c.bluetooth);

        // Даже если wifi=Some(false) из рассинхрона, наличие SSID удерживает wifi=true вне hold.
        c.sync_from(bg::Snapshot {
            rev: 3,
            wifi: Some(false),
            bluetooth: Some(true),
            airplane: Some(false),
            ssid: Some("Office".into()),
            ..Default::default()
        });
        assert!(c.wifi);

        // Пользователь переключил Wi-Fi в выкл: hold защищает от устаревшего снимка.
        c.wifi = false;
        c.wifi_hold = Some((false, Instant::now() + RADIO_HOLD));
        c.sync_from(bg::Snapshot {
            rev: 4,
            wifi: Some(true),
            bluetooth: Some(true),
            airplane: Some(false),
            ssid: Some("Office".into()),
            ..Default::default()
        });
        assert!(!c.wifi);
        assert!(c.wifi_hold.is_some());

        // Подтверждение от системы снимает hold.
        c.sync_from(bg::Snapshot {
            rev: 5,
            wifi: Some(false),
            bluetooth: Some(true),
            airplane: Some(false),
            ssid: None,
            ..Default::default()
        });
        assert!(!c.wifi);
        assert!(c.wifi_hold.is_none());
    }

    #[test]
    fn dnd_spec_matches_tile_sizes_and_sync_holds_toggle() {
        let dnd_spec = &SPEC.specs[DND];
        assert_eq!(dnd_spec.key, "dnd");
        assert_eq!(dnd_spec.sizes, &TILE);
        assert_eq!(dnd_spec.size, 1);

        let mut c = Controls::default();
        c.sync_from(bg::Snapshot { rev: 1, dnd_active: false, ..Default::default() });
        assert!(!c.dnd);

        // Пользователь включил «Не беспокоить»: hold защищает от устаревшего снимка.
        c.dnd = true;
        c.dnd_hold = Some((true, Instant::now() + RADIO_HOLD));
        c.sync_from(bg::Snapshot { rev: 2, dnd_active: false, ..Default::default() });
        assert!(c.dnd);
        assert!(c.dnd_hold.is_some());

        // Подтверждение от системы снимает hold.
        c.sync_from(bg::Snapshot { rev: 3, dnd_active: true, ..Default::default() });
        assert!(c.dnd);
        assert!(c.dnd_hold.is_none());
    }

    fn test_media(key: u64, pos: f32) -> Media {
        Media {
            title: "Track".into(),
            artist: "Artist".into(),
            playing: true,
            pos,
            dur: 100.0,
            at: Instant::now(),
            rate: 0.0,
            art: None,
            key,
            can_seek: true,
            min_seek: 0.0,
            max_seek: 100.0,
            source_name: "Player".into(),
            session_count: 1,
        }
    }

    #[test]
    fn seek_bar_commits_only_on_release() {
        let mut c = Controls::default();
        c.media = Some(test_media(1, 20.0));
        let bar = Rect::new(100.0, 50.0, 200.0, 2.0);
        let seek_id = id(CONTROLS, 23);
        let mut ui = Ui::default();

        // Нажатие на 25% дорожки: только предпросмотр, команда перемотки ещё не отправляется.
        ui.begin_frame((150.0, 51.0), true);
        ui.begin_content(0.0, true);
        ui.pressed = true;
        ui.down = true;
        let tl = c.media.as_ref().unwrap().timeline();
        let (disp, commit, dragging) = c.step_seek_bar(&mut ui, seek_id, bar, tl);
        assert_eq!(disp, 25.0);
        assert_eq!(commit, None);
        assert!(dragging);
        assert_eq!(c.media.as_ref().unwrap().pos, 20.0);
        assert!(c.seek_hold.is_none());
        ui.end_frame();

        // Перетаскивание вперёд на 80% — всё ещё без перемотки.
        ui.begin_frame((260.0, 51.0), true);
        ui.begin_content(0.0, true);
        let tl = c.media.as_ref().unwrap().timeline();
        let (disp, commit, dragging) = c.step_seek_bar(&mut ui, seek_id, bar, tl);
        assert_eq!(disp, 80.0);
        assert_eq!(commit, None);
        assert!(dragging);
        assert_eq!(c.media.as_ref().unwrap().pos, 20.0);
        ui.end_frame();

        // Перетаскивание назад на 40% (даже при уходе курсора за пределы полосы по Y) — без перемотки.
        ui.begin_frame((180.0, 10.0), true);
        ui.begin_content(0.0, true);
        let tl = c.media.as_ref().unwrap().timeline();
        let (disp, commit, dragging) = c.step_seek_bar(&mut ui, seek_id, bar, tl);
        assert_eq!(disp, 40.0);
        assert_eq!(commit, None);
        assert!(dragging);
        ui.end_frame();

        // Отпускание кнопки (за пределами области полосы) — фиксируем конечное значение 40.0.
        ui.begin_frame((180.0, 10.0), true);
        ui.begin_content(0.0, true);
        ui.down = false;
        ui.released = true;
        let tl = c.media.as_ref().unwrap().timeline();
        let (disp, commit, dragging) = c.step_seek_bar(&mut ui, seek_id, bar, tl);
        assert_eq!(disp, 40.0);
        assert_eq!(commit, Some(40.0));
        assert!(!dragging);
        ui.end_frame();
    }

    #[test]
    fn seek_bar_cancels_commit_if_track_changes_mid_drag() {
        let mut c = Controls::default();
        c.media = Some(test_media(1, 20.0));
        let bar = Rect::new(100.0, 50.0, 200.0, 2.0);
        let seek_id = id(CONTROLS, 23);
        let mut ui = Ui::default();

        ui.begin_frame((150.0, 51.0), true);
        ui.begin_content(0.0, true);
        ui.pressed = true;
        ui.down = true;
        let tl = c.media.as_ref().unwrap().timeline();
        let (_, commit, _) = c.step_seek_bar(&mut ui, seek_id, bar, tl);
        assert_eq!(commit, None);
        ui.end_frame();

        // Пока пользователь держал ползунок, переключился трек.
        c.media = Some(test_media(2, 0.0));

        ui.begin_frame((250.0, 51.0), true);
        ui.begin_content(0.0, true);
        ui.down = false;
        ui.released = true;
        let tl = c.media.as_ref().unwrap().timeline();
        let (disp, commit, _) = c.step_seek_bar(&mut ui, seek_id, bar, tl);
        assert_eq!(disp, 0.0);
        assert_eq!(commit, None);
        ui.end_frame();
    }
}
