//! Вкладка Today: часы, погода (Open-Meteo), неделя и ближайшее событие календаря (iCal),
//! таймер (часы/минуты, пресеты, кольцо, сигнал по окончании), список задач.
//! Раскладка снята с макета 1:1 (панель 550×275).

mod alarm;
mod calendar;
mod clock;
mod event_form;
mod events;
mod rates;
mod sun;
mod timer;
mod todo;
mod weather;

use std::time::{Duration, Instant};

use windows::Win32::Foundation::SYSTEMTIME;
use windows::Win32::Graphics::Direct2D::Common::D2D1_COLOR_F;
use windows::Win32::System::SystemInformation::GetLocalTime;

use crate::anim::Spring;
use crate::config::Config;
use crate::online::{self, days_from_civil, Event, Online};
use crate::ui::{dim, icon, Canvas, Rect, Ui};

use super::grid::{Grid, Item};
use super::layout::{sz, Size, Spec, TabSpec, HIDDEN};
use super::{id, TODAY};
use calendar::MonthCache;
pub use events::Notice;

/// Идентификатор поля ввода задач (черновик сохраняется при закрытии острова).
pub(crate) fn todo_field_id() -> u32 {
    id(TODAY, todo::ID_FIELD)
}
use todo::{RowAnim, TodoDrag};

// ID самой вкладки: карточка часов и стрелки смены циферблата.
const ID_CLOCK: u32 = 70;
const ID_FACE_PREV: u32 = 71;
const ID_FACE_NEXT: u32 = 72;

/// Занятые вкладкой ID для теста непересечения.
#[cfg(test)]
const ID_RANGES: &[(u32, u32)] = &[(ID_CLOCK, ID_FACE_NEXT + 1)];

/// Число циферблатов часов.
pub const CLOCK_STYLES: usize = 6;
/// Через сколько без действий выключается режим выбора циферблата.
const CLOCK_PICK_TIMEOUT: Duration = Duration::from_secs(5);

/// Цвет солнца на карточке погоды.
const SUN_COLOR: D2D1_COLOR_F = D2D1_COLOR_F { r: 0.96, g: 0.75, b: 0.19, a: 1.0 };

// Номера виджетов в `SPEC`.
const CLOCK: usize = 0;
const WEATHER: usize = 1;
const WEEK: usize = 2;
pub(in crate::tabs) const TIMER: usize = 3;
const TODO: usize = 4;
/// Курсы валют НБТ (в лотке скрытых виджетов, пока его не добавят на сетку).
const RATES: usize = 5;

/// Месячный календарь раскрывается поверх сетки: минимальная ширина и высота.
/// Размер сетки 4×4: 4 * CELL - GAP по ширине и по высоте.
const MONTH_W: f32 = 216.0;
const MONTH_H: f32 = 216.0;

/// Часы: карточка, высокая и широкая — у каждого циферблата своя композиция под каждый размер.
static CLOCK_SIZES: [Size; 3] = [sz(2, 2), sz(2, 4), sz(4, 2)];
static WEATHER_SIZES: [Size; 3] = [sz(2, 1), sz(2, 2), sz(4, 1)];
/// Неделя: с ближайшим событием, шире, и расширенная со списком событий на сегодня.
static WEEK_SIZES: [Size; 3] = [sz(4, 2), sz(6, 2), sz(4, 4)];
static TIMER_SIZES: [Size; 3] = [sz(4, 1), sz(4, 2), sz(6, 2)];
/// Задачи: два ряда, три ряда, четыре ряда (по умолчанию) и на всю ширину.
static TODO_SIZES: [Size; 4] = [sz(4, 2), sz(4, 3), sz(4, 4), sz(6, 4)];
/// Курсы: одна валюта, список из трёх и три в ряд.
static RATES_SIZES: [Size; 3] = [sz(2, 1), sz(2, 2), sz(4, 1)];

