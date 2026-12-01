use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

use super::*;

// ---------- События от оконной процедуры к главному циклу ----------

pub(crate) enum Ev {
    /// Мышь двигается над окном (окно обрезано регионом до области острова).
    Move,
    /// Система сообщила, что мышь покинула окно.
    MouseLeft,
    /// Истекла задержка сворачивания.
    LeaveTimer,
    /// Левая кнопка нажата / отпущена (координаты клиентской области).
    Down(i32, i32),
    Up,
    /// Захват мыши потерян извне (например, перехвачен другим окном без `WM_LBUTTONUP`).
    CaptureLost,
    /// Колесо мыши, сырое значение `WHEEL_DELTA` (120 на «ступеньку»).
    Wheel(i32),
    /// Символ из `WM_CHAR` и код клавиши из `WM_KEYDOWN` (с флагом расширенной клавиши из `lParam`).
    Char(u32),
    Key(u32, bool),
    /// Окно потеряло активацию (клик в другое окно).
    Deactivated,
    /// Таймер мигания курсора.
    Caret,
    /// Пора перепроверить, что сейчас на экране (развёрнутое окно, игра).
    Recheck,
    /// Событие мыши от значка в трее (`WM_RBUTTONUP` и т. п.).
    Tray(u32),
    /// Курсор у верхнего края другого монитора (хэндл окна горячей зоны).
    Hot(isize),
    /// Сработала глобальная горячая клавиша (`HOTKEY_ID` — Apps, `QUICK_HOTKEY_ID` — «Быстрый доступ»).
    Hotkey(i32),
    /// Сменились мониторы, разрешение или DPI.
    Display,
    /// Компьютер проснулся или разблокирован.
    Resume,
    Lock,
    /// Сессия разблокирована.
    Unlock,
    /// Экран включился или погас (состояние дисплея).
    ScreenPower(bool),
    /// Пора проверить напоминания о событиях календаря.
    EventTick,
    RecoverTimer,
    /// Explorer перезапустился — значок трея нужно добавить заново.
    TaskbarCreated,
    /// Секундный тик видимой вкладки.
    Poll,
    /// Сработал таймер вкладки Today.
    Alarm,
    /// Фоновый поток или поток миниатюр сообщил о новых данных.
    Bg,
    /// Изменился буфер обмена.
    Clip,
    /// Громкость (0..1) или «без звука» изменились.
    Volume(f32, bool),
    /// Изменилось питание: сеть/батарея или заряд.
    PowerChange,
    /// Уведомление в свёрнутой форме отработало своё.
    ToastTimer,
    /// Секундный тик мини-плеера.
    LiveTick,
    /// Правый клик по острову (координаты клиента в пикселях окна).
    RightClick(i32, i32),
    /// Истекло 1,5 с после ухода курсора с карточки уведомления с открытым меню ПКМ.
    NotifMenuTimer,
    /// Началась новая минута: обновить часы на свёрнутом острове.
    FaceTick,
    /// Часовой тик: пора ли суточная проверка обновлений.
    UpdateTimer,
    /// Системные цвета (акцент Windows, светлая/тёмная тема) изменились.
    SysColors,
    /// Повторная проверка системных цветов (отложенный опрос реестра после смены темы/обоев).
    SysColorsRetry,
    /// Изменилось состояние композиции DWM (перезапуск DWM, RDP, смена видеодрайвера).
    DwmChanged,
    /// Нажат PrtSc или Win+Shift+S: остров прячется на время скриншота.
    Shot,
    /// Кнопку удерживают дольше `LONG_MS`.
    LongPress,
    /// На остров навели перетаскиваемое: `true` — это можно добавить в «Быстрый доступ».
    DragEnter(bool),
    /// Перетаскиваемое ушло с острова, не будучи брошенным.
    DragLeave,
    /// Брошено на остров: записи для «Быстрого доступа» (пустой список — отказ).
    Dropped(Vec<String>),
    /// Итог броска показан достаточно.
    DropTimer,
    /// Внешнее системное перетаскивание (OLE DoDragDrop) началось или закончилось.
    ExtDrag(bool),
    /// У пипетки есть запросы (`tools::on_pick` читает их из памяти процесса, не из сообщения).
    Pick,
    /// Пипетка открыта слишком долго — закрыть.
    PickTimeout,
}

