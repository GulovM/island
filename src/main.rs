#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![cfg_attr(test, allow(clippy::field_reassign_with_default))]

mod anim;
mod backdrop;
mod bg;
mod bright;
mod config;
mod dnd;
mod dragdrop;
mod face;
mod gfx;
mod glass;
mod i18n;
mod ios;
mod log;
mod online;
mod peek;
mod perf;
mod sys;
mod theme;
mod tabs;
mod thumbs;
mod tools;
mod icons;
mod img;
mod live;
mod ui;
mod events;
mod input;
mod render;
mod window;
mod wnd;
mod we;
mod update;
mod state;
mod app;
#[cfg(feature = "gallery")]
mod gallery;

pub use app::{App, HotZone};

use std::cell::{Cell, RefCell};
use std::time::Instant;

use anim::Spring;
use config::Config;
use gfx::Gfx;
use wnd::*;
use ui::{Canvas, KeyEv, Ui};
use windows_numerics::Vector2;
use windows::core::{w, Interface, Result, BOOL, PCWSTR};
use windows::Win32::Foundation::{HINSTANCE, HWND, LPARAM, LRESULT, POINT, RECT, TRUE, WPARAM};
use windows::Win32::Graphics::Direct2D::Common::*;
use windows::Win32::Graphics::Direct2D::*;
use windows::Win32::Graphics::DirectWrite::*;
use windows::Win32::Graphics::Dwm::{DwmGetWindowAttribute, DWMWA_CLOAKED};
use windows::Win32::Graphics::Dxgi::*;
use windows::Win32::Graphics::Gdi::{
    CreateRectRgn, EnumDisplayMonitors, GetMonitorInfoW, MonitorFromPoint, MonitorFromWindow, SetWindowRgn,
    HDC, HMONITOR, MONITORINFO, MONITOR_DEFAULTTONEAREST, MONITOR_DEFAULTTOPRIMARY,
};
use windows::Win32::System::Com::{CoInitializeEx, COINIT_MULTITHREADED};
use windows::Win32::System::DataExchange::{AddClipboardFormatListener, RemoveClipboardFormatListener};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Power::{RegisterPowerSettingNotification, POWERBROADCAST_SETTING};
use windows::Win32::System::RemoteDesktop::WTSRegisterSessionNotification;
use windows::Win32::System::SystemServices::GUID_CONSOLE_DISPLAY_STATE;
use windows::Win32::UI::Accessibility::{SetWinEventHook, UnhookWinEvent, HWINEVENTHOOK};
use windows::Win32::UI::HiDpi::*;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::Shell::{SHQueryUserNotificationState, ShellExecuteW};
use windows::Win32::UI::WindowsAndMessaging::*;

// ---------- Раскладка (логические пиксели, умножаются на DPI-масштаб) ----------

pub(crate) const TABS: [&str; 7] = ["Controls", "Today", "Stats", "Clipboard", "Apps", "Wallpaper", "Power"];
/// Высота «тонкой полоски», в которую остров сворачивается поверх развёрнутого на весь экран окна.
pub(crate) const STRIP_H: f32 = 3.0;
pub(crate) const TAB_H: f32 = 17.0;
pub(crate) const TAB_GAP: f32 = 4.0;
pub(crate) const TAB_PAD: f32 = 8.0;
pub(crate) const TAB_TOP: f32 = 9.0;
/// Левый отступ ряда вкладок от края панели (карандаш перенесён направо, поэтому слева только отступ до края).
pub(crate) const TAB_SIDE_LEFT: f32 = 16.0;
/// Правый отступ ряда вкладок: под шестерёнку, колокольчик уведомлений и карандаш правки виджетов.
pub(crate) const TAB_SIDE_RIGHT: f32 = 80.0;
/// Размер окна: самая большая панель (700×476) + запас под мягкую тень стекла 40 px снизу и по бокам.
pub(crate) const WIN_LOGICAL: (f32, f32) = (800.0, 530.0);
/// Допуск вокруг раскрытой формы, где мышь ещё считается «на острове» (только слева/справа/снизу).
pub(crate) const HIT_SLOP: f32 = 4.0;
/// Сколько последних кадров анимации держит регион окна: картинка и подложка блюра отстают на 2–3 кадра.
pub(crate) const RGN_TRAIL_FRAMES: usize = 4;
/// Радиус шестерёнки настроек в ряду вкладок.
pub(crate) const GEAR_R: f32 = 9.0;
/// Радиус «ушек» — загнутых плавных переходов чёлки в верхний край экрана.
pub(crate) const EAR: f32 = 8.0;
/// Высота горячей зоны на верхнем краю других мониторов, физические пиксели.
pub(crate) const HOT_H: i32 = 2;
/// Через сколько мс пробовать пересоздать графику после потери устройства.
pub(crate) const RECOVER_MS: u32 = 500;