/// Сетка вкладки: 10 колонок и 4 ряда крупных ячеек (шаг CELL=56, зазор GAP=8; рядов до 5 — под месячный календарь). Часы и погода стоят
/// столбцом шириной 2 ячейки, неделя и таймер — 4×2 рядом, задачи — 4×4: исходные пропорции макета.
///
/// Статический `min_rows = 1` задаёт компактный размер при скрытых виджетах или пустой вкладке.
/// Месячный календарь (MONTH_H = 216 px) запрашивает место динамически через `overlay_rows`.
pub static SPEC: TabSpec = TabSpec {
    cols: 12,
    rows: 5,
    min_cols: 4,
    min_rows: 1,
    specs: &[
        Spec { key: "clock", title: "Часы", sizes: &CLOCK_SIZES, size: 0, col: 0, row: 0 },
        Spec { key: "weather", title: "Погода", sizes: &WEATHER_SIZES, size: 1, col: 0, row: 2 },
        Spec { key: "week", title: "Эта неделя", sizes: &WEEK_SIZES, size: 0, col: 2, row: 0 },
        Spec { key: "timer", title: "Таймер", sizes: &TIMER_SIZES, size: 1, col: 2, row: 2 },
        Spec { key: "todo", title: "Задачи", sizes: &TODO_SIZES, size: 2, col: 6, row: 0 },
        Spec { key: "rates", title: "Курсы валют", sizes: &RATES_SIZES, size: 1, col: 0, row: HIDDEN },
    ],
};

/// Вычисляет число рядов сетки, необходимое для раскрытого месячного календаря.
/// Динамический расчёт overlay_rows:
/// Месячный календарь (MONTH_H = 216 px, как карточка 4×4) раскрывается поверх сетки.
/// Число рядов под высоту MONTH_H: ceil(MONTH_H / CELL) = ceil(216 / 56) = 4 ряда.
#[inline]
pub fn today_overlay_rows(month_h: f32) -> u8 {
    (month_h / super::layout::CELL).ceil().max(0.0) as u8
}

/// Объединённые события и версии источников, из которых они собраны.
type MergedEvents = ((u64, u64), std::sync::Arc<Vec<online::RawEvent>>);

pub struct Today {
    /// Выбранный пресет (индекс в `PRESETS`); `None` — время задано вручную.
    preset: Option<usize>,
    hours: u32,
    minutes: u32,
    total: Duration,
    /// Остаток на паузе или до старта.
    left: Duration,
    deadline: Option<Instant>,
    /// Таймер дошёл до нуля; забирается через `take_fired` (индикатор в свёрнутой форме).
    fired: bool,
    sound: bool,
    ring: Spring,
    pomodoro: bool,
    pomo_work: u32,
    pomo_break: u32,
    pomo_cycles: u32,
    pomo_cycle: u32,
    pomo_is_break: bool,
    todo: Vec<(bool, String)>,
    /// Время создания каждой задачи, секунды с 1970 (та же длина, что у `todo`); 0 — даты нет.
    todo_ts: Vec<u64>,
    /// Важность каждой задачи (та же длина, что у `todo`).
    todo_prio: Vec<todo::Priority>,
    /// Сортировка списка задач (сохраняется в `todo.txt`).
    todo_sort: todo::Sort,
    /// Убирать выполненные задачи при смене дня (настройка `todo_clean_done`).
    clean_done: bool,
    /// День (от 1970-01-01), в который список проверялся в последний раз; 0 — ещё не записан.
    todo_day: i64,
    /// Открыто ли поле добавления новой задачи (скрыто по умолчанию).
    todo_adding: bool,
    /// Выбранная важность в открытом поле добавления/редактирования.
    todo_draft_prio: todo::Priority,
    /// Состояние анимации каждой задачи (та же длина, что у `todo`).
    anim: Vec<RowAnim>,
    /// Перетаскивание задачи мышью для ручной перестановки.
    todo_drag: Option<TodoDrag>,
    /// 0 — неделя и таймер, 1 — месячный календарь (плавная смена).
    month_t: Spring,
    city: String,
    /// Коды валют для карточки курсов (`rates` в config.toml).
    rates: Vec<String>,
    /// Карточка погоды в режиме ввода города.
    editing: bool,
    ics: Vec<String>,
    /// Карточка недели в режиме ввода ссылки на календарь; `cal_bad` — введён не адрес.
    cal_editing: bool,
    cal_bad: bool,
    /// В форме календарей раскрыты поля Apple ID и пароля приложения.
    apple_form_open: bool,
    /// Последний открытый оверлей был формой подключений (чтобы не мигать месяцем при закрытии).
    cal_last_overlay: bool,
    online: Online,
    /// События, созданные в острове (`events.txt`); `local_ver` растёт при каждом изменении.
    local: Vec<crate::online::LocalEvent>,
    local_ver: u64,
    /// Календарь по ссылкам вместе со своими событиями: (версии источников, список).
    merged: Option<MergedEvents>,
    /// Открытая форма события острова (поверх месячного календаря).
    ev_form: Option<event_form::EventForm>,
    /// Минута, до которой напоминания о событиях уже проверены.
    seen_min: i64,
    /// Ближайшее событие календаря (пересчитывается раз в минуту).
    next: Option<Event>,
    next_min: i64,
    /// Раскрыт месячный календарь вместо недели и таймера.
    month_open: bool,
    /// Показанный месяц (год, месяц) и выбранный день (дни от 1970-01-01).
    view: (i32, u32),
    sel: i64,
    /// События месяца: (месяц, версия календаря, 42 дня сетки).
    cache: Option<MonthCache>,
    /// Индекс редактируемой задачи: её текст лежит в поле внизу списка.
    edit: Option<usize>,
    /// Циферблат часов (0..`CLOCK_STYLES`), хранится в конфиге.
    clock_style: usize,
    /// Режим выбора циферблата включён (время последнего действия) и время последнего клика по часам.
    clock_pick: Option<Instant>,
    clock_click: Option<Instant>,
    /// Какое поле времени (0 — часы, 1 — минуты, 2 — секунды) было в фокусе в прошлом кадре.
    time_focus: Option<usize>,
    seconds: u32,
    /// Где в прошлом кадре лежала карточка недели: месячный календарь раскрывается на её месте.
    week_rect: Rect,
}