/// Вкладка ждёт сочетание для горячей клавиши: Alt+клавиша приходит как `WM_SYSKEYDOWN`, и её надо
/// забрать себе, а не отдать системе.
pub(crate) static RECORDING: AtomicBool = AtomicBool::new(false);

thread_local! {
    pub(crate) static EVENTS: RefCell<Vec<Ev>> = const { RefCell::new(Vec::new()) };
    pub(crate) static MAIN_WND: Cell<HWND> = const { Cell::new(HWND(std::ptr::null_mut())) };
    pub(crate) static TASKBAR_MSG: Cell<u32> = const { Cell::new(0) };
    static CAPTURING: Cell<bool> = const { Cell::new(false) };
}

pub(crate) fn push(e: Ev) {
    EVENTS.with(|v| v.borrow_mut().push(e));
}

pub(crate) unsafe extern "system" fn on_win_event(
    _hook: HWINEVENTHOOK,
    _event: u32,
    _hwnd: HWND,
    _id_object: i32,
    _id_child: i32,
    _thread: u32,
    _time: u32,
) {
    let main = MAIN_WND.with(|w| w.get());
    let _ = PostMessageW(Some(main), WM_RECHECK, WPARAM(0), LPARAM(0));
}

/// Хук системных событий OLE drag-and-drop (`EVENT_SYSTEM_DRAGDROPSTART/END` и захват мыши
/// окном `CLIPBRDWNDCLASS`, которое создаёт `ole32!DoDragDrop` в чужом процессе).
pub(crate) unsafe extern "system" fn on_drag_win_event(
    _hook: HWINEVENTHOOK,
    event: u32,
    hwnd: HWND,
    _id_object: i32,
    _id_child: i32,
    _thread: u32,
    _time: u32,
) {
    const CLIPBRD_CLASS: [u16; 15] = [
        b'C' as u16, b'L' as u16, b'I' as u16, b'P' as u16, b'B' as u16,
        b'R' as u16, b'D' as u16, b'W' as u16, b'N' as u16, b'D' as u16,
        b'C' as u16, b'L' as u16, b'A' as u16, b'S' as u16, b'S' as u16,
    ];
    let active = match event {
        EVENT_SYSTEM_DRAGDROPSTART => Some(true),
        EVENT_SYSTEM_DRAGDROPEND => Some(false),
        EVENT_SYSTEM_CAPTURESTART | EVENT_SYSTEM_CAPTUREEND if !hwnd.0.is_null() => {
            let mut buf = [0u16; 32];
            let n = GetClassNameW(hwnd, &mut buf).max(0) as usize;
            if n == CLIPBRD_CLASS.len() && buf[..n] == CLIPBRD_CLASS {
                Some(event == EVENT_SYSTEM_CAPTURESTART)
            } else {
                None
            }
        }
        _ => None,
    };
    if let Some(active) = active {
        let main = MAIN_WND.with(|w| w.get());
        if !main.0.is_null() {
            let _ = PostMessageW(Some(main), WM_EXT_DRAG, WPARAM(active as usize), LPARAM(0));
        }
    }
}

/// Хук клавиатуры: PrtSc и Win+Shift+S будят главное окно, чтобы остров ушёл с экрана до съёмки.
/// Клавиши хук не съедает (`CallNextHookEx`), в колбэке только `PostMessageW`.
pub(crate) unsafe extern "system" fn on_key_hook(code: i32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    use windows::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_LWIN, VK_RWIN, VK_SHIFT, VK_SNAPSHOT};
    use windows::Win32::UI::WindowsAndMessaging::{CallNextHookEx, KBDLLHOOKSTRUCT, WM_KEYDOWN, WM_SYSKEYDOWN};
    if code >= 0 && (wp.0 as u32 == WM_KEYDOWN || wp.0 as u32 == WM_SYSKEYDOWN) {
        let vk = (*(lp.0 as *const KBDLLHOOKSTRUCT)).vkCode;
        let down = |k: u16| GetAsyncKeyState(k as i32) < 0;
        let win_shift_s = vk == 0x53 && (down(VK_LWIN.0) || down(VK_RWIN.0)) && down(VK_SHIFT.0);
        if vk == VK_SNAPSHOT.0 as u32 || win_shift_s {
            let main = MAIN_WND.with(|w| w.get());
            let _ = PostMessageW(Some(main), WM_SHOT, WPARAM(0), LPARAM(0));
        }
    }
    CallNextHookEx(None, code, wp, lp)
}

