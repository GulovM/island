//! Страница настроек внутри острова (шестерёнка в ряду вкладок). Сверху — ряд чипов-разделов,
//! под ним только настройки выбранного раздела:
//! - «Внешний вид»: слева цвета (переключатель «Цвет системы», готовые темы, палитра — квадрат
//!   насыщенности/яркости, полоса оттенка, hex) и радиус углов (пока ползунок тянут, остров
//!   «засвечивается» — см. `glowing`); справа стекло, прозрачность, акцентная капля, стиль цветов,
//!   материал, масштаб, подпись о выключенных «Эффектах прозрачности» Windows и «Сбросить внешний вид»;
//! - «Вкладки»: включение/выключение и порядок;
//! - «Система»: автозапуск, «лицо» свёрнутого острова, полоска над развёрнутыми окнами, язык, обновления.
//!
//! Выбранный раздел помнится до выхода из программы. Страница правит рабочую копию `Config` и отдаёт
//! её наружу через `take_change`; применяет и сохраняет изменения главное окно.

use std::time::{Duration, Instant};

use windows::Win32::Graphics::Direct2D::Common::D2D1_COLOR_F;

use crate::anim::Spring;
use crate::config::{CollapsedIcon, Config, DEFAULT_RADIUS, DEFAULT_SCALE, MAX_RADIUS, MAX_SCALE, MIN_SCALE, Material};
use crate::theme::{self, PaletteStyle, Rgb};
use crate::ui::{card, chip_bg, dim, fg, icon, ink, inset, mix, txt, Canvas, Rect, Submit, Ui, WHITE};

use super::{id, PAD, SETTINGS, TOP};

// Номера элементов внутри страницы (см. `super::id`).
const N_SYSTEM: u32 = 1;
const N_CHIP_ACCENT: u32 = 2;
const N_CHIP_BG: u32 = 3;
const N_SV: u32 = 4;
const N_HUE: u32 = 5;
const N_HEX: u32 = 6;
const N_RADIUS: u32 = 7;
const N_AUTOSTART: u32 = 8;
const N_RESET: u32 = 10;
const N_SCALE: u32 = 11;
const N_STRIP: u32 = 12;
/// Занимает три номера подряд (13–15): следующие свободные — 16 и выше.
const N_LANG: u32 = 13;
const N_AUTOUPDATE: u32 = 16;
const N_UPDATE: u32 = 17;
const N_GLASS: u32 = 18;
const N_OPACITY: u32 = 19;
/// Занимает шесть номеров подряд (20–25) — по числу `PRESETS`.
const N_PRESET: u32 = 20;
const N_ACCENT_PILL: u32 = 26;
const N_TODO_CLEAN: u32 = 110;
const N_FREE_LAYOUT: u32 = 111;
const N_HIDE_SHOT: u32 = 112;
const N_POPUP_NOTIFS: u32 = 113;
const N_COLLAPSED_PLAYER: u32 = 114;
const N_COLLAPSED: u32 = 115;
const N_COLLAPSED_TIME: u32 = 117;
const N_SHOT_PREVIEW: u32 = 118;
const N_HEADSET: u32 = 119;
/// Занимает два номера подряд (27–28) — по числу `PALETTE_STYLES`.
const N_PALETTE_STYLE: u32 = 27;
/// Занимает три номера подряд (30–32) — по числу `SECTIONS`.
const N_SECTION: u32 = 30;
/// Занимает пять номеров подряд (33–37) — по числу `MATERIALS`.
const N_MATERIAL: u32 = 33;
/// Группы по номеру вкладки (+0..): переключатель, перетаскивание, переименование, удаление.
/// На каждую группу отведено `TAB_SLOTS` номеров.
const TAB_SLOTS: u32 = 2000;
const N_SWITCH: u32 = 1000;
const N_DRAG: u32 = N_SWITCH + TAB_SLOTS;
const N_EDIT: u32 = N_DRAG + TAB_SLOTS;
const N_DEL: u32 = N_EDIT + TAB_SLOTS;
const N_NAME: u32 = 120;
const N_CREATE: u32 = 121;
const N_CANCEL: u32 = 122;
const N_SCROLL: u32 = 123;
const N_NOTES_SCROLL: u32 = 124;
/// Ползунок стороны свёрнутой чёлки (130) и пять кнопок-иконок (131–135).
const N_FACE_SIDE: u32 = 130;
const N_FACE_ICON: u32 = 131;

/// Раздел страницы настроек.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Section {
    Look,
    Tabs,
    System,
}

const SECTIONS: [(Section, &str); 3] = [(Section::Look, "Внешний вид"), (Section::Tabs, "Вкладки"), (Section::System, "Система")];

/// Ширина левой карточки в двухколоночных разделах.
const LEFT_W: f32 = 290.0;

const ROW_H: f32 = 23.0;
const ROW_PITCH: f32 = 26.0;

const BLACK: D2D1_COLOR_F = D2D1_COLOR_F { r: 0.0, g: 0.0, b: 0.0, a: 1.0 };
const CLEAR_BLACK: D2D1_COLOR_F = D2D1_COLOR_F { r: 0.0, g: 0.0, b: 0.0, a: 0.0 };

/// Готовые темы: (акцент, фон).
const PRESETS: [(&str, &str); 6] = [
    ("#D4AF5E", "#0D0D0D"),
    ("#4DA3FF", "#0B1220"),
    ("#4ADE9B", "#0A1512"),
    ("#FF6B9A", "#160C12"),
    ("#A78BFA", "#110E1B"),
    ("#2F6FED", "#F1F3F6"),
];

/// Стили палитры оформления: Windows (цвета системы) или iOS 26.
pub const PALETTE_STYLES: [(PaletteStyle, &str); 2] = [
    (PaletteStyle::Windows, "Windows"),
    (PaletteStyle::Ios, "macOS"),
];

pub fn palette_style_from_idx(idx: usize) -> PaletteStyle {
    match idx {
        1 => PaletteStyle::Ios,
        _ => PaletteStyle::Windows,
    }
}

pub fn palette_style_idx(style: PaletteStyle) -> usize {
    match style {
        PaletteStyle::Windows => 0,
        PaletteStyle::Ios => 1,
    }
}

/// Системные материалы тела острова (iOS 26 Liquid Glass).
pub const MATERIALS: [(Material, &str); 5] = [
    (Material::Ultrathin, "Ultrathin"),
    (Material::Thin, "Thin"),
    (Material::Regular, "Regular"),
    (Material::Thick, "Thick"),
    (Material::Chrome, "Chrome"),
];


/// Время жизни кэша проверки системных эффектов прозрачности (1 секунда).
pub const TRANSPARENCY_TTL: Duration = Duration::from_secs(1);

/// Проверяет, свеж ли кэш значения: если с момента проверки прошло меньше `ttl`, возвращает значение из кэша.
pub fn cached_transparency(cache: Option<(Instant, bool)>, now: Instant, ttl: Duration) -> Option<bool> {
    match cache {
        Some((at, val)) if now.saturating_duration_since(at) < ttl => Some(val),
        _ => None,
    }
}

pub fn material_from_idx(idx: usize) -> Material {
    match idx {
        0 => Material::Ultrathin,
        1 => Material::Thin,
        2 => Material::Regular,
        3 => Material::Thick,
        4 => Material::Chrome,
        _ => Material::Regular,
    }
}

pub fn material_idx(m: Material) -> usize {
    match m {
        Material::Ultrathin => 0,
        Material::Thin => 1,
        Material::Regular => 2,
        Material::Thick => 3,
        Material::Chrome => 4,
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Target {
    Accent,
    Bg,
}

/// Выбранный для редактирования край свёрнутой чёлки.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
enum FaceSide {
    #[default]
    Left,
    Right,
}

fn collapsed_icon_glyph(opt: CollapsedIcon) -> &'static str {
    match opt {
        CollapsedIcon::None => icon::NONE,
        CollapsedIcon::Layout => icon::KEYBOARD,
        CollapsedIcon::Wifi => icon::WIFI,
        CollapsedIcon::Bluetooth => icon::BLUETOOTH,
        CollapsedIcon::Battery => icon::BATTERY,
    }
}

/// Состояние перетаскивания строки вкладки мышью.
#[derive(Clone, Copy, Debug)]
struct TabDrag {
    /// Номер перетаскиваемой вкладки (индекс в `rows`).
    tab: usize,
    /// Координаты мыши в момент нажатия.
    press_pos: (f32, f32),
    /// Смещение курсора от верхнего края строки в момент нажатия.
    grab_y: f32,
    /// Движение превысило порог гистерезиса: жест стал перетаскиванием, а не кликом.
    live: bool,
    /// Целевая позиция в списке `order`.
    target: usize,
}

pub struct Settings {
    /// Рабочая копия настроек; наружу уходит через `take_change`.
    cfg: Config,
    changed: bool,
    target: Target,
    /// Редактируемый цвет в HSV: оттенок не теряется, когда насыщенность или яркость доходят до нуля.
    hsv: [f32; 3],
    /// Ползунок радиуса сейчас тянут.
    glow: bool,
    /// Значение масштаба, пока ползунок тянут: применяется при отпускании мыши
    /// (иначе панель меняет размер под курсором и ползунок «убегает»).
    scale_drag: Option<f32>,
    autostart: bool,
    /// Вертикальные позиции строк вкладок по их номеру (плавная перестановка).
    /// Положение строки списка вкладок по номеру вкладки.
    rows: Vec<Spring>,
    rows_ready: bool,
    tab_drag: Option<TabDrag>,
    /// Собственная вкладка (позиция в `Config::custom`), чьё название сейчас правят в форме справа.
    renaming: Option<usize>,
    /// Собственная вкладка, у которой нажата корзина и ждёт подтверждения.
    confirm_del: Option<usize>,
    /// Выбранный раздел: помнится, пока программа работает (в конфиг не пишется).
    section: Section,
    /// Какой край свёрнутой чёлки сейчас редактируется в разделе «Система».
    face_side: FaceSide,
    /// Кэш состояния «Эффектов прозрачности» Windows: (время проверки, значение).
    transparency_cache: Option<(Instant, bool)>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            cfg: Config::default(),
            changed: false,
            target: Target::Accent,
            hsv: theme::rgb_to_hsv(theme::DEFAULT_ACCENT),
            glow: false,
            scale_drag: None,
            autostart: false,
            rows: Vec::new(),
            rows_ready: false,
            tab_drag: None,
            renaming: None,
            confirm_del: None,
            section: Section::Look,
            face_side: FaceSide::Left,
            transparency_cache: None,
        }
    }
}