impl Default for Today {
    fn default() -> Self {
        let mut t = Today {
            preset: None,
            hours: 0,
            minutes: 0,
            total: Duration::ZERO,
            left: Duration::ZERO,
            deadline: None,
            fired: false,
            sound: true,
            ring: Spring::unit(1.0, 160.0, 22.0),
            pomodoro: false,
            pomo_work: 25,
            pomo_break: 5,
            pomo_cycles: 4,
            pomo_cycle: 1,
            pomo_is_break: false,
            todo: Vec::new(),
            todo_ts: Vec::new(),
            todo_prio: Vec::new(),
            todo_sort: todo::Sort::default(),
            clean_done: false,
            todo_day: 0,
            todo_adding: false,
            todo_draft_prio: todo::Priority::None,
            anim: Vec::new(),
            todo_drag: None,
            month_t: Spring::unit(0.0, 240.0, 26.0),
            city: String::new(),
            rates: crate::config::default_rates(),
            editing: false,
            ics: Vec::new(),
            cal_editing: false,
            cal_bad: false,
            apple_form_open: false,
            cal_last_overlay: false,
            online: Online::default(),
            local: Vec::new(),
            local_ver: 0,
            merged: None,
            ev_form: None,
            seen_min: 0,
            next: None,
            next_min: i64::MIN,
            month_open: false,
            view: (1970, 1),
            sel: 0,
            cache: None,
            edit: None,
            clock_style: 0,
            clock_pick: None,
            clock_click: None,
            time_focus: None,
            seconds: 0,
            week_rect: Rect::new(0.0, 0.0, 0.0, 0.0),
        };
        t.set_preset(1);
        t
    }
}

impl Today {
    pub fn configure(&mut self, cfg: &Config) {
        self.city = cfg.weather_city.clone();
        self.ics = cfg.calendar_ics.clone();
        self.clock_style = cfg.clock_style.min(CLOCK_STYLES - 1);
        self.clean_done = cfg.todo_clean_done;
        self.rates = cfg.rates.clone();
    }