/// Проверяет, относится ли сообщение `WM_SETTINGCHANGE` к смене обоев или системного оформления.
pub(crate) unsafe fn is_theme_setting_change(wp: WPARAM, lp: LPARAM) -> bool {
    if wp.0 == windows::Win32::UI::WindowsAndMessaging::SPI_SETDESKWALLPAPER.0 as usize {
        return true;
    }
    // Специальные возможности → «Показывать анимацию»: как и смена обоев, приходит без строки
    // параметра (`lp` нулевой), поэтому проверяем `wp` отдельно, а не общей веткой `lp.0 == 0`.
    if wp.0 == windows::Win32::UI::WindowsAndMessaging::SPI_SETCLIENTAREAANIMATION.0 as usize {
        return true;
    }
    if lp.0 == 0 {
        return wp.0 == 0;
    }
    let Ok(s) = PCWSTR(lp.0 as *const u16).to_string() else {
        return false;
    };
    sys::is_theme_setting_str(&s)
}

pub(crate) unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_MOUSEMOVE => {
            let mut t = TRACKMOUSEEVENT {
                cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
                dwFlags: TME_LEAVE,
                hwndTrack: hwnd,
                dwHoverTime: 0,
            };
            let _ = TrackMouseEvent(&mut t);
            push(Ev::Move);
            LRESULT(0)
        }
        WM_MOUSELEAVE => {
            push(Ev::MouseLeft);
            LRESULT(0)
        }
        WM_TIMER if wp.0 == LEAVE_TIMER => {
            push(Ev::LeaveTimer);
            LRESULT(0)
        }
        WM_TIMER if wp.0 == ENV_TIMER => {
            push(Ev::Recheck);
            LRESULT(0)
        }
        WM_TIMER if wp.0 == RECOVER_TIMER => {
            push(Ev::RecoverTimer);
            LRESULT(0)
        }
        WM_RECHECK => {
            push(Ev::Recheck);
            LRESULT(0)
        }
        WM_SHOT => {
            push(Ev::Shot);
            LRESULT(0)
        }
        crate::tools::WM_PICK => {
            push(Ev::Pick);
            LRESULT(0)
        }
        WM_TIMER if wp.0 == crate::tools::PICK_TIMER => {
            push(Ev::PickTimeout);
            LRESULT(0)
        }
        WM_EXT_DRAG => {
            push(Ev::ExtDrag(wp.0 != 0));
            LRESULT(0)
        }
        WM_TRAY => {
            push(Ev::Tray((lp.0 & 0xffff) as u32));
            LRESULT(0)
        }
        WM_HOTKEY => {
            push(Ev::Hotkey(wp.0 as i32));
            LRESULT(0)
        }
        WM_DISPLAYCHANGE | WM_DPICHANGED => {
            push(Ev::Display);
            LRESULT(0)
        }
        WM_POWERBROADCAST => {
            if wp.0 as u32 == PBT_APMRESUMEAUTOMATIC || wp.0 as u32 == PBT_APMRESUMESUSPEND {
                push(Ev::Resume);
            } else if wp.0 as u32 == PBT_APMPOWERSTATUSCHANGE {
                push(Ev::PowerChange);
            } else if wp.0 as u32 == PBT_POWERSETTINGCHANGE && lp.0 != 0 {
                let s = &*(lp.0 as *const POWERBROADCAST_SETTING);
                if s.PowerSetting == GUID_CONSOLE_DISPLAY_STATE && s.DataLength >= 4 {
                    // 0 — экран выключен, 1 — включён, 2 — приглушён.
                    push(Ev::ScreenPower(s.Data[0] != 0));
                } else if s.PowerSetting == windows::Win32::System::SystemServices::GUID_POWER_SAVING_STATUS {
                    // Режим энергосбережения отключает эффекты композиции (UISettings::AdvancedEffectsEnabled).
                    push(Ev::SysColors);
                }
            }
            LRESULT(1)
        }
        WM_WTSSESSION_CHANGE => {
            match wp.0 {
                WTS_SESSION_LOCK => push(Ev::Lock),
                WTS_SESSION_UNLOCK => push(Ev::Unlock),
                _ => {}
            }
            LRESULT(0)
        }
        WM_LBUTTONDOWN => {
            let x = (lp.0 & 0xffff) as i16 as i32;
            let y = ((lp.0 >> 16) & 0xffff) as i16 as i32;
            // Захват мыши: перетаскивание ползунка и выделение текста за пределами острова.
            CAPTURING.with(|c| c.set(true));
            SetCapture(hwnd);
            push(Ev::Down(x, y));
            LRESULT(0)
        }
        WM_LBUTTONUP => {
            CAPTURING.with(|c| c.set(false));
            let _ = ReleaseCapture();
            push(Ev::Up);
            LRESULT(0)
        }
        WM_CAPTURECHANGED => {
            if CAPTURING.with(|c| c.replace(false)) {
                push(Ev::CaptureLost);
            }
            LRESULT(0)
        }
        WM_RBUTTONUP => {
            push(Ev::RightClick(lp.0 as i16 as i32, (lp.0 >> 16) as i16 as i32));
            LRESULT(0)
        }
        WM_MOUSEWHEEL => {
            push(Ev::Wheel(((wp.0 >> 16) & 0xffff) as i16 as i32));
            LRESULT(0)
        }
        WM_CHAR => {
            push(Ev::Char(wp.0 as u32));
            LRESULT(0)
        }
        WM_KEYDOWN => {
            push(Ev::Key(wp.0 as u32, (lp.0 & (1 << 24)) != 0));
            LRESULT(0)
        }
        WM_SYSKEYDOWN if RECORDING.load(Ordering::Relaxed) => {
            push(Ev::Key(wp.0 as u32, (lp.0 & (1 << 24)) != 0));
            LRESULT(0)
        }
        WM_ACTIVATE => {
            if (wp.0 & 0xffff) as u32 == WA_INACTIVE {
                push(Ev::Deactivated);
            }
            LRESULT(0)
        }
        WM_KILLFOCUS => {
            push(Ev::Deactivated);
            LRESULT(0)
        }
        WM_TIMER if wp.0 == CARET_TIMER => {
            push(Ev::Caret);
            LRESULT(0)
        }
        WM_TIMER if wp.0 == POLL_TIMER => {
            push(Ev::Poll);
            LRESULT(0)
        }
        WM_TIMER if wp.0 == EVENT_TIMER => {
            push(Ev::EventTick);
            LRESULT(0)
        }
        WM_TIMER if wp.0 == ALARM_TIMER => {
            push(Ev::Alarm);
            LRESULT(0)
        }
        WM_TIMER if wp.0 == TOAST_TIMER => {
            push(Ev::ToastTimer);
            LRESULT(0)
        }
        WM_TIMER if wp.0 == LIVE_TIMER => {
            push(Ev::LiveTick);
            LRESULT(0)
        }
        WM_TIMER if wp.0 == NOTIF_MENU_TIMER => {
            push(Ev::NotifMenuTimer);
            LRESULT(0)
        }
        WM_TIMER if wp.0 == UPDATE_TIMER => {
            push(Ev::UpdateTimer);
            LRESULT(0)
        }
        WM_TIMER if wp.0 == FACE_TIMER => {
            push(Ev::FaceTick);
            LRESULT(0)
        }
        WM_TIMER if wp.0 == LONG_TIMER => {
            push(Ev::LongPress);
            LRESULT(0)
        }
        WM_TIMER if wp.0 == SYS_COLOR_TIMER => {
            push(Ev::SysColorsRetry);
            LRESULT(0)
        }
        WM_TIMER if wp.0 == DROP_TIMER => {
            push(Ev::DropTimer);
            LRESULT(0)
        }
        WM_THEMECHANGED | WM_SYSCOLORCHANGE | WM_DWMCOLORIZATIONCOLORCHANGED => {
            push(Ev::SysColors);
            LRESULT(0)
        }
        WM_DWMCOMPOSITIONCHANGED => {
            push(Ev::DwmChanged);
            LRESULT(0)
        }
        WM_SETTINGCHANGE => {
            // Тема, акцент и обои рабочего стола (в т. ч. Wallpaper Engine).
            if is_theme_setting_change(wp, lp) {
                push(Ev::SysColors);
            }
            LRESULT(0)
        }
        bg::WM_BG => {
            push(Ev::Bg);
            LRESULT(0)
        }
        bg::WM_VOLUME => {
            push(Ev::Volume(wp.0 as f32 / 1000.0, lp.0 != 0));
            LRESULT(0)
        }
        WM_CLIPBOARDUPDATE => {
            push(Ev::Clip);
            LRESULT(0)
        }
        WM_MOUSEACTIVATE => LRESULT(MA_NOACTIVATE as isize),
        WM_QUERYENDSESSION => LRESULT(1),
        WM_ENDSESSION => {
            if wp.0 != 0 {
                crate::state::flush();
            }
            LRESULT(0)
        }
        WM_DESTROY => {
            crate::state::flush();
            PostQuitMessage(0);
            LRESULT(0)
        }
        m if m != 0 && m == TASKBAR_MSG.with(|c| c.get()) => {
            push(Ev::TaskbarCreated);
            LRESULT(0)
        }
        WM_GETOBJECT => match sys::handle_get_object(hwnd, wp, lp) {
            Some(r) => r,
            None => DefWindowProcW(hwnd, msg, wp, lp),
        },
        _ => DefWindowProcW(hwnd, msg, wp, lp),
    }
}