pub(crate) const WM_MOUSELEAVE: u32 = 0x02A3;
pub(crate) const WM_SYSCOLORCHANGE: u32 = 0x0015;
/// Цвет оформления окон (акцент) поменялся — его подстраивает, например, Wallpaper Engine под обои.
pub(crate) const WM_DWMCOLORIZATIONCOLORCHANGED: u32 = 0x0320;
pub(crate) const WM_THEMECHANGED: u32 = 0x031A;
pub(crate) const WM_WTSSESSION_CHANGE: u32 = 0x02B1;
pub(crate) const WTS_SESSION_LOCK: usize = 7;
pub(crate) const WTS_SESSION_UNLOCK: usize = 8;
/// Будит главный цикл из хука окон (колбэк хука сам сообщение не возвращает из `GetMessage`).
pub(crate) const WM_RECHECK: u32 = WM_APP + 1;
/// Нажата клавиша скриншота (из хука клавиатуры).
pub(crate) const WM_SHOT: u32 = WM_APP + 5;
/// Началось или завершилось системное перетаскивание (`wParam != 0` — активно).
pub(crate) const WM_EXT_DRAG: u32 = WM_APP + 6;
/// Сколько остров остаётся спрятанным после клавиши скриншота.
pub(crate) const SHOT_HIDE_MS: u64 = 1500;
/// Сообщение от значка в трее.
pub(crate) const WM_TRAY: u32 = WM_APP + 2;
pub(crate) const LEAVE_TIMER: usize = 1;
pub(crate) const ENV_TIMER: usize = 2;
pub(crate) const RECOVER_TIMER: usize = 3;
/// Мигание курсора в текстовом поле: работает только пока поле в фокусе.
pub(crate) const CARET_TIMER: usize = 4;
pub(crate) const CARET_MS: u32 = 530;
/// Секундный опрос видимой вкладки (Stats, Controls, Today).
pub(crate) const POLL_TIMER: usize = 5;
pub(crate) const POLL_MS: u32 = 1000;
/// Срабатывание таймера на вкладке Today, в том числе при свёрнутом острове.
pub(crate) const ALARM_TIMER: usize = 6;
/// Срок жизни уведомления в свёрнутой форме.
pub(crate) const TOAST_TIMER: usize = 8;
/// Идентификатор фокуса ввода, когда клавиатура у острова только ради уведомления о таймере (Esc его закрывает).
pub(crate) const NOTICE_FOCUS: u32 = 0xFFFF_FF00;
/// Кадры анимации аудиоволн (~30 fps) на обычной свёрнутой чёлке.
pub(crate) const LIVE_TIMER: usize = 9;
pub(crate) const WAVE_TICK_MS: u32 = 33;
/// Смена минуты для часов на свёрнутом острове: срабатывает раз в минуту и только пока они видны.
pub(crate) const FACE_TIMER: usize = 10;
/// Файл в `%APPDATA%\island` с выбором режима полоски: «1» — включён.
pub(crate) const STRIP_FILE: &str = "strip.txt";
/// Срабатывает в начале каждого часа (00:00, 01:00, …) — проверка обновлений.
pub(crate) const UPDATE_TIMER: usize = 11;
/// Долгое нажатие на пустом месте вкладки включает режим правки виджетов.
pub(crate) const LONG_TIMER: usize = 12;
pub(crate) const LONG_MS: u32 = 520;
/// Повторная проверка системных цветов после смены темы/обоев (гонка записи в реестр).
pub(crate) const SYS_COLOR_TIMER: usize = 13;
/// Итог броска на остров показан достаточно.
pub(crate) const DROP_TIMER: usize = 14;
/// Проверка напоминаний о событиях календаря.
pub(crate) const EVENT_TIMER: usize = 15;
pub(crate) const EVENT_TICK_MS: u32 = 15_000;
/// Автоскрытие кнопок контекстного меню уведомления через 1,5 с после ухода курсора.
pub(crate) const NOTIF_MENU_TIMER: usize = 17;
/// Плашка «Быстрый доступ» на свёрнутом острове при перетаскивании, логические пиксели.
pub(crate) const DROP_PILL: (f32, f32) = (256.0, 40.0);
pub(crate) const WM_CLIPBOARDUPDATE: u32 = 0x031D;
pub(crate) const WM_HOTKEY: u32 = 0x0312;
pub(crate) const HOTKEY_ID: i32 = 1;
/// Горячая клавиша раздела «Быстрый доступ».
pub(crate) const QUICK_HOTKEY_ID: i32 = 2;
/// Сдвиг содержимого при смене вкладки (логические пиксели).
pub(crate) const SLIDE: f32 = 16.0;