    /// Вкладка открылась: обновить погоду и календарь, если устарели.
    pub fn show(&mut self) -> bool {
        online::refresh_weather(&self.city);
        online::refresh_calendar_age(&self.ics, Duration::from_secs(60));
        self.month_open = false;
        self.month_t.value = 0.0;
        self.month_t.target = 0.0;
        self.cal_editing = false;
        self.apple_form_open = false;
        self.cal_last_overlay = false;
        self.edit = None;
        self.sync()
    }

    /// Вкладку начали править: месячный календарь и поля ввода закрываются.
    pub fn hide_overlays(&mut self) {
        self.month_open = false;
        self.month_t.target = 0.0;
        self.month_t.snap();
        self.editing = false;
        self.cal_editing = false;
        self.apple_form_open = false;
        self.cal_last_overlay = false;
        self.ev_form = None;
        self.edit = None;
        self.clock_pick = None;
    }

    pub fn sync(&mut self) -> bool {
        self.online = online::snapshot();
        self.merge_events();
        self.next_min = online::now_local_minutes();
        self.next = online::next_of(&self.online.cal, self.next_min, online::utc_offset_minutes());
        true
    }

    pub fn step(&mut self, dt: f32) {
        self.ring.step(dt);
        self.month_t.step(dt);
        for a in &mut self.anim {
            a.step(dt);
        }
    }

    pub fn animating(&self) -> bool {
        !self.ring.settled() || !self.month_t.settled() || self.anim.iter().any(|a| !a.settled())
    }

    /// Сработал ли таймер с прошлого вызова.
    pub fn take_fired(&mut self) -> bool {
        std::mem::take(&mut self.fired)
    }

    /// Обрывает сигнал окончания таймера.
    pub fn stop_alarm() {
        alarm::stop_alarm();
    }

    /// Звучит ли сейчас сигнал окончания таймера.
    pub fn alarm_playing() -> bool {
        alarm::is_playing()
    }

    pub fn deadline(&self) -> Option<Instant> {
        self.deadline
    }

    /// Тик: вышло время таймера — сигнал и сброс (или переход к следующей фазе Pomodoro). Всегда просит кадр (часы).
    pub fn poll(&mut self) -> bool {
        if self.deadline.is_some_and(|d| Instant::now() >= d) {
            self.on_timer_expired();
        }
        // Проверки «устарело ли» дешёвые: сеть дёргается раз в 15–20 минут.
        online::refresh_weather(&self.city);
        online::refresh_calendar(&self.ics);
        // «Ближайшее событие» уходит в прошлое вместе со временем.
        if online::now_local_minutes() != self.next_min {
            self.sync();
        }
        true
    }


    /// Рисует вкладку по сетке; месячный календарь раскрывается поверх неё. `h` — высота панели
    /// (с полосой правки).
    pub unsafe fn draw(&mut self, ui: &mut Ui, cv: &Canvas, grid: &mut Grid, w: f32, h: f32) {
        grid.set_overlay_rows(self.prepare());
        let area = grid.area(w, h);
        let t = GetLocalTime();
        let dow = (t.wDayOfWeek as usize + 6) % 7;
        let today = days_from_civil(t.wYear as i32, t.wMonth as u32, t.wDay as u32);
        // Виджеты под календарём гаснут и не принимают нажатий (иначе они перехватят их у дней месяца).
        let cover = self.cover(area);
        grid.draw(ui, cv, area, 0, |ui, cv, it| self.widget(ui, cv, it, cover, &t, today, dow));
        self.finish(ui, cv, area, w, h);
    }

    /// Состояние месячного календаря на кадр: сколько рядов сетки он требует. Нужно и вкладке «Сегодня»,
    /// и собственным вкладкам, на которых лежат её виджеты.
    pub fn prepare(&mut self) -> u8 {
        let overlay_open = self.month_open || self.cal_editing;
        self.month_t.target = if overlay_open { 1.0 } else { 0.0 };
        if self.cal_editing {
            self.cal_last_overlay = true;
        } else if self.month_open {
            self.cal_last_overlay = false;
        }
        let month_active = overlay_open || self.month_t.value > 0.0;
        if month_active { today_overlay_rows(MONTH_H) } else { 0 }
    }