/// Окно-подложка под стекло: ничего не рисует и не принимает ввод.
pub(crate) unsafe extern "system" fn glass_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_MOUSEACTIVATE => LRESULT(MA_NOACTIVATE as isize),
        WM_NCHITTEST => LRESULT(HTTRANSPARENT as isize),
        WM_ERASEBKGND => LRESULT(1),
        _ => DefWindowProcW(hwnd, msg, wp, lp),
    }
}

/// Окно горячей зоны на верхнем краю другого монитора: почти невидимое, но ловит мышь.
pub(crate) unsafe extern "system" fn hot_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_MOUSEMOVE => {
            push(Ev::Hot(hwnd.0 as isize));
            LRESULT(0)
        }
        WM_MOUSEACTIVATE => LRESULT(MA_NOACTIVATE as isize),
        _ => DefWindowProcW(hwnd, msg, wp, lp),
    }
}

pub(crate) unsafe extern "system" fn enum_monitor(m: HMONITOR, _dc: HDC, rc: *mut RECT, lp: LPARAM) -> BOOL {
    let list = &mut *(lp.0 as *mut Vec<(HMONITOR, RECT)>);
    list.push((m, *rc));
    TRUE
}

/// Состояние перебора окон в `probe`.
pub(crate) struct ScanCtx {
    pub(crate) own: HWND,
    pub(crate) mon: RECT,
    pub(crate) covered: bool,
}