/// Двухколоночный раздел: левая карточка фиксированной ширины, правая — остаток.
fn split(r: Rect) -> (Rect, Rect) {
    let lc = Rect::new(r.x, r.y, LEFT_W, r.h);
    let rx = lc.right() + 10.0;
    (lc, Rect::new(rx, r.y, r.right() - rx, r.h))
}

/// Тонкий горизонтальный разделитель между параметрами в разделе «Система».
unsafe fn param_divider(cv: &Canvas, x: f32, w: f32, y: &mut f32) {
    *y += 6.0;
    let c = theme::get().hairline;
    let line_col = D2D1_COLOR_F { a: c.a.max(0.09), ..c };
    cv.rr(Rect::new(x, *y, w, 1.0), 0.5, line_col);
    *y += 7.0;
}

fn col(c: Rgb) -> D2D1_COLOR_F {
    D2D1_COLOR_F { r: c[0], g: c[1], b: c[2], a: 1.0 }
}

fn rgb_of(c: D2D1_COLOR_F) -> Rgb {
    [c.r, c.g, c.b]
}

/// Доля ползунка (0..1) → множитель к DPI. Шаг — 5 п.п. суммарного масштаба (DPI × множитель),
/// именно его пользователь видит в подписи.
fn snap_scale(frac: f32, dpi: f32) -> f32 {
    let v = MIN_SCALE + frac.clamp(0.0, 1.0) * (MAX_SCALE - MIN_SCALE);
    (((v * dpi * 20.0).round() / 20.0) / dpi).clamp(MIN_SCALE, MAX_SCALE)
}

fn close(a: Rgb, b: Rgb) -> bool {
    (0..3).all(|i| (a[i] - b[i]).abs() < 1.0 / 255.0)
}

impl Settings {
    /// Страница открылась: берём актуальные настройки.
    pub fn load(&mut self, cfg: &Config) {
        self.cfg = cfg.clone();
        self.changed = false;
        self.glow = false;
        self.autostart = crate::sys::autostart_enabled();
        self.rows_ready = false;
        self.tab_drag = None;
        self.hsv = theme::rgb_to_hsv(self.current());
        self.transparency_cache = None;
        crate::update::mark_notes_seen();
    }

    /// Состояние «Эффектов прозрачности» Windows с кэшированием до 1 секунды.
    fn transparency_enabled(&mut self) -> bool {
        let now = Instant::now();
        if let Some(val) = cached_transparency(self.transparency_cache, now, TRANSPARENCY_TTL) {
            return val;
        }
        let fresh = crate::sys::transparency_enabled();
        self.transparency_cache = Some((now, fresh));
        fresh
    }

    /// Конфиг перечитан из файла, пока страница закрыта.
    pub fn set_config(&mut self, cfg: &Config) {
        if !self.changed {
            self.cfg = cfg.clone();
            self.rows_ready = false;
            self.tab_drag = None;
        }
    }

    /// Изменённые настройки (однократно).
    pub fn take_change(&mut self) -> Option<Config> {
        if std::mem::take(&mut self.changed) {
            Some(self.cfg.clone())
        } else {
            None
        }
    }

    /// Остров должен светиться: ползунок радиуса тянут.
    pub fn glowing(&self) -> bool {
        self.glow
    }
    pub fn step(&mut self, dt: f32) {
        for r in &mut self.rows {
            r.step(dt);
            if r.settled() {
                r.snap();
            }
        }
    }

    pub fn animating(&self) -> bool {
        self.rows.iter().any(|r| !r.settled())
    }

    /// Редактируемый цвет: при «Цвет системы» — тот, что сейчас реально на острове.
    fn current(&self) -> Rgb {
        let pal = theme::get();
        match (self.cfg.system_colors, self.target) {
            (true, Target::Accent) => rgb_of(pal.accent),
            (true, Target::Bg) => rgb_of(pal.bg),
            (false, Target::Accent) => self.cfg.accent,
            (false, Target::Bg) => self.cfg.bg,
        }
    }

    fn set_color(&mut self, c: Rgb) {
        match self.target {
            Target::Accent => self.cfg.accent = c,
            Target::Bg => self.cfg.bg = c,
        }
        self.cfg.system_colors = false;
        self.changed = true;
    }

    /// Применяет `hsv` как цвет выбранной цели.
    fn set_hsv(&mut self, hsv: [f32; 3]) {
        self.hsv = hsv;
        self.set_color(theme::hsv_to_rgb(hsv));
    }

    /// Порядок вкладок: `order[позиция] = номер вкладки`.
    fn order(&self) -> Vec<usize> {
        self.cfg.ordered_tabs()
    }

    /// Вкладка выключена: скрыта в конфиге или не поместилась в лимит включённых.
    fn hidden(&self, tab: usize) -> bool {
        !self.cfg.visible_tabs().contains(&tab)
    }

    fn set_hidden(&mut self, tab: usize, hide: bool) {
        let key = self.cfg.tab_key(tab);
        self.cfg.hidden_tabs.retain(|h| !h.eq_ignore_ascii_case(&key));
        if hide {
            self.cfg.hidden_tabs.push(key);
        }
        self.changed = true;
    }

    fn move_tab(&mut self, from: usize, to: usize) {
        let mut order = self.order();
        if from >= order.len() || to >= order.len() || from == to {
            return;
        }
        let tab = order.remove(from);
        order.insert(to, tab);
        self.cfg.tabs = order.iter().map(|&i| self.cfg.tab_key(i)).collect();
        self.changed = true;
    }

    /// Создаёт собственную вкладку; если включённых уже 8, она остаётся выключенной.
    fn create_tab(&mut self, name: &str) {
        let name = crate::config::clean_tab_name(name);
        if name.is_empty() {
            return;
        }
        let id = self.cfg.next_custom_id();
        self.cfg.custom.push(crate::config::CustomTab { id, name, layout: String::new() });
        let tab = crate::tabs::CUSTOM_BASE + self.cfg.custom.len() - 1;
        if !self.cfg.visible_tabs().contains(&tab) {
            self.set_hidden(tab, true);
        }
        self.rows_ready = false;
        self.changed = true;
    }

    fn rename_tab(&mut self, k: usize, name: &str) {
        let name = crate::config::clean_tab_name(name);
        if let (Some(c), false) = (self.cfg.custom.get_mut(k), name.is_empty()) {
            c.name = name;
            self.changed = true;
        }
    }

    /// Удаляет собственную вкладку вместе с её записями в порядке и в списке выключенных.
    fn delete_tab(&mut self, k: usize) {
        let key = self.cfg.tab_key(crate::tabs::CUSTOM_BASE + k);
        if self.cfg.custom.get(k).is_none() {
            return;
        }
        self.cfg.custom.remove(k);
        self.cfg.tabs.retain(|t| !t.eq_ignore_ascii_case(&key));
        self.cfg.hidden_tabs.retain(|t| !t.eq_ignore_ascii_case(&key));
        self.renaming = None;
        self.confirm_del = None;
        self.rows_ready = false;
        self.tab_drag = None;
        self.changed = true;
    }