pub(crate) const CMD_SETTINGS: usize = 1;
pub(crate) const CMD_RELOAD: usize = 2;
pub(crate) const CMD_AUTOSTART: usize = 3;
pub(crate) const CMD_EXIT: usize = 4;
pub(crate) const CMD_PICKER: usize = 5;

/// Запускает (или перезапускает) опрос окружения. Таймер работает всё время, поэтому ему дан допуск:
/// Windows объединяет его пробуждения с другими системными таймерами, и в простое процессор
/// просыпается реже, а реакция запаздывает не больше чем на четверть периода (до 100 мс).
pub(crate) unsafe fn start_env_timer(hwnd: HWND, ms: u32) {
    SetCoalescableTimer(Some(hwnd), ENV_TIMER, ms, None, (ms / 4).min(100));
}



fn main() {
    #[cfg(feature = "gallery")]
    if let Some(dir) = std::env::args().skip_while(|a| a != "--gallery").nth(1) {
        gallery::run(std::path::Path::new(&dir));
        return;
    }
    log::init();
    if !sys::acquire_single_instance() {
        log::info("Island уже запущен, второй экземпляр завершается");
        return;
    }
    // Временные снимки прошлого сеанса: их превью уже нет.
    tools::clean_shots(None);
    if let Err(e) = run() {
        log::error(&format!("фатальная ошибка: {e}"));
    }
}