    /// Область, которую закрывает месячный календарь; `None`, пока он не открыт.
    pub fn cover(&self, area: Rect) -> Option<Rect> {
        (self.month_t.value > 0.004).then(|| self.month_rect(area))
    }

    /// Насколько проявлено то, что под календарём (1 — календарь закрыт).
    pub fn cover_visible(&self) -> f32 {
        1.0 - self.month_t.value.clamp(0.0, 1.0)
    }

    /// Рисует виджет `it.idx` (номер в `SPEC` этой вкладки) на чужой сетке.
    pub unsafe fn paint_hosted(&mut self, ui: &mut Ui, cv: &Canvas, it: &Item, cover: Option<Rect>) {
        let t = GetLocalTime();
        let dow = (t.wDayOfWeek as usize + 6) % 7;
        let today = days_from_civil(t.wYear as i32, t.wMonth as u32, t.wDay as u32);
        self.widget(ui, cv, it, cover, &t, today, dow);
    }

    /// Рисует поверх сетки месячный календарь и подсказки.
    pub unsafe fn finish(&mut self, ui: &mut Ui, cv: &Canvas, area: Rect, w: f32, h: f32) {
        let t = GetLocalTime();
        let today = days_from_civil(t.wYear as i32, t.wMonth as u32, t.wDay as u32);
        let mt = self.month_t.value.clamp(0.0, 1.0);
        if mt > 0.01 {
            let mut r = self.month_rect(area);
            r.y += (1.0 - mt) * 6.0;
            let mcv = Canvas { g: cv.g, alpha: cv.alpha * mt, accent: cv.accent };
            let overlay_open = self.month_open || self.cal_editing;
            // Закрывающийся оверлей уже не принимает нажатий.
            let prev = if overlay_open { None } else { Some(ui.mute()) };
            if self.cal_editing || (!self.month_open && self.cal_last_overlay) {
                self.calendar_form(ui, &mcv, r);
            } else {
                self.month_card(ui, &mcv, r, today);
            }
            if let Some(p) = prev {
                ui.unmute(p);
            }
        }
        ui.paint_tip(cv, Rect::new(0.0, 0.0, w, h));
    }

    /// Где раскрывается месячный календарь: с левого края карточки недели, размером ровно 4×4 ячейки,
    /// но не выходя за область вкладки.
    fn month_rect(&self, area: Rect) -> Rect {
        let wk = self.week_rect;
        let w = MONTH_W.min(area.w);
        let h = MONTH_H.min(area.h);
        Rect::new(wk.x.min(area.right() - w).max(area.x), wk.y.min(area.bottom() - h).max(area.y), w, h)
    }

    /// Один виджет сетки; если его закрывает месячный календарь, он гаснет и становится немым.
    #[allow(clippy::too_many_arguments)]
    unsafe fn widget(&mut self, ui: &mut Ui, cv: &Canvas, it: &Item, cover: Option<Rect>, t: &SYSTEMTIME, today: i64, dow: usize) {
        if it.idx == WEEK {
            self.week_rect = it.rect;
        }
        let covered = cover.is_some_and(|c| c.intersects(&it.rect));
        let k = if covered { 1.0 - self.month_t.value.clamp(0.0, 1.0) } else { 1.0 };
        if k < 0.004 {
            return;
        }
        let sub = Canvas { g: cv.g, alpha: cv.alpha * k, accent: cv.accent };
        let prev = if covered { Some(ui.mute()) } else { None };
        let r = it.rect;
        match it.idx {
            CLOCK => self.clock_card(ui, &sub, r, it.size, t, dow),
            WEATHER => self.weather_card(ui, &sub, r, it.size),
            WEEK => self.week_card(ui, &sub, r, it.size, today, dow),
            TIMER => self.timer_card(ui, &sub, r, it.size),
            TODO => self.todo_card(ui, &sub, r),
            RATES => self.rates_card(ui, &sub, r, it.size),
            _ => {}
        }
        if let Some(p) = prev {
            ui.unmute(p);
        }
    }