pub(crate) unsafe extern "system" fn scan_window(hwnd: HWND, lp: LPARAM) -> BOOL {
    let ctx = &mut *(lp.0 as *mut ScanCtx);
    if hwnd == ctx.own || !IsWindowVisible(hwnd).as_bool() || IsIconic(hwnd).as_bool() {
        return TRUE;
    }
    // Оверлеи, всплывашки и наши зоны окном приложения не считаются.
    let ex = GetWindowLongW(hwnd, GWL_EXSTYLE) as u32;
    if ex & (WS_EX_TOOLWINDOW.0 | WS_EX_NOACTIVATE.0 | WS_EX_TRANSPARENT.0) != 0 {
        return TRUE;
    }
    // Скрытые окна UWP и окна с других виртуальных рабочих столов.
    let mut cloaked = 0u32;
    let _ = DwmGetWindowAttribute(
        hwnd,
        DWMWA_CLOAKED,
        &mut cloaked as *mut u32 as *mut std::ffi::c_void,
        size_of::<u32>() as u32,
    );
    if cloaked != 0 {
        return TRUE;
    }
    let mut buf = [0u16; 64];
    let n = GetClassNameW(hwnd, &mut buf).max(0) as usize;
    match String::from_utf16_lossy(&buf[..n]).as_str() {
        // Панель задач не закрывает остров и не должна менять состояние.
        "Shell_TrayWnd" | "Shell_SecondaryTrayWnd" => return TRUE,
        // Дошли до рабочего стола — выше него ничего нет.
        "Progman" | "WorkerW" => {
            ctx.covered = false;
            return BOOL(0);
        }
        _ => {}
    }
    let mut rc = RECT::default();
    if GetWindowRect(hwnd, &mut rc).is_err() {
        return TRUE;
    }
    let m = ctx.mon;
    let on_monitor = rc.right > m.left && rc.left < m.right && rc.bottom > m.top && rc.top < m.bottom;
    // Крошечные «видимые» служебные окна пропускаем.
    if !on_monitor || rc.right - rc.left < 32 || rc.bottom - rc.top < 32 {
        return TRUE;
    }
    let covers = rc.left <= m.left && rc.top <= m.top && rc.right >= m.right && rc.bottom >= m.bottom;
    ctx.covered = IsZoomed(hwnd).as_bool() || covers;
    BOOL(0)
}