fn run() -> Result<()> {
    let mut cfg = config::load();
    // Прежний выбор из strip.txt переносится в config.toml один раз.
    if let Some(l) = tabs::read_lines(STRIP_FILE).first() {
        cfg.strip_over_maximized = l.trim() == "1";
        config::save(&cfg);
        let _ = std::fs::remove_file(sys::data_dir().join(STRIP_FILE));
    }
    i18n::set(i18n::from_config(&cfg.language));
    log::info("запуск");
    let state = state::load();
    sys::init_notif_banners(cfg.popup_notifications || state.dnd_restore_popups);
    let now = sys::now_secs();
    let weather_fresh = state.weather.time > 0 && now.saturating_sub(state.weather.time) < 24 * 3600;
    if weather_fresh
        && !state.weather.city.is_empty()
        && (cfg.weather_city.is_empty() || cfg.weather_city.eq_ignore_ascii_case(&state.weather.city))
    {
        online::init_cached_weather(state.weather.temp, state.weather.code, state.weather.city.clone());
    }
    online::init_cached_speed(state.speed.down, state.speed.up, state.speed.place.clone(), state.speed.time);
    online::init_cached_calendar(&cfg.calendar_ics);
    // OLE (перетаскивание) требует STA: поток инициализируется до создания окон и очереди композиции.
    let ole = dnd::init();
    if !ole {
        log::error("OLE недоступен: перетаскивание на остров и с него отключено");
    }
    let mut app = App::new(cfg, &state)?;
    let mut last = Instant::now();
    let mut dirty = true;
    let mut perf = perf::Perf::new();

    unsafe {
        // WinRT и COM нужны вкладкам (Wi-Fi, медиа, громкость): MTA, чтобы `.get()` не зависал.
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        bg::start(app.hwnd);
        // Мини-плееру нужно знать о музыке и при свёрнутом острове: подписка на события сессии.
        bg::send(bg::Cmd::Media);
        let cfg = app.cfg.clone();
        // Ширина острова нужна сеткам до загрузки раскладки: виджеты «на весь остров» занимают её целиком.
        app.tabs.set_min_cols(app.min_grid_cols());
        app.tabs.load(&cfg, &state);
        dnd::set_full(app.tabs.quick_full());
        let drop_target = ole && dnd::register(app.hwnd);
        app.retarget();
        app.body.snap();
        if let Err(e) = AddClipboardFormatListener(app.hwnd) {
            log::error(&format!("не удалось подписаться на буфер обмена: {e}"));
        }
        app.add_tray();
        app.register_hotkey();
        if let Err(e) = WTSRegisterSessionNotification(app.hwnd, 0) {
            log::error(&format!("не удалось подписаться на блокировку сессии: {e}"));
        }
        // Смена активного окна, сворачивание/разворачивание и окончание перетаскивания окна — мгновенная реакция;
        // развернуть окно без смены фокуса ловит редкий опрос (400 мс).
        let hooks = [
            SetWinEventHook(
                EVENT_SYSTEM_FOREGROUND,
                EVENT_SYSTEM_FOREGROUND,
                None,
                Some(on_win_event),
                0,
                0,
                WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS,
            ),
            SetWinEventHook(
                EVENT_SYSTEM_MINIMIZESTART,
                EVENT_SYSTEM_MINIMIZEEND,
                None,
                Some(on_win_event),
                0,
                0,
                WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS,
            ),
            SetWinEventHook(
                EVENT_SYSTEM_MOVESIZEEND,
                EVENT_SYSTEM_MOVESIZEEND,
                None,
                Some(on_win_event),
                0,
                0,
                WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS,
            ),
            SetWinEventHook(
                EVENT_SYSTEM_CAPTURESTART,
                EVENT_SYSTEM_DRAGDROPEND,
                None,
                Some(on_drag_win_event),
                0,
                0,
                WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS,
            ),
        ];
        let key_hook = windows::Win32::UI::WindowsAndMessaging::SetWindowsHookExW(
            windows::Win32::UI::WindowsAndMessaging::WH_KEYBOARD_LL,
            Some(wnd::on_key_hook),
            None,
            0,
        );
        if let Err(e) = &key_hook {
            log::error(&format!("не удалось поставить хук клавиатуры: {e}"));
        }
        start_env_timer(app.hwnd, app.cfg.env_poll_ms);
        SetTimer(Some(app.hwnd), UPDATE_TIMER, update::ms_to_next_hour(), None);
        SetTimer(Some(app.hwnd), EVENT_TIMER, EVENT_TICK_MS, None);
        app.watch_display_power();
        update::tick(app.cfg.auto_update);

        let mut msg = MSG::default();
        'outer: loop {
            // Простой = 0% CPU: блокируемся в GetMessage. Во время анимации — только PeekMessage.
            // Без графики рисовать нечем — тоже ждём в GetMessage (разбудит таймер восстановления).
            let busy = app.gfx.is_some() && (app.animating() || dirty);
            if busy {
                while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
                    if msg.message == WM_QUIT {
                        break 'outer;
                    }
                    let _ = TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }
            } else {
                if !GetMessageW(&mut msg, None, 0, 0).as_bool() {
                    break;
                }
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }

            let events: Vec<Ev> = EVENTS.with(|v| std::mem::take(&mut *v.borrow_mut()));
            for e in events {
                dirty |= app.handle(e);
            }
            dirty |= app.sync_tabs();

            let now = Instant::now();
            let dt = (now - last).as_secs_f32().min(0.05);
            last = now;

            if app.gfx.is_some() && (app.animating() || dirty) {
                app.step(dt);
                // Регион окна обновляем до показа кадра, чтобы он не отставал от картинки.
                app.apply_region();
                if let Err(e) = app.render() {
                    log::error(&format!("ошибка отрисовки, пересоздаю графику: {e}"));
                    app.lose_gfx();
                    dirty = true;
                } else {
                    perf.frame();
                    app.check_hover();
                    dirty = app.animating();
                    if !dirty {
                        perf.flush();
                    }
                    app.sync_focus();
                    app.update_ime();
                    dirty |= app.sync_tabs();
                }
            }

            // Свернулись и успокоились — отдаём системе всё, что не нужно в простое.
            if app.trim_pending && !app.expanded && !app.animating() && !dirty && app.gfx.is_some() {
                app.trim_pending = false;
                sys::trim_working_set();
            }
        }
        // Выход из трея сразу после правки: не теряем отложенное сохранение настроек.
        if app.save_pending {
            config::save(&app.cfg);
        }
        state::flush();
        for h in hooks {
            let _ = UnhookWinEvent(h);
        }
        let _ = RemoveClipboardFormatListener(app.hwnd);
        if drop_target {
            dnd::revoke(app.hwnd);
        }
        sys::tray_remove(app.hwnd);
    }
    log::info("выход");
    Ok(())
}