    fn reset(&mut self) {
        let d = Config::default();
        self.cfg.accent = d.accent;
        self.cfg.bg = d.bg;
        self.cfg.system_colors = false;
        self.cfg.corner_radius = DEFAULT_RADIUS;
        self.cfg.glass = d.glass;
        self.cfg.glass_opacity = d.glass_opacity;
        self.cfg.material = d.material;
        self.cfg.palette_style = d.palette_style;
        self.cfg.accent_pill = d.accent_pill;
        self.cfg.ui_scale = DEFAULT_SCALE;
        self.scale_drag = None;
        // Встроенные вкладки включены, собственные выключены: так включённых не больше лимита.
        self.cfg.hidden_tabs = self.cfg.custom.iter().enumerate().map(|(i, _)| self.cfg.tab_key(crate::tabs::CUSTOM_BASE + i)).collect();
        self.cfg.tabs = self.cfg.tab_keys().into_iter().map(|(_, k)| k).collect();
        self.cfg.idle_face = true;
        self.cfg.collapsed_time = d.collapsed_time;
        self.cfg.collapsed_left = d.collapsed_left;
        self.cfg.collapsed_right = d.collapsed_right;
        self.cfg.strip_over_maximized = d.strip_over_maximized;
        self.hsv = theme::rgb_to_hsv(self.current());
        self.changed = true;
    }

    pub unsafe fn draw(&mut self, ui: &mut Ui, cv: &Canvas, w: f32, h: f32) {
        // Если цвет поменяли снаружи (тема, hex, сброс), HSV пересчитывается; оттенок у серых сохраняем.
        let cur = self.current();
        if !close(theme::hsv_to_rgb(self.hsv), cur) {
            let n = theme::rgb_to_hsv(cur);
            self.hsv = if n[1] < 0.01 || n[2] < 0.01 { [self.hsv[0], n[1], n[2]] } else { n };
        }

        // Разделы: ряд чипов над карточками, выбранный залит акцентом.
        let mut cx = PAD;
        for (k, (sec, label)) in SECTIONS.iter().enumerate() {
            let cw = cv.text_w(label, &cv.g.fonts.small_c) + 24.0;
            if ui.chip(cv, id(SETTINGS, N_SECTION + k as u32), Rect::new(cx, TOP, cw, 20.0), label, self.section == *sec)
                && self.section != *sec
            {
                self.section = *sec;
                // Строки вкладок встают на место без анимации из старых позиций.
                self.rows_ready = false;
                self.tab_drag = None;
                self.renaming = None;
                self.confirm_del = None;
            }
            cx += cw + 6.0;
        }
        let top = TOP + 28.0;
        let body = Rect::new(PAD, top, w - 2.0 * PAD, h - top - PAD);
        if self.section != Section::Look {
            self.glow = false;
        }
        match self.section {
            Section::Look => {
                let (lc, rc) = split(body);
                cv.card(lc);
                cv.card(rc);
                self.colors(ui, cv, lc);
                self.look(ui, cv, rc);
            }
            Section::Tabs => {
                let lw = (body.w - 200.0).max(300.0);
                let lc = Rect::new(body.x, body.y, lw, body.h);
                let rc = Rect::new(lc.right() + 10.0, body.y, body.right() - lc.right() - 10.0, body.h);
                cv.card(lc);
                cv.card(rc);
                self.tab_list(ui, cv, lc);
                self.tab_form(ui, cv, rc);
            }
            Section::System => {
                let (lc, rc) = split(body);
                cv.card(lc);
                cv.card(rc);
                self.behaviour(ui, cv, lc);
                self.updates(ui, cv, rc);
            }
        }

        // Масштаб, выбранный ползунком, применяется, когда мышь отпущена.
        if !ui.down {
            if let Some(v) = self.scale_drag.take() {
                if (v - self.cfg.ui_scale).abs() > 0.001 {
                    self.cfg.ui_scale = v;
                    self.changed = true;
                }
            }
        }
        ui.paint_tip(cv, Rect::new(0.0, 0.0, w, h));
    }

    // ---------- «Внешний вид», левая карточка: цвета и радиус ----------

    unsafe fn colors(&mut self, ui: &mut Ui, cv: &Canvas, lc: Rect) {
        let f = &cv.g.fonts;
        let x = lc.x + 10.0;
        let iw = lc.w - 20.0;
        let mut y = lc.y + 9.0;

        // «Цвет системы».
        cv.text("Цвет системы", Rect::new(x, y, iw - 40.0, 13.0), &f.body, txt());
        cv.text("Как в Windows и Wallpaper Engine", Rect::new(x, y + 13.0, iw - 40.0, 11.0), &f.small, dim());
        let mut sys = self.cfg.system_colors;
        if ui.switch(cv, id(SETTINGS, N_SYSTEM), Rect::new(lc.right() - 40.0, y + 4.0, 30.0, 16.0), &mut sys, true) {
            self.cfg.system_colors = sys;
            self.changed = true;
        }
        y += 34.0;
        let sys = self.cfg.system_colors;

        // Что красим и готовые темы.
        let w_accent = cv.chip_w("Акцент");
        let w_bg = cv.chip_w("Фон");
        if ui.chip(cv, id(SETTINGS, N_CHIP_ACCENT), Rect::new(x, y, w_accent, 18.0), "Акцент", self.target == Target::Accent) {
            self.target = Target::Accent;
        }
        if ui.chip(cv, id(SETTINGS, N_CHIP_BG), Rect::new(x + w_accent + 4.0, y, w_bg, 18.0), "Фон", self.target == Target::Bg) {
            self.target = Target::Bg;
        }
        let chips_end = x + w_accent + 4.0 + w_bg;
        let presets_w = (PRESETS.len() - 1) as f32 * 21.0 + 16.0;
        let presets_x = if chips_end + 12.0 + presets_w <= lc.right() - 10.0 {
            (chips_end + 12.0).max(x + 124.0)
        } else {
            y += 24.0;
            x
        };
        let swatch_y = y + 9.0;
        for (i, (a, b)) in PRESETS.iter().enumerate() {
            let a = theme::parse_hex(a).unwrap_or(theme::DEFAULT_ACCENT);
            let b = theme::parse_hex(b).unwrap_or(theme::DEFAULT_BG);
            let selected = !self.cfg.system_colors && close(self.cfg.accent, a) && close(self.cfg.bg, b);
            let cx = presets_x + i as f32 * 21.0 + 8.0;
            if ui.swatch(cv, id(SETTINGS, N_PRESET + i as u32), cx, swatch_y, 7.5, col(b), col(a), selected) {
                self.cfg.accent = a;
                self.cfg.bg = b;
                self.cfg.system_colors = false;
                self.changed = true;
            }
        }
        y += 26.0;

        // Полная палитра. При «Цвет системы» она только показывает текущие цвета.
        let dimmed = Canvas { g: cv.g, alpha: cv.alpha * if sys { 0.4 } else { 1.0 }, accent: cv.accent };
        let sv = Rect::new(x, y, iw, 116.0);
        let hue_c = theme::hsv_to_rgb([self.hsv[0], 1.0, 1.0]);
        dimmed.gradient_stops(sv, 6.0, &[(0.0, WHITE), (1.0, col(hue_c))], true);
        dimmed.gradient_stops(sv, 6.0, &[(0.0, CLEAR_BLACK), (1.0, BLACK)], false);
        if !sys {
            if let Some((px, py)) = ui.drag_area(id(SETTINGS, N_SV), sv) {
                self.set_hsv([self.hsv[0], px, 1.0 - py]);
            }
        }
        let (mx, my) = (sv.x + sv.w * self.hsv[1], sv.y + sv.h * (1.0 - self.hsv[2]));
        dimmed.circle(mx, my, 6.2, WHITE);
        dimmed.circle(mx, my, 4.8, col(self.current()));
        y += 124.0;

        let hue = Rect::new(x, y, iw, 12.0);
        let stops: Vec<(f32, D2D1_COLOR_F)> =
            (0..=6).map(|i| (i as f32 / 6.0, col(theme::hsv_to_rgb([i as f32 * 60.0, 1.0, 1.0])))).collect();
        dimmed.gradient_stops(hue, 6.0, &stops, true);
        if !sys {
            let hit = Rect::new(hue.x, hue.y - 4.0, hue.w, hue.h + 8.0);
            if let Some((px, _)) = ui.drag_area(id(SETTINGS, N_HUE), hit) {
                self.set_hsv([(px * 360.0).min(359.99), self.hsv[1], self.hsv[2]]);
            }
        }
        let hx = hue.x + hue.w * (self.hsv[0] / 360.0);
        dimmed.circle(hx, hue.cy(), 7.0, WHITE);
        dimmed.circle(hx, hue.cy(), 5.6, col(hue_c));
        y += 20.0;

        // Hex: поле показывает цвет и принимает ввод #RRGGBB.
        let hex_id = id(SETTINGS, N_HEX);
        let hex = theme::to_hex(self.current());
        if !ui.has_focus(hex_id) {
            if ui.field_text(hex_id) != hex {
                ui.set_field_text(hex_id, &hex);
            }
        } else if !sys {
            if let Some(c) = theme::parse_hex(&ui.field_text(hex_id)) {
                if !close(c, self.current()) {
                    self.set_color(c);
                }
            }
        }
        let hex_r = Rect::new(x, y, iw - 30.0, 24.0);
        ui.text_field_ex(cv, hex_id, hex_r, "#RRGGBB", icon::CONTRAST, Submit::None);
        // Нераспознанный ввод (опечатка, не 6 знаков) молча не применялся — теперь поле подсвечивается,
        // пока текст не станет валидным цветом или не исчезнет фокус.
        let hex_text = ui.field_text(hex_id);
        if ui.has_focus(hex_id) && !hex_text.is_empty() && theme::parse_hex(&hex_text).is_none() {
            cv.rr_line(hex_r, 10.0, crate::ui::status_red(), 1.5);
        }
        cv.circle(lc.right() - 10.0 - 11.0, y + 12.0, 10.0, chip_bg());
        cv.circle(lc.right() - 10.0 - 11.0, y + 12.0, 8.6, col(self.current()));
        y += 36.0;

        // Радиус углов.
        cv.text("Радиус углов", Rect::new(x, y, 140.0, 13.0), &f.body, txt());
        cv.text(&format!("{} px", self.cfg.corner_radius.round() as i32), Rect::new(lc.right() - 70.0, y, 60.0, 13.0), &f.body_r, dim());
        y += 21.0;
        let mut frac = self.cfg.corner_radius / MAX_RADIUS;
        let rid = id(SETTINGS, N_RADIUS);
        if ui.slider_thin(cv, rid, Rect::new(x + 6.0, y, iw - 12.0, 14.0), &mut frac) {
            self.cfg.corner_radius = (frac * MAX_RADIUS).round();
            self.changed = true;
        }
        self.glow = ui.is_dragging(rid);
    }