/// Масштаб интерфейса из настроек (биты f32); читается при каждом расчёте размера окна.
static UI_SCALE: AtomicU32 = AtomicU32::new(0);

pub(crate) fn set_ui_scale(v: f32) {
    UI_SCALE.store(v.to_bits(), Ordering::Relaxed);
}

/// Коэффициент DPI (1.25 при 125% в Windows) последнего измеренного монитора; в Настройках
/// масштаб показывается суммарно: DPI × множитель.
static DPI_FACTOR: AtomicU32 = AtomicU32::new(0);

pub(crate) fn dpi_factor() -> f32 {
    match DPI_FACTOR.load(Ordering::Relaxed) {
        0 => 1.0,
        b => f32::from_bits(b),
    }
}

pub(crate) unsafe fn monitor_scale(mon: HMONITOR) -> f32 {
    let (mut x, mut y) = (96u32, 96u32);
    let _ = GetDpiForMonitor(mon, MDT_EFFECTIVE_DPI, &mut x, &mut y);
    let zoom = match UI_SCALE.load(Ordering::Relaxed) {
        0 => config::DEFAULT_SCALE,
        b => f32::from_bits(b),
    };
    DPI_FACTOR.store((x as f32 / 96.0).to_bits(), Ordering::Relaxed);
    let mut scale = x as f32 / 96.0 * zoom;
    // Окно не должно быть больше монитора.
    let mut mi = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
    if GetMonitorInfoW(mon, &mut mi).as_bool() {
        let (mw, mh) = ((mi.rcMonitor.right - mi.rcMonitor.left) as f32, (mi.rcMonitor.bottom - mi.rcMonitor.top) as f32);
        scale = scale.min(mw / WIN_LOGICAL.0).min(mh * 0.95 / WIN_LOGICAL.1);
    }
    scale
}

/// Ширина подписи каждой вкладки (логические пиксели, вместе с внутренними полями).
pub(crate) unsafe fn measure_tabs(dwrite: &IDWriteFactory, scale: f32, cfg: &crate::config::Config) -> Result<Vec<f32>> {
    let text = gfx::make_text(dwrite, scale)?;
    let tracking = gfx::tab_tracking(scale);
    // Индекс — номер вкладки; на странице настроек (между встроенными и собственными) подписи нет.
    let mut widths = vec![0.0f32; crate::tabs::CUSTOM_BASE + cfg.custom.len()];
    for (i, width) in widths.iter_mut().enumerate() {
        let wide: Vec<u16> = cfg.tab_label(i).encode_utf16().collect();
        let layout = dwrite.CreateTextLayout(&wide, &text, 1000.0, 100.0)?;
        crate::ui::apply_tracking(&layout, tracking, wide.len() as u32);
        let mut m = DWRITE_TEXT_METRICS::default();
        layout.GetMetrics(&mut m)?;
        *width = m.widthIncludingTrailingWhitespace / scale + TAB_PAD * 2.0;
    }
    Ok(widths)
}