    /// Часы: 6 циферблатов. Двойной клик включает режим выбора (подсветка и стрелки по бокам),
    /// стрелки и колесо мыши листают по кругу; клик мимо или бездействие выключают режим.
    /// `size` — индекс в `CLOCK_SIZES`: у каждого циферблата своя композиция под каждый размер.
    unsafe fn clock_card(&mut self, ui: &mut Ui, cv: &Canvas, c: Rect, size: usize, t: &SYSTEMTIME, dow: usize) {
        cv.card(c);
        if self.clock_pick.is_some_and(|at| at.elapsed() >= CLOCK_PICK_TIMEOUT) || (ui.pressed && !ui.hovering(c)) {
            self.clock_pick = None;
        }
        let picking = self.clock_pick.is_some();
        let mut step = 0i32;
        let wheel = ui.wheel_in(c);
        if wheel != 0.0 {
            step = if wheel > 0.0 { -1 } else { 1 };
        }
        if picking {
            cv.rr(c, crate::ui::card_radius(), D2D1_COLOR_F { a: 0.05, ..cv.accent });
            cv.rr_line(c, crate::ui::card_radius(), cv.accent, 1.5);
            let ay = c.cy() - 10.0;
            if ui.icon_button(cv, id(TODAY, ID_FACE_PREV), Rect::new(c.x + 3.0, ay, 20.0, 20.0), icon::LEFT, false, crate::i18n::pick("Предыдущий циферблат", "Previous clock face")) {
                step = -1;
            }
            if ui.icon_button(cv, id(TODAY, ID_FACE_NEXT), Rect::new(c.right() - 23.0, ay, 20.0, 20.0), icon::RIGHT, false, crate::i18n::pick("Следующий циферблат", "Next clock face")) {
                step = 1;
            }
        }
        // Карточка опрашивается после стрелок: нажатие на стрелку не достаётся ей.
        if ui.click_area(id(TODAY, ID_CLOCK), c).1 {
            let double = self.clock_click.is_some_and(|at| at.elapsed() < Duration::from_millis(400));
            self.clock_click = if double { None } else { Some(Instant::now()) };
            if double {
                self.clock_pick = if picking { None } else { Some(Instant::now()) };
            }
        }
        if step != 0 {
            self.clock_style = (self.clock_style as i32 + step).rem_euclid(CLOCK_STYLES as i32) as usize;
            crate::config::save_num("clock_style", self.clock_style);
            if picking {
                self.clock_pick = Some(Instant::now());
            }
        }
        self.clock_face(cv, c, t, size, dow);
        if picking {
            // Какой циферблат из скольких: точки на капсуле у нижнего края.
            let (n, pitch) = (CLOCK_STYLES as f32, 7.0);
            let pill = Rect::new(c.cx() - n * pitch / 2.0 - 4.0, c.bottom() - 11.0, n * pitch + 8.0, 9.0);
            cv.rr(pill, pill.h / 2.0, crate::ui::chip_bg());
            for k in 0..CLOCK_STYLES {
                let x = pill.x + 4.0 + pitch * (k as f32 + 0.5);
                let col = if k == self.clock_style { cv.accent } else { D2D1_COLOR_F { a: 0.35, ..dim() } };
                cv.circle(x, pill.cy(), 2.0, col);
            }
        }
    }
}