    /// Строка «Версия … / Проверить»: ручная проверка обновлений и предложение установить найденное.
    unsafe fn update_row(&mut self, ui: &mut Ui, cv: &Canvas, x: f32, y: f32, iw: f32) {
        use crate::i18n::pick;
        use crate::update::{self, State};
        let f = &cv.g.fonts;
        let ver = update::VERSION;
        let (text, label, accent) = match update::state() {
            State::Idle => (format!("{} {ver}", pick("Версия", "Version")), "Проверить", false),
            State::Checking => (pick("Проверяем…", "Checking…").to_string(), "Проверка…", false),
            State::UpToDate => (format!("{} {ver} — {}", pick("Версия", "Version"), pick("актуальная", "up to date")), "Проверить", false),
            State::Available(r) => (format!("{} {}", pick("Доступна версия", "Version available:"), r.version), "Установить", true),
            State::Downloading => (pick("Скачиваем и устанавливаем…", "Downloading and installing…").to_string(), "Установка…", false),
            State::Failed(msg) => (crate::i18n::tr(msg).into_owned(), "Повторить", false),
        };
        let bw = 104.0;
        let col = if accent { cv.accent } else { dim() };
        cv.text(&text, Rect::new(x, y, iw - bw - 8.0, 22.0), &f.small, col);
        let (bg, fg) = if accent { (cv.accent, ink()) } else { (chip_bg(), txt()) };
        let clicked = ui.solid_button(cv, id(SETTINGS, N_UPDATE), Rect::new(x + iw - bw, y, bw, 22.0), label, bg, fg, 7.0);
        if clicked && !update::busy() {
            if update::available() {
                update::install();
            } else {
                update::check(false);
            }
        }
    }

    // ---------- «Внешний вид», правая карточка: стекло, масштаб, сброс ----------

    unsafe fn look(&mut self, ui: &mut Ui, cv: &Canvas, rc: Rect) {
        let f = &cv.g.fonts;
        let x = rc.x + 10.0;
        let iw = rc.w - 20.0;
        let mut y = rc.y + 9.0;

        let glass_on = self.cfg.glass;

        // Стекло и акцентная капля: компактные переключатели в одной строке
        cv.text("Стекло", Rect::new(x, y, 48.0, 20.0), &f.body, txt());
        let mut glass = self.cfg.glass;
        if ui.switch(cv, id(SETTINGS, N_GLASS), Rect::new(x + 50.0, y + 2.0, 30.0, 16.0), &mut glass, true) {
            self.cfg.glass = glass;
            self.changed = true;
        }

        // Подпись и переключатель стоят рядом, группа прижата вправо; ширина подписи — по измеренному тексту (RU/EN).
        let pill_w = cv.text_w("Акцентная капля", &f.body);
        let pill_x = (rc.right() - 10.0 - 30.0 - 8.0 - pill_w).max(x + 92.0);
        let pill_sw_x = pill_x + pill_w + 8.0;
        cv.text("Акцентная капля", Rect::new(pill_x, y, pill_w + 2.0, 20.0), &f.body, txt());
        let mut accent_pill = self.cfg.accent_pill;
        if ui.switch(cv, id(SETTINGS, N_ACCENT_PILL), Rect::new(pill_sw_x, y + 2.0, 30.0, 16.0), &mut accent_pill, true) {
            self.cfg.accent_pill = accent_pill;
            self.changed = true;
        }
        y += 24.0;

        // Если в Windows выключены эффекты прозрачности, стекло отображается без размытия.
        if glass_on && !self.transparency_enabled() {
            cv.text("Нет размытия: в Windows выключены эффекты прозрачности", Rect::new(x, y, iw, 12.0), &f.small, dim());
            y += 16.0;
        }

        // Стиль цветов: системный Windows или macOS (системные цвета iOS 26 Liquid Glass)
        cv.text("Стиль цветов", Rect::new(x, y, 110.0, 18.0), &f.body, txt());
        let widths: Vec<f32> = PALETTE_STYLES.iter().map(|&(_, label)| cv.chip_w(label)).collect();
        let total_w = crate::ui::chips_total_width(&widths, 4.0);
        let mut cx = if x + 110.0 + total_w <= rc.right() - 10.0 {
            rc.right() - 10.0 - total_w
        } else {
            y += 22.0;
            x
        };
        let cur_style_idx = palette_style_idx(self.cfg.palette_style);
        for (k, &(_, label)) in PALETTE_STYLES.iter().enumerate() {
            let w = widths[k];
            if ui.chip(cv, id(SETTINGS, N_PALETTE_STYLE + k as u32), Rect::new(cx, y, w, 18.0), label, cur_style_idx == k) {
                self.cfg.palette_style = palette_style_from_idx(k);
                self.changed = true;
            }
            cx += w + 4.0;
        }
        y += 26.0;

        // Плотность стекла зависит от стиля: в Windows ползунок «Прозрачность», в macOS выбор «Материал».
        // Скрытая настройка в конфиге сохраняется, но на вид не влияет (`glass::effective_density`).
        if self.cfg.palette_style == PaletteStyle::Windows {
            // Прозрачность тела: 0% — самое прозрачное из допустимого (`glass::MIN_BODY_ALPHA`), 100% — сплошное.
            cv.text("Прозрачность", Rect::new(x, y, 170.0, 13.0), &f.body, if glass_on { txt() } else { dim() });
            cv.text(&format!("{}%", self.cfg.glass_opacity.round() as i32), Rect::new(rc.right() - 70.0, y, 60.0, 13.0), &f.body_r, dim());
            y += 21.0;
            let slider = Rect::new(x + 6.0, y, iw - 12.0, 14.0);
            if glass_on {
                let mut frac = self.cfg.glass_opacity / 100.0;
                if ui.slider_thin(cv, id(SETTINGS, N_OPACITY), slider, &mut frac) {
                    self.cfg.glass_opacity = (frac * 100.0).clamp(0.0, 100.0);
                    self.changed = true;
                }
            } else {
                let frac = self.cfg.glass_opacity / 100.0;
                ui.slider_thin_disabled(cv, slider, frac);
            }
            y += 26.0;
        } else {
            // Материал стекла (iOS 26 Liquid Glass): 5 вариантов плотности. Активен только со стеклом.
            cv.text("Материал", Rect::new(x, y, iw, 13.0), &f.body, if glass_on { txt() } else { dim() });
            y += 18.0;
            let cur_mat_idx = material_idx(self.cfg.material);
            let mut mcx = x;
            let widths: Vec<f32> = MATERIALS.iter().map(|&(_, label)| cv.chip_w(label)).collect();
            // Чипы ужимаются, чтобы весь ряд помещался в карточку.
            let chips_w: f32 = crate::ui::chips_total_width(&widths, 4.0);
            let mat_k = (iw / chips_w).min(1.0);
            for (k, &(_, label)) in MATERIALS.iter().enumerate() {
                let mw = widths[k] * mat_k;
                let mr = Rect::new(mcx, y, mw, 18.0);
                let sel = cur_mat_idx == k;
                if glass_on {
                    if ui.chip(cv, id(SETTINGS, N_MATERIAL + k as u32), mr, label, sel) {
                        self.cfg.material = material_from_idx(k);
                        self.changed = true;
                    }
                } else {
                    let bg = if sel {
                        D2D1_COLOR_F { a: 0.30, ..dim() }
                    } else {
                        D2D1_COLOR_F { a: 0.12, ..dim() }
                    };
                    cv.rr(mr, mr.h / 2.0, bg);
                    cv.hairline(mr, mr.h / 2.0);
                    let fg = if sel {
                        D2D1_COLOR_F { a: 0.60, ..dim() }
                    } else {
                        D2D1_COLOR_F { a: 0.35, ..dim() }
                    };
                    cv.text(label, mr, &cv.g.fonts.small_c, fg);
                }
                mcx += mw + 4.0;
            }
            y += 26.0;
        }

        // Масштаб интерфейса (шаг 0.05): применяется, когда мышь отпущена.
        let shown = self.scale_drag.unwrap_or(self.cfg.ui_scale);
        let dpi = crate::wnd::dpi_factor();
        cv.text("Масштаб интерфейса", Rect::new(x, y, 170.0, 13.0), &f.body, txt());
        cv.text(&format!("{}%", (shown * dpi * 100.0).round() as i32), Rect::new(rc.right() - 70.0, y, 60.0, 13.0), &f.body_r, dim());
        y += 21.0;
        let mut frac = (shown - MIN_SCALE) / (MAX_SCALE - MIN_SCALE);
        let sid = id(SETTINGS, N_SCALE);
        if ui.slider_thin(cv, sid, Rect::new(x + 6.0, y, iw - 12.0, 14.0), &mut frac) {
            self.scale_drag = Some(snap_scale(frac, dpi));
        }

        let reset = Rect::new(x, rc.bottom() - 10.0 - 22.0, iw, 22.0);
        if ui.solid_button(cv, id(SETTINGS, N_RESET), reset, "Сбросить внешний вид", chip_bg(), txt(), 7.0) {
            self.reset();
        }
    }