/// Включает размытие фона за окном (акцент «blur behind» через `SetWindowCompositionAttribute`).
/// Размывается вся область окна — форму задаёт `SetWindowRgn`.
/// `false` — вызова нет или он не удался: размытия не будет.
/// Используется как откат, когда Composition HostBackdropBrush недоступен.
pub(crate) unsafe fn enable_blur_behind(hwnd: HWND) -> bool {
    #[repr(C)]
    struct Accent {
        state: u32,
        flags: u32,
        color: u32,
        anim: u32,
    }
    #[repr(C)]
    struct Wca {
        attr: u32,
        data: *mut Accent,
        size: usize,
    }
    type F = unsafe extern "system" fn(HWND, *mut Wca) -> i32;
    let Ok(user32) = GetModuleHandleW(w!("user32.dll")) else { return false };
    let Some(f) = windows::Win32::System::LibraryLoader::GetProcAddress(user32, windows::core::s!("SetWindowCompositionAttribute")) else { return false };
    // SAFETY: сигнатура недокументированной функции user32 (WINCOMPATTRDATA) стабильна с Windows 10.
    let f: F = std::mem::transmute(f);
    let mut acc = Accent { state: 3, flags: 0, color: 0, anim: 0 };
    let mut d = Wca { attr: 19, data: &mut acc, size: size_of::<Accent>() };
    f(hwnd, &mut d) != 0
}

/// Расширенные стили окна-подложки стекла:
/// для `Windows.UI.Composition` (`HostBackdropBrush`, Win 11+) нужны `WS_EX_LAYERED | WS_EX_NOREDIRECTIONBITMAP`,
/// а для отката `accent blur-behind + SetWindowRgn` (Win 10) окно должно иметь обычный bitmap перенаправления без этих флагов.
pub(crate) const fn glass_ex_style(composition: bool) -> WINDOW_EX_STYLE {
    let base = WS_EX_TOPMOST.0 | WS_EX_TOOLWINDOW.0 | WS_EX_NOACTIVATE.0 | WS_EX_TRANSPARENT.0;
    if composition {
        WINDOW_EX_STYLE(base | WS_EX_LAYERED.0 | WS_EX_NOREDIRECTIONBITMAP.0)
    } else {
        WINDOW_EX_STYLE(base)
    }
}

/// Создаёт вспомогательное окно-подложку стекла (`IslandGlass`) с нужными стилями.
pub(crate) unsafe fn create_glass_window(hinst: HINSTANCE, composition: bool) -> Result<HWND> {
    CreateWindowExW(
        glass_ex_style(composition),
        w!("IslandGlass"),
        w!(""),
        WS_POPUP,
        0,
        0,
        16,
        16,
        None,
        None,
        Some(hinst),
        None,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn glass_ex_style_differs_between_composition_and_win10_fallback() {
        let win10 = glass_ex_style(false);
        assert_eq!(win10.0 & WS_EX_LAYERED.0, 0);
        assert_eq!(win10.0 & WS_EX_NOREDIRECTIONBITMAP.0, 0);
        assert_ne!(win10.0 & WS_EX_TOPMOST.0, 0);
        assert_ne!(win10.0 & WS_EX_TOOLWINDOW.0, 0);
        assert_ne!(win10.0 & WS_EX_NOACTIVATE.0, 0);
        assert_ne!(win10.0 & WS_EX_TRANSPARENT.0, 0);

        let win11 = glass_ex_style(true);
        assert_ne!(win11.0 & WS_EX_LAYERED.0, 0);
        assert_ne!(win11.0 & WS_EX_NOREDIRECTIONBITMAP.0, 0);
        assert_eq!(win11.0 & win10.0, win10.0);
    }
}