#[cfg(feature = "gallery")]
impl Today {
    /// Демо-данные галереи: погода, календарь на сегодня, идущий таймер, задачи.
    pub fn demo(&mut self, today: i64) {
        use std::sync::Arc;
        let at = |h: i64, m: i64| today * 1440 + h * 60 + m;
        let ev = |h: i64, m: i64, mins: i64, title: &str| online::RawEvent {
            start: at(h, m),
            end: at(h, m) + mins,
            all_day: false,
            title: title.into(),
            rrule: None,
            exdates: Vec::new(),
            uid: title.into(),
        };
        self.online.weather = Some(online::Weather { temp: 18.4, code: 1, city: "Душанбе".into(), coords: Some((38.56, 68.79)) });
        self.online.calendar_set = true;
        self.online.cal = Arc::new(vec![
            ev(9, 30, 30, "Планёрка команды"),
            ev(12, 0, 60, "Обед с Алексеем"),
            ev(15, 0, 45, "Созвон с дизайнерами"),
            ev(18, 30, 90, "Тренировка"),
        ]);
        self.next = Some(online::Event { start: at(15, 0), end: at(15, 45), all_day: false, title: "Созвон с дизайнерами".into(), local_id: None });
        self.next_min = at(10, 9);
        self.total = Duration::from_secs(5 * 60);
        self.left = Duration::from_secs(3 * 60 + 25);
        self.deadline = Some(Instant::now() + self.left);
        self.preset = Some(1);
        self.todo = vec![
            (false, "Купить продукты на неделю".into()),
            (true, "Отправить отчёт".into()),
            (false, "Позвонить в банк насчёт новой карты и уточнить лимиты".into()),
            (false, "Забрать посылку".into()),
            (true, "Записаться к стоматологу".into()),
        ];
        self.todo_ts = vec![0; self.todo.len()];
        self.todo_prio = vec![
            todo::Priority::High,
            todo::Priority::None,
            todo::Priority::Medium,
            todo::Priority::Low,
            todo::Priority::None,
        ];
        self.todo_adding = false;
        self.anim = self.todo.iter().map(|(d, _)| RowAnim::new(*d, false)).collect();
        self.todo_drag = None;
    }

    pub fn set_clock_style(&mut self, s: usize) {
        self.clock_style = s % CLOCK_STYLES;
    }

    /// Один виджет вне сетки: номер в `SPEC`, индекс размера и прямоугольник.
    pub unsafe fn gallery(&mut self, ui: &mut Ui, cv: &Canvas, idx: usize, size: usize, rect: Rect, t: &SYSTEMTIME) {
        let dow = (t.wDayOfWeek as usize + 6) % 7;
        let today = days_from_civil(t.wYear as i32, t.wMonth as u32, t.wDay as u32);
        if idx == TODO {
            // Галерея рисует все размеры на одном списке: строки встают на место заново, без пружин.
            self.unplace_rows();
        }
        self.widget(ui, cv, &Item { idx, size, rect }, None, t, today, dow);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_today_overlay_rows() {
        // Высота месячного календаря MONTH_H = 216 px (4×4) -> 216 / 56 = 3.86 -> ceil = 4 ряда
        assert_eq!(today_overlay_rows(MONTH_H), 4);
        assert_eq!(today_overlay_rows(252.0), 5);
        assert_eq!(today_overlay_rows(SPEC.rows as f32 * crate::tabs::layout::CELL), SPEC.rows);

        // Меньшие высоты
        assert_eq!(today_overlay_rows(56.0), 1);
        assert_eq!(today_overlay_rows(57.0), 2);
        assert_eq!(today_overlay_rows(0.0), 0);
    }

    /// Все карточки вкладки делят одно пространство ID: пересечение молча связывает чужие
    /// поля (так таймер писал минуты в поле Apple ID формы календарей).
    #[test]
    fn test_widget_id_ranges_disjoint() {
        let groups: [(&str, &[(u32, u32)]); 7] = [
            ("today", ID_RANGES),
            ("timer", timer::ID_RANGES),
            ("todo", todo::ID_RANGES),
            ("weather", weather::ID_RANGES),
            ("calendar", calendar::ID_RANGES),
            ("event_form", event_form::ID_RANGES),
            ("rates", rates::ID_RANGES),
        ];
        let mut all: Vec<(u32, u32, &str)> = Vec::new();
        for (name, ranges) in groups {
            for &(a, b) in ranges {
                assert!(a < b && b <= 1 << 16, "{name}: пустой или слишком широкий диапазон {a}..{b}");
                all.push((a, b, name));
            }
        }
        all.sort();
        for w in all.windows(2) {
            let ((a0, b0, n0), (a1, b1, n1)) = (w[0], w[1]);
            assert!(b0 <= a1, "{n0} {a0}..{b0} пересекается с {n1} {a1}..{b1}");
        }
    }
}