    // ---------- «Вкладки»: включение и порядок ----------

    unsafe fn tab_list(&mut self, ui: &mut Ui, cv: &Canvas, rc: Rect) {
        let f = &cv.g.fonts;
        let x = rc.x + 10.0;
        let iw = rc.w - 20.0;
        let y = rc.y + 9.0;
        cv.text("ВКЛАДКИ — ВКЛЮЧЕНИЕ И ПОРЯДОК", Rect::new(x, y, iw - 54.0, 11.0), &f.caps, dim());
        let order = self.order();
        let visible = self.cfg.visible_tabs().len();
        let max = crate::config::MAX_ENABLED_TABS;
        cv.text(&format!("{visible} / {max}"), Rect::new(rc.right() - 64.0, y - 1.0, 54.0, 13.0), &f.body_r, if visible >= max { cv.accent } else { dim() });
        let slots = crate::tabs::CUSTOM_BASE + self.cfg.custom.len();
        if self.rows.len() != slots {
            self.rows.resize_with(slots, || Spring::new(0.0, 520.0, 38.0));
            self.rows_ready = false;
        }
        if !self.rows_ready {
            for (pos, &tab) in order.iter().enumerate() {
                self.rows[tab].target = pos as f32 * ROW_PITCH;
                self.rows[tab].snap();
            }
            self.rows_ready = true;
        }
        let view = Rect::new(rc.x + 4.0, y + 16.0, rc.w - 8.0, (rc.bottom() - y - 22.0).max(0.0));
        let scroll_id = id(SETTINGS, N_SCROLL);
        let off = ui.scroll_begin(cv, scroll_id, view, order.len() as f32 * ROW_PITCH);

        let mut dropped: Option<(usize, usize)> = None;
        if let Some(mut d) = self.tab_drag.take() {
            if let Some(cur_pos) = order.iter().position(|&t| t == d.tab) {
                if order.len() > 1 {
                    let drag_id = id(SETTINGS, N_DRAG + d.tab as u32);
                    let ptr = ui.pointer();
                    if ui.is_dragging(drag_id) {
                        if !d.live && (ptr.0 - d.press_pos.0).hypot(ptr.1 - d.press_pos.1) > 4.0 {
                            d.live = true;
                        }
                        if d.live {
                            const SCROLL_ZONE: f32 = 16.0;
                            const SCROLL_SPEED: f32 = 3.0;
                            if ptr.1 < view.y + SCROLL_ZONE {
                                ui.scroll_jump(scroll_id, (off - SCROLL_SPEED).max(0.0));
                            } else if ptr.1 > view.bottom() - SCROLL_ZONE {
                                ui.scroll_jump(scroll_id, off + SCROLL_SPEED);
                            }

                            let max_y = ((order.len() - 1) as f32 * ROW_PITCH).max(0.0);
                            let drag_y = (ptr.1 - d.grab_y - view.y + off).clamp(0.0, max_y);
                            self.rows[d.tab].value = drag_y;
                            self.rows[d.tab].target = drag_y;
                            self.rows[d.tab].snap();

                            let drag_cy = drag_y + ROW_H / 2.0;
                            let mut target_slot = 0;
                            let mut acc = 0.0f32;
                            for (k, _) in order.iter().filter(|&&t| t != d.tab).enumerate() {
                                let mid = acc + ROW_H / 2.0;
                                if drag_cy > mid {
                                    target_slot = k + 1;
                                }
                                acc += ROW_PITCH;
                            }
                            d.target = target_slot;

                            let mut virt = order.clone();
                            virt.remove(cur_pos);
                            virt.insert(d.target, d.tab);
                            for (pos, &t) in virt.iter().enumerate() {
                                if t != d.tab {
                                    self.rows[t].target = pos as f32 * ROW_PITCH;
                                }
                            }
                        }
                        self.tab_drag = Some(d);
                    } else if d.live {
                        let target_slot = d.target.min(order.len() - 1);
                        dropped = Some((cur_pos, target_slot));
                        let mut virt = order.clone();
                        virt.remove(cur_pos);
                        virt.insert(target_slot, d.tab);
                        for (pos, &t) in virt.iter().enumerate() {
                            self.rows[t].target = pos as f32 * ROW_PITCH;
                        }
                    }
                }
            }
        }

        let live_drag_tab = self
            .tab_drag
            .as_ref()
            .filter(|d| d.live)
            .map(|d| d.tab)
            .or_else(|| dropped.map(|(from, _)| order[from]));
        if live_drag_tab.is_none() {
            for (pos, &tab) in order.iter().enumerate() {
                self.rows[tab].target = pos as f32 * ROW_PITCH;
            }
        }

        let mut draw_order = order.clone();
        if let Some(drag_tab) = live_drag_tab {
            if let Some(p) = draw_order.iter().position(|&t| t == drag_tab) {
                draw_order.remove(p);
                draw_order.push(drag_tab);
            }
        }

        let mut edit: Option<usize> = None;
        let mut del: Option<usize> = None;
        for &tab in &draw_order {
            let is_dragged = live_drag_tab == Some(tab);
            let drag_id = id(SETTINGS, N_DRAG + tab as u32);
            let hv = ui.hover_of(drag_id);
            let r = Rect::new(x, view.y + self.rows[tab].value - off, iw - 6.0, ROW_H);
            if is_dragged {
                cv.rr(r, 6.0, mix(card(), fg(), 0.12));
                cv.rr_line(r, 6.0, mix(fg(), cv.accent, 0.45), 1.2);
            } else {
                let bg = if hv > 0.001 && live_drag_tab.is_none() {
                    mix(inset(), fg(), 0.035 * hv)
                } else {
                    inset()
                };
                cv.rr(r, 6.0, bg);
            }
            let hidden = self.hidden(tab);
            let mut on = !hidden;
            // Последняя видимая вкладка не выключается, а сверх лимита включить нельзя.
            let can_toggle = if hidden { visible < max } else { visible > 1 };
            if ui.switch(cv, id(SETTINGS, N_SWITCH + tab as u32), Rect::new(r.x + 6.0, r.y + 2.5, 30.0, 16.0), &mut on, can_toggle) {
                self.set_hidden(tab, !on);
            }
            let custom = tab.checked_sub(crate::tabs::CUSTOM_BASE);
            if let Some(k) = custom {
                let pencil = Rect::new(r.right() - 64.0, r.y + 1.5, 18.0, 18.0);
                let bin = Rect::new(r.right() - 43.0, r.y + 1.5, 18.0, 18.0);
                if ui.icon_button(cv, id(SETTINGS, N_EDIT + tab as u32), pencil, icon::EDIT, self.renaming == Some(k), crate::i18n::pick("Переименовать", "Rename")) {
                    edit = Some(k);
                }
                // Первое нажатие корзины просит подтверждения, второе удаляет.
                let confirm = self.confirm_del == Some(k);
                let del_tip = if confirm {
                    crate::i18n::pick("Подтвердить удаление", "Confirm delete")
                } else {
                    crate::i18n::pick("Удалить", "Delete")
                };
                if ui.icon_button(cv, id(SETTINGS, N_DEL + tab as u32), bin, if confirm { icon::CHECK } else { icon::DELETE }, confirm, del_tip) {
                    if confirm {
                        del = Some(k);
                    } else {
                        self.confirm_del = Some(k);
                    }
                }
            }
            let label_w = r.w - 72.0 - if custom.is_some() { 44.0 } else { 0.0 };
            cv.text(&self.cfg.tab_label(tab), Rect::new(r.x + 44.0, r.y, label_w, r.h), &f.body, if hidden { dim() } else { txt() });
            if order.len() > 1 {
                let gx = r.right() - 15.0;
                let gy = r.y + (r.h - 10.0) * 0.5;
                let grip_c = if is_dragged {
                    cv.accent
                } else {
                    D2D1_COLOR_F { a: 0.45 + 0.4 * hv, ..dim() }
                };
                for row in 0..3 {
                    for col in 0..2 {
                        cv.rr(Rect::new(gx + col as f32 * 4.0, gy + row as f32 * 4.0, 2.0, 2.0), 1.0, grip_c);
                    }
                }
            }
            ui.click_area(drag_id, r);
            if order.len() > 1 && self.tab_drag.is_none() && ui.is_dragging(drag_id) {
                self.tab_drag = Some(TabDrag {
                    tab,
                    press_pos: ui.pointer(),
                    grab_y: ui.pointer().1 - r.y,
                    live: false,
                    target: order.iter().position(|&t| t == tab).unwrap_or(0),
                });
            }
        }
        ui.scroll_end(cv, scroll_id);
        if let Some((from, to)) = dropped {
            if from != to {
                self.move_tab(from, to);
            }
        }
        if let Some(k) = edit {
            self.renaming = Some(k);
            self.confirm_del = None;
            if let Some(c) = self.cfg.custom.get(k) {
                let fid = id(SETTINGS, N_NAME);
                ui.set_field_text(fid, &c.name);
                ui.select_all(fid);
            }
        }
        if let Some(k) = del {
            self.delete_tab(k);
        }
    }

    /// Правая карточка раздела «Вкладки»: создать собственную вкладку или переименовать выбранную.
    unsafe fn tab_form(&mut self, ui: &mut Ui, cv: &Canvas, rc: Rect) {
        let f = &cv.g.fonts;
        let x = rc.x + 10.0;
        let iw = rc.w - 20.0;
        let mut y = rc.y + 9.0;
        let renaming = self.renaming.filter(|&k| k < self.cfg.custom.len());
        let title = if renaming.is_some() { "ПЕРЕИМЕНОВАТЬ ВКЛАДКУ" } else { "НОВАЯ ВКЛАДКА" };
        cv.text(title, Rect::new(x, y, iw, 11.0), &f.caps, dim());
        y += 18.0;
        let fid = id(SETTINGS, N_NAME);
        ui.text_field_ex(cv, fid, Rect::new(x, y, iw, 24.0), "Название", icon::EDIT, Submit::None);
        y += 32.0;
        let can = !crate::config::clean_tab_name(&ui.field_text(fid)).is_empty();
        let (bg, fg) = if can { (cv.accent, ink()) } else { (chip_bg(), dim()) };
        let label = if renaming.is_some() { "Сохранить" } else { "Создать" };
        let bw = if renaming.is_some() { (iw - 6.0) / 2.0 } else { iw };
        let mut text = ui.take_submitted(fid);
        if ui.solid_button(cv, id(SETTINGS, N_CREATE), Rect::new(x, y, bw, 22.0), label, bg, fg, 7.0) && can {
            text = Some(ui.field_text(fid));
        }
        if renaming.is_some() && ui.solid_button(cv, id(SETTINGS, N_CANCEL), Rect::new(x + bw + 6.0, y, bw, 22.0), "Отмена", chip_bg(), txt(), 7.0) {
            self.renaming = None;
            let _ = ui.submit_field(fid);
        }
        if let Some(t) = text {
            if !crate::config::clean_tab_name(&t).is_empty() {
                match renaming {
                    Some(k) => self.rename_tab(k, &t),
                    None => self.create_tab(&t),
                }
                self.renaming = None;
                let _ = ui.submit_field(fid);
            }
        }
        y += 34.0;
        let hint = "Включить можно не больше 8 вкладок. Виджеты добавляются в режиме правки: карандаш в верхнем углу острова.";
        cv.text(hint, Rect::new(x, y, iw, (rc.bottom() - y - 8.0).max(0.0)), &f.wrap_l, dim());
    }

    // ---------- «Система», левая карточка: поведение острова ----------

    unsafe fn behaviour(&mut self, ui: &mut Ui, cv: &Canvas, lc: Rect) {
        let f = &cv.g.fonts;
        let x = lc.x + 10.0;
        let iw = lc.w - 20.0;
        let mut y = lc.y + 9.0;
        cv.text("ПОВЕДЕНИЕ", Rect::new(x, y, iw, 11.0), &f.caps, dim());
        y += 17.0;

        cv.text("Автозапуск", Rect::new(x, y, iw - 40.0, 20.0), &f.body, txt());
        let mut auto = self.autostart;
        if ui.switch(cv, id(SETTINGS, N_AUTOSTART), Rect::new(lc.right() - 40.0, y + 2.0, 30.0, 16.0), &mut auto, true) {
            if !crate::sys::set_autostart(auto) {
                crate::log::error("не удалось изменить автозапуск");
            }
            self.autostart = crate::sys::autostart_enabled();
        }
        y += 20.0;
        param_divider(cv, x, iw, &mut y);

        let ctrl_w = 166.0;
        let ctrl_x = lc.right() - 10.0 - ctrl_w;
        cv.text("Сторона", Rect::new(x, y, ctrl_x - x - 6.0, 20.0), &f.body, txt());
        let mut right = self.face_side == FaceSide::Right;
        if ui.segmented(cv, id(SETTINGS, N_FACE_SIDE), Rect::new(ctrl_x, y, ctrl_w, 20.0), ["Слева", "Справа"], &mut right) {
            self.face_side = if right { FaceSide::Right } else { FaceSide::Left };
        }
        y += 26.0;
        cv.text("Значок", Rect::new(x, y, ctrl_x - x - 6.0, 22.0), &f.body, txt());
        let (current, other) = if right {
            (self.cfg.collapsed_right, self.cfg.collapsed_left)
        } else {
            (self.cfg.collapsed_left, self.cfg.collapsed_right)
        };
        let gap = 4.0;
        let bw = (ctrl_w - gap * (CollapsedIcon::ALL.len() - 1) as f32) / CollapsedIcon::ALL.len() as f32;
        for (k, &opt) in CollapsedIcon::ALL.iter().enumerate() {
            let r = Rect::new(ctrl_x + k as f32 * (bw + gap), y, bw, 22.0);
            let enabled = opt == CollapsedIcon::None || opt != other;
            let selected = current == opt;
            let tip = if enabled {
                crate::i18n::tr(opt.label()).to_string()
            } else {
                let busy = if right {
                    crate::i18n::pick("уже слева", "already on left")
                } else {
                    crate::i18n::pick("уже справа", "already on right")
                };
                format!("{} ({busy})", crate::i18n::tr(opt.label()))
            };
            if ui.icon_chip(cv, id(SETTINGS, N_FACE_ICON + k as u32), r, collapsed_icon_glyph(opt), selected, enabled, &tip) {
                if right {
                    self.cfg.collapsed_right = opt;
                } else {
                    self.cfg.collapsed_left = opt;
                }
                self.cfg.idle_face = true;
                self.changed = true;
            }
        }
        y += 22.0;
        param_divider(cv, x, iw, &mut y);

        cv.text("Время на свёрнутом острове", Rect::new(x, y, iw - 40.0, 20.0), &f.body, txt());
        let mut show_time = self.cfg.collapsed_time;
        if ui.switch(cv, id(SETTINGS, N_COLLAPSED_TIME), Rect::new(lc.right() - 40.0, y + 2.0, 30.0, 16.0), &mut show_time, true) {
            self.cfg.collapsed_time = show_time;
            self.changed = true;
        }
        y += 20.0;
        param_divider(cv, x, iw, &mut y);

        // Режим свёрнутого острова: «Авто» — чёлка (полоска только над окнами на весь экран), «Полоска» — всегда.
        cv.text("Свёрнутый остров", Rect::new(x, y, 130.0, 18.0), &f.body, txt());
        let modes = [("Авто", false), ("Всегда полоска", true)];
        let widths: Vec<f32> = modes.iter().map(|&(label, _)| cv.chip_w(label)).collect();
        let mut cx = lc.right() - 10.0 - crate::ui::chips_total_width(&widths, 4.0);
        for (k, &(label, strip)) in modes.iter().enumerate() {
            if ui.chip(cv, id(SETTINGS, N_COLLAPSED + k as u32), Rect::new(cx, y, widths[k], 18.0), label, self.cfg.always_strip == strip) {
                self.cfg.always_strip = strip;
                self.changed = true;
            }
            cx += widths[k] + 4.0;
        }
        y += 18.0;
        cv.text("Авто: чёлка с плеером и временем, полоска — над окнами на весь экран", Rect::new(x, y, iw, 13.0), &f.small, dim());
        y += 13.0;
        param_divider(cv, x, iw, &mut y);

        cv.text("Мини-плеер на свёрнутом острове", Rect::new(x, y, iw - 40.0, 20.0), &f.body, txt());
        let mut mini = self.cfg.collapsed_player;
        if ui.switch(cv, id(SETTINGS, N_COLLAPSED_PLAYER), Rect::new(lc.right() - 40.0, y + 2.0, 30.0, 16.0), &mut mini, true) {
            self.cfg.collapsed_player = mini;
            self.changed = true;
        }
        y += 18.0;
        cv.text("Выкл.: остаются только боковые волны", Rect::new(x, y, iw, 13.0), &f.small, dim());
        y += 13.0;
        param_divider(cv, x, iw, &mut y);

        cv.text("Над окнами на весь экран — полоска", Rect::new(x, y, iw - 40.0, 20.0), &f.body, txt());
        let mut strip = self.cfg.strip_over_maximized;
        if ui.switch(cv, id(SETTINGS, N_STRIP), Rect::new(lc.right() - 40.0, y + 2.0, 30.0, 16.0), &mut strip, true) {
            self.cfg.strip_over_maximized = strip;
            self.changed = true;
        }
        y += 18.0;
        cv.text("Наведите на верхний край, чтобы раскрыть", Rect::new(x, y, iw, 13.0), &f.small, dim());
        y += 13.0;
        param_divider(cv, x, iw, &mut y);

        cv.text("Убирать выполненные задачи в новый день", Rect::new(x, y, iw - 40.0, 20.0), &f.body, txt());
        let mut clean = self.cfg.todo_clean_done;
        if ui.switch(cv, id(SETTINGS, N_TODO_CLEAN), Rect::new(lc.right() - 40.0, y + 2.0, 30.0, 16.0), &mut clean, true) {
            self.cfg.todo_clean_done = clean;
            self.changed = true;
        }
        y += 20.0;
        param_divider(cv, x, iw, &mut y);

        // Свободная раскладка: по умолчанию виджеты сами уплотняются, как в Пункте управления iOS.
        cv.text("Свободная раскладка виджетов", Rect::new(x, y, iw - 40.0, 20.0), &f.body, txt());
        let mut free = self.cfg.free_layout;
        if ui.switch(cv, id(SETTINGS, N_FREE_LAYOUT), Rect::new(lc.right() - 40.0, y + 2.0, 30.0, 16.0), &mut free, true) {
            self.cfg.free_layout = free;
            self.changed = true;
        }
        y += 18.0;
        cv.text("Выкл.: виджеты сами заполняют пустоты", Rect::new(x, y, iw, 13.0), &f.small, dim());
        y += 13.0;
        param_divider(cv, x, iw, &mut y);

        // По PrtSc и Win+Shift+S свёрнутый остров прячется, чтобы не попасть в кадр; раскрытый виден всегда.
        cv.text("Прятать свёрнутый остров при скриншоте", Rect::new(x, y, iw - 40.0, 20.0), &f.body, txt());
        let mut hide = self.cfg.hide_on_screenshot;
        if ui.switch(cv, id(SETTINGS, N_HIDE_SHOT), Rect::new(lc.right() - 40.0, y + 2.0, 30.0, 16.0), &mut hide, true) {
            self.cfg.hide_on_screenshot = hide;
            self.changed = true;
        }
        y += 20.0;
        param_divider(cv, x, iw, &mut y);

        // Язык интерфейса: применяется сразу.
        cv.text("Язык", Rect::new(x, y, 80.0, 18.0), &f.body, txt());
        let langs = [("auto", "Авто"), ("ru", "RU"), ("en", "EN")];
        let widths: Vec<f32> = langs.iter().map(|&(_, label)| cv.chip_w(label)).collect();
        let total_w = crate::ui::chips_total_width(&widths, 4.0);
        let mut cx = if x + 80.0 + total_w <= lc.right() - 10.0 {
            lc.right() - 10.0 - total_w
        } else {
            y += 22.0;
            x
        };
        for (k, (code, label)) in langs.iter().enumerate() {
            let w = widths[k];
            if ui.chip(cv, id(SETTINGS, N_LANG + k as u32), Rect::new(cx, y, w, 18.0), label, self.cfg.language == *code) {
                self.cfg.language = code.to_string();
                self.changed = true;
            }
            cx += w + 4.0;
        }
    }

    // ---------- «Система», правая карточка: уведомления и обновления ----------

    unsafe fn updates(&mut self, ui: &mut Ui, cv: &Canvas, rc: Rect) {
        let f = &cv.g.fonts;
        let x = rc.x + 10.0;
        let iw = rc.w - 20.0;
        let mut y = rc.y + 9.0;

        cv.text("УВЕДОМЛЕНИЯ", Rect::new(x, y, iw, 11.0), &f.caps, dim());
        y += 17.0;
        cv.text("Всплывающие уведомления", Rect::new(x, y, iw - 40.0, 20.0), &f.body, txt());
        let mut popups = self.cfg.popup_notifications;
        if ui.switch(cv, id(SETTINGS, N_POPUP_NOTIFS), Rect::new(rc.right() - 40.0, y + 2.0, 30.0, 16.0), &mut popups, true) {
            self.cfg.popup_notifications = popups;
            // Ручное переключение сбрасывает отложенный возврат после «Не беспокоить».
            crate::state::set_dnd_restore_popups(false);
            self.changed = true;
        }
        let show_reboot = crate::sys::notif_banners_need_reboot();
        let show_dnd = crate::bg::snapshot().dnd_active;
        if show_reboot || show_dnd {
            y += 18.0;
            if show_reboot {
                let warn = crate::ui::readable(crate::ui::status_yellow(), 45.0);
                cv.text("Требуется перезагрузка", Rect::new(x, y, iw, 13.0), &f.small, warn);
                y += 15.0;
            }
            if show_dnd {
                cv.text("В Windows включён режим «Не беспокоить»", Rect::new(x, y, iw, 13.0), &f.small, dim());
                y += 15.0;
            }
        } else {
            y += 20.0;
        }
        param_divider(cv, x, iw, &mut y);

        // Капсула со снимком после PrtSc / Win+Shift+S: сохранить, закрепить, перетащить.
        cv.text("Превью скриншота", Rect::new(x, y, iw - 40.0, 20.0), &f.body, txt());
        let mut shot = self.cfg.screenshot_preview;
        if ui.switch(cv, id(SETTINGS, N_SHOT_PREVIEW), Rect::new(rc.right() - 40.0, y + 2.0, 30.0, 16.0), &mut shot, true) {
            self.cfg.screenshot_preview = shot;
            self.changed = true;
        }
        y += 20.0;
        param_divider(cv, x, iw, &mut y);

        cv.text("Заряд наушников при подключении", Rect::new(x, y, iw - 40.0, 20.0), &f.body, txt());
        let mut headset = self.cfg.headset_battery;
        if ui.switch(cv, id(SETTINGS, N_HEADSET), Rect::new(rc.right() - 40.0, y + 2.0, 30.0, 16.0), &mut headset, true) {
            self.cfg.headset_battery = headset;
            self.changed = true;
        }
        y += 20.0;
        param_divider(cv, x, iw, &mut y);
        y += 2.0;

        cv.text("ОБНОВЛЕНИЯ", Rect::new(x, y, iw, 11.0), &f.caps, dim());
        y += 17.0;

        // Автообновление: раз в сутки остров проверяет сам и ставит найденное без вопросов.
        cv.text("Автообновление", Rect::new(x, y, iw - 40.0, 20.0), &f.body, txt());
        let mut au = self.cfg.auto_update;
        if ui.switch(cv, id(SETTINGS, N_AUTOUPDATE), Rect::new(rc.right() - 40.0, y + 2.0, 30.0, 16.0), &mut au, true) {
            self.cfg.auto_update = au;
            self.changed = true;
        }
        y += 20.0;
        param_divider(cv, x, iw, &mut y);
        self.update_row(ui, cv, x, y, iw);
        y += 30.0;

        if let Some((ver, notes)) = crate::update::notes_to_show() {
            let box_h = (rc.bottom() - y - 10.0).max(0.0);
            if box_h >= 40.0 {
                let box_r = Rect::new(x, y, iw, box_h);
                cv.rr(box_r, 7.0, inset());
                let title = format!("{} {ver}", crate::i18n::pick("Что нового в версии", "What's new in version"));
                cv.text(&title, Rect::new(x + 8.0, y + 6.0, iw - 16.0, 14.0), &f.small, txt());
                let view = Rect::new(x + 4.0, y + 23.0, iw - 8.0, (box_h - 27.0).max(0.0));
                let text_w = (view.w - 14.0).max(40.0);
                let mut total_h = 0.0f32;
                let mut heights: Vec<(String, f32)> = Vec::with_capacity(notes.len());
                for item in &notes {
                    let line = format!("• {item}");
                    let rows = ((cv.text_w(&line, &f.small) / text_w).ceil() as usize).max(1);
                    let h = rows as f32 * 14.0;
                    heights.push((line, h));
                    total_h += h + 4.0;
                }
                let sid = id(SETTINGS, N_NOTES_SCROLL);
                let off = ui.scroll_begin(cv, sid, view, total_h);
                let mut iy = view.y - off;
                for (line, h) in heights {
                    cv.text(&line, Rect::new(x + 8.0, iy, text_w, h + 2.0), &f.wrap_l, dim());
                    iy += h + 4.0;
                }
                ui.scroll_end(cv, sid);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn settings() -> Settings {
        let mut s = Settings::default();
        s.cfg = crate::config::parse(crate::config::DEFAULT_TEMPLATE);
        s
    }

    #[test]
    fn moving_a_tab_rewrites_the_full_order() {
        let mut s = settings();
        s.move_tab(0, 1);
        assert_eq!(s.cfg.tabs[0], "Today");
        assert_eq!(s.cfg.tabs[1], "Controls");
        assert_eq!(s.cfg.tabs.len(), 7);
        assert!(s.changed);
        let mut c = s.take_change().unwrap();
        assert!(s.take_change().is_none(), "изменение отдаётся один раз");
        c.hidden_tabs.clear();
        assert_eq!(c.ordered_tabs()[0], crate::tabs::TODAY);

        s.move_tab(0, 3);
        assert_eq!(&s.cfg.tabs[..4], &["Controls", "Stats", "Clipboard", "Today"]);
        s.move_tab(3, 1);
        assert_eq!(&s.cfg.tabs[..4], &["Controls", "Today", "Stats", "Clipboard"]);
    }

    #[test]
    fn hiding_is_case_insensitive_and_reversible() {
        let mut s = settings();
        s.cfg.hidden_tabs = vec!["power".into()];
        assert!(s.hidden(crate::tabs::POWER));
        s.set_hidden(crate::tabs::POWER, false);
        assert!(!s.hidden(crate::tabs::POWER) && s.cfg.hidden_tabs.is_empty());
        s.set_hidden(crate::tabs::STATS, true);
        s.set_hidden(crate::tabs::STATS, true);
        assert_eq!(s.cfg.hidden_tabs, vec!["Stats".to_string()], "повторное скрытие не плодит записи");
    }

    #[test]
    fn picking_a_color_turns_system_colors_off() {
        let mut s = settings();
        s.cfg.system_colors = true;
        s.set_hsv([200.0, 0.5, 0.8]);
        assert!(!s.cfg.system_colors && s.changed);
        assert!(close(s.cfg.accent, theme::hsv_to_rgb([200.0, 0.5, 0.8])));
        s.target = Target::Bg;
        s.set_hsv([10.0, 0.2, 0.1]);
        assert!(close(s.cfg.bg, theme::hsv_to_rgb([10.0, 0.2, 0.1])));
    }

    #[test]
    fn scale_snaps_to_five_percent() {
        assert_eq!(snap_scale(0.0, 1.0), MIN_SCALE);
        assert_eq!(snap_scale(1.0, 1.0), MAX_SCALE);
        assert!((snap_scale(0.27, 1.0) - 1.2).abs() < 1e-4);
        assert!((snap_scale(0.5, 1.0) - 1.45).abs() < 1e-4);
        // При 125% суммарный масштаб кратен 5%: 1.2 × 125% = 150%.
        let total = snap_scale(0.27, 1.25) * 1.25 * 100.0;
        assert!((total / 5.0 - (total / 5.0).round()).abs() < 1e-2, "{total}");
    }

    #[test]
    fn reset_restores_defaults() {
        let mut s = settings();
        s.cfg.ui_scale = 1.8;
        s.cfg.corner_radius = 3.0;
        s.cfg.glass = false;
        s.cfg.glass_opacity = 20.0;
        s.cfg.material = Material::Chrome;
        s.cfg.palette_style = PaletteStyle::Ios;
        s.cfg.accent_pill = true;
        s.cfg.hidden_tabs = vec!["Apps".into()];
        s.cfg.idle_face = false;
        s.cfg.collapsed_time = false;
        s.reset();
        assert_eq!(s.cfg.corner_radius, DEFAULT_RADIUS);
        assert_eq!(s.cfg.ui_scale, DEFAULT_SCALE);
        assert_eq!(s.cfg.glass, Config::default().glass);
        assert_eq!(s.cfg.glass_opacity, Config::default().glass_opacity);
        assert_eq!(s.cfg.material, Config::default().material);
        assert_eq!(s.cfg.palette_style, Config::default().palette_style);
        assert_eq!(s.cfg.accent_pill, Config::default().accent_pill);
        assert!(s.cfg.hidden_tabs.is_empty() && s.cfg.idle_face && s.cfg.collapsed_time);
        assert_eq!(s.cfg.visible_tabs().len(), 7);
    }

    #[test]
    fn palette_style_index_helpers_roundtrip() {
        assert_eq!(PALETTE_STYLES.len(), 2);
        assert_eq!(PALETTE_STYLES[0], (PaletteStyle::Windows, "Windows"));
        assert_eq!(PALETTE_STYLES[1], (PaletteStyle::Ios, "macOS"));

        assert_eq!(palette_style_from_idx(0), PaletteStyle::Windows);
        assert_eq!(palette_style_from_idx(1), PaletteStyle::Ios);
        assert_eq!(palette_style_from_idx(99), PaletteStyle::Windows);

        assert_eq!(palette_style_idx(PaletteStyle::Windows), 0);
        assert_eq!(palette_style_idx(PaletteStyle::Ios), 1);
    }

    #[test]
    fn material_index_helpers_roundtrip() {
        assert_eq!(MATERIALS.len(), 5);
        let expected = [
            (Material::Ultrathin, "Ultrathin"),
            (Material::Thin, "Thin"),
            (Material::Regular, "Regular"),
            (Material::Thick, "Thick"),
            (Material::Chrome, "Chrome"),
        ];
        for (i, &(m, label)) in expected.iter().enumerate() {
            assert_eq!(MATERIALS[i], (m, label));
            assert_eq!(material_from_idx(i), m);
            assert_eq!(material_idx(m), i);
        }
        assert_eq!(material_from_idx(99), Material::Regular);
    }

    #[test]
    fn widget_ids_do_not_overlap() {
        let tabs = TAB_SLOTS;
        let groups = [
            (N_SYSTEM, 1),
            (N_CHIP_ACCENT, 1),
            (N_CHIP_BG, 1),
            (N_SV, 1),
            (N_HUE, 1),
            (N_HEX, 1),
            (N_RADIUS, 1),
            (N_AUTOSTART, 1),
            (N_RESET, 1),
            (N_SCALE, 1),
            (N_STRIP, 1),
            (N_LANG, 3),
            (N_AUTOUPDATE, 1),
            (N_UPDATE, 1),
            (N_GLASS, 1),
            (N_OPACITY, 1),
            (N_PRESET, PRESETS.len() as u32),
            (N_ACCENT_PILL, 1),
            (N_TODO_CLEAN, 1),
            (N_FREE_LAYOUT, 1),
            (N_HIDE_SHOT, 1),
            (N_POPUP_NOTIFS, 1),
            (N_COLLAPSED_PLAYER, 1),
            (N_COLLAPSED, 2),
            (N_COLLAPSED_TIME, 1),
            (N_SHOT_PREVIEW, 1),
            (N_HEADSET, 1),
            (N_PALETTE_STYLE, PALETTE_STYLES.len() as u32),
            (N_SECTION, SECTIONS.len() as u32),
            (N_MATERIAL, MATERIALS.len() as u32),
            (N_SWITCH, tabs),
            (N_DRAG, tabs),
            (N_EDIT, tabs),
            (N_DEL, tabs),
            (N_NAME, 1),
            (N_CREATE, 1),
            (N_CANCEL, 1),
            (N_SCROLL, 1),
            (N_NOTES_SCROLL, 1),
            (N_FACE_SIDE, 1),
            (N_FACE_ICON, CollapsedIcon::ALL.len() as u32),
        ];
        let mut seen = std::collections::HashSet::new();
        for (start, len) in groups {
            for n in start..start + len {
                assert!(seen.insert(n), "номер {n} занят дважды");
            }
        }
        // Старший бит номера занят у широких плиток (`id | 0x8000`), выше — номер вкладки.
        assert!(seen.iter().all(|&n| n < 0x8000));
    }

    #[test]
    fn cached_transparency_expires_after_ttl() {
        let now = Instant::now();
        let ttl = Duration::from_secs(1);

        // Пустой кэш возвращает None
        assert_eq!(cached_transparency(None, now, ttl), None);

        // Свежий кэш возвращает закэшированное значение
        let cache_true = Some((now, true));
        let cache_false = Some((now, false));
        assert_eq!(cached_transparency(cache_true, now + Duration::from_millis(500), ttl), Some(true));
        assert_eq!(cached_transparency(cache_false, now + Duration::from_millis(999), ttl), Some(false));

        // Ровно TTL или больше — кэш протух, возвращает None
        assert_eq!(cached_transparency(cache_true, now + Duration::from_millis(1000), ttl), None);
        assert_eq!(cached_transparency(cache_true, now + Duration::from_secs(5), ttl), None);
    }

    #[test]
    fn section_survives_reopening() {
        let mut s = settings();
        assert_eq!(s.section, Section::Look, "по умолчанию — «Внешний вид»");
        s.section = Section::System;
        s.load(&Config::default());
        assert_eq!(s.section, Section::System, "раздел помнится, пока программа работает");
    }
}
