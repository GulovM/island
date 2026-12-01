use super::*;

impl App {
    pub(crate) unsafe fn place_window(&mut self, force: bool) {
        let now = (self.win_x, self.win_y, self.win_w, self.win_h);
        if !force && now == self.placed {
            return;
        }
        self.placed = now;
        let _ = SetWindowPos(self.hwnd, Some(HWND_TOPMOST), now.0, now.1, now.2, now.3, SWP_NOACTIVATE);
    }

    /// Переутверждает HWND_TOPMOST для окна острова, подложки стекла и зон наведения.
    /// Вызывается при смене активного окна, развороте окна, смене монитора или потере WS_EX_TOPMOST.
    /// В простое не делает лишних вызовов Win32 (0% CPU).
    pub(crate) unsafe fn ensure_topmost(&mut self, force: bool) {
        if self.hidden {
            return;
        }
        let ex = GetWindowLongW(self.hwnd, GWL_EXSTYLE) as u32;
        let lost_topmost = (ex & WS_EX_TOPMOST.0) == 0;

        // Проверяем, находится ли окно острова на вершине Z-порядка.
        // GetWindow(hwnd, GW_HWNDPREV) возвращает окно, находящееся выше нашего в Z-порядке.
        let not_on_top = GetWindow(self.hwnd, GW_HWNDPREV)
            .is_ok_and(|prev| !prev.0.is_null() && prev != self.glass_wnd);

        if force || lost_topmost || not_on_top {
            let _ = SetWindowPos(
                self.hwnd,
                Some(HWND_TOPMOST),
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
            );
            // Подложка стекла должна иметь WS_EX_TOPMOST и стоять сразу за основным окном.
            let g_ex = GetWindowLongW(self.glass_wnd, GWL_EXSTYLE) as u32;
            let lost_g_top = (g_ex & WS_EX_TOPMOST.0) == 0;
            if lost_g_top {
                let _ = SetWindowPos(
                    self.glass_wnd,
                    Some(HWND_TOPMOST),
                    0,
                    0,
                    0,
                    0,
                    SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
                );
            }
            let behind_main = GetWindow(self.hwnd, GW_HWNDNEXT).is_ok_and(|w| w == self.glass_wnd);
            if IsWindowVisible(self.glass_wnd).as_bool() && (lost_g_top || !behind_main) {
                let _ = SetWindowPos(
                    self.glass_wnd,
                    Some(self.hwnd),
                    0,
                    0,
                    0,
                    0,
                    SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
                );
                // На пути Win 10 (`SetWindowRgn`) перестановка может сбросить регион в DWM — пересчитываем его.
                if self.backdrop.is_none() {
                    self.blur_key.set((i32::MIN, 0, 0, 0, 0));
                    let _ = self.render();
                }
            }
            // Горячие зоны на других мониторах тоже должны оставаться поверх окон.
            for z in &self.hot {
                let z_ex = GetWindowLongW(z.hwnd, GWL_EXSTYLE) as u32;
                if force || (z_ex & WS_EX_TOPMOST.0) == 0 {
                    let _ = SetWindowPos(
                        z.hwnd,
                        Some(HWND_TOPMOST),
                        0,
                        0,
                        0,
                        0,
                        SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
                    );
                }
            }
        }
    }

    /// Размер тела острова сейчас: между свёрнутой и раскрытой формами по общему прогрессу `open`.
    pub(crate) fn body_size(&self) -> (f32, f32) {
        self.body.size(self.open.value)
    }

    /// Точная геометрия тела острова в физических пикселях окна:
    /// `(x0, y0, aw, ah, ear, r_top, r_bot)`. При переходе в капсулу «ушки» убираются,
    /// тело отрывается вниз от верхней кромки и все четыре угла скругляются в пилюлю.
    pub(crate) fn body_geometry(&self) -> (f32, f32, f32, f32, f32, f32, f32) {
        let s = self.scale;
        let (bw, bh) = self.body_size();
        let aw = bw.max(1.0);
        let ah = bh.max(1.0);
        let x0 = (self.win_w as f32 - aw) / 2.0;
        let open = self.open.value.clamp(0.0, 1.0);
        let collapsed_h = self.collapsed().1;

        let cap = self.capsule.value.clamp(0.0, 1.0) * (1.0 - open);
        let ear_cap = (1.0 - cap / 0.25).clamp(0.0, 1.0);
        let t = ((cap - 0.15) / 0.85).clamp(0.0, 1.0);
        let detach = t * t * (3.0 - 2.0 * t);

        let base_ear = (EAR * s * (ah / (collapsed_h * s)).min(1.0)).min(ah) * ear_cap;
        let ear = if base_ear < 0.5 { 0.0 } else { base_ear };

        let y0 = live::CAPSULE_TOP_Y * s * detach;
        let base_r = (self.cfg.corner_radius * (0.72 + 0.28 * open) * s)
            .min(aw / 2.0)
            .min(ah - ear)
            .max(0.0);
        let pill_r = (ah / 2.0).min(aw / 2.0);
        let r_top = (pill_r * detach).min(aw / 2.0).min(ah / 2.0);
        let r_bot = (base_r + (pill_r - base_r) * detach)
            .min(aw / 2.0)
            .min((ah - r_top).max(0.0))
            .max(0.0);
        (x0, y0, aw, ah, ear, r_top, r_bot)
    }

    /// Размер, к которому остров идёт: раскрытая форма или свёрнутая.
    pub(crate) fn target_size(&self) -> (f32, f32) {
        if self.expanded { self.expanded_target() } else { self.collapsed_target() }
    }

    pub(crate) fn expanded_target(&self) -> (f32, f32) {
        let id = self.cur_id();
        (self.tab_w(id) * self.scale, self.tab_h(id) * self.scale)
    }

    /// Размер свёрнутой капсулы (без расширения под таймер — он рисуется отдельной каплей).
    pub(crate) fn idle_pill_size(&self) -> (f32, f32) {
        self.collapsed()
    }

    fn toast_size(&self) -> (f32, f32) {
        self.live.display_toast().map_or(live::TOAST, |t| t.dims())
    }

    pub(crate) fn collapsed_target(&self) -> (f32, f32) {
        let collapsed = self.collapsed();
        let (w, h) = if self.stripped() {
            // Ширина прежняя: зона наведения не растёт, меняется только высота.
            (collapsed.0, STRIP_H)
        } else {
            match self.live_form() {
                live::Form::Mini => (live::MINI.0.max(collapsed.0), live::MINI.1.max(collapsed.1)),
                live::Form::Toast => {
                    let ts = self.toast_size();
                    (ts.0.max(collapsed.0), ts.1.max(collapsed.1))
                }
                live::Form::Drop => (DROP_PILL.0.max(collapsed.0), DROP_PILL.1.max(collapsed.1)),
                live::Form::Idle => self.idle_pill_size(),
            }
        };
        (w * self.scale, h * self.scale)
    }

    /// Остров стал тонкой полоской: выбран режим «всегда полоска» либо окно развёрнуто на весь экран
    /// и включён режим полоски (переключатель в Настройках или правый клик по острову). Иначе остров остаётся обычной чёлкой.
    /// На время важных уведомлений (таймер, события, входящие уведомления) остров выходит из полоски: их надо заметить.
    pub(crate) fn stripped(&self) -> bool {
        (self.cfg.always_strip || (self.covered && self.cfg.strip_over_maximized))
            && !self.live.emerges_from_strip()
            && self.drop_msg.is_none()
    }

    /// Правый клик по раскрытому острову включает/выключает режим полоски; действует с момента,
    /// когда мышь уйдёт с острова и он свернётся. Выбор сохраняется в `config.toml`.
    pub(crate) unsafe fn toggle_strip_mode(&mut self) -> bool {
        if !self.expanded || !self.cursor_inside() {
            return false;
        }
        self.cfg.strip_over_maximized = !self.cfg.strip_over_maximized;
        self.save_pending = true;
        self.tabs.apply_config(&self.cfg);
        self.retarget();
        true
    }

    /// Форма свёрнутого острова: мини-плеер/уведомление показываются, только когда остров
    /// свёрнут, виден и ничем не закрыт.
    pub(crate) fn live_form(&self) -> live::Form {
        if self.expanded || self.hidden {
            live::Form::Idle
        } else if self.drop_msg.is_some() {
            // Тащат файл, ссылку или текст: остров, даже «полоска», показывает плашку.
            live::Form::Drop
        } else if self.stripped() {
            live::Form::Idle
        } else {
            self.live.form()
        }
    }

    /// Показывает уведомление в свёрнутой форме. `true` — нужен кадр.
    pub(crate) unsafe fn show_toast(&mut self, t: live::Toast) -> bool {
        // Важные уведомления (таймер, события, входящие) выезжают и из полоски; громкость/яркость/заряд — нет.
        let strip_blocks = self.stripped() && !t.emerges_from_strip();
        let popup_blocks = t.is_popup_notif() && !self.cfg.popup_notifications;
        // В игре (остров спрятан) приходит только звук.
        if !self.cfg.live_toasts || popup_blocks || self.expanded || strip_blocks || self.hidden || self.gfx.is_none() {
            return false;
        }
        self.before_toast(t);
        self.live.show(t);
        SetTimer(Some(self.hwnd), TOAST_TIMER, t.lifetime().as_millis() as u32, None);
        if t.steals_focus() {
            // Клавиатура — на остров, чтобы закрыть уведомление о таймере по Esc; sync_focus запомнит прежнее окно.
            self.ui.focus = Some(NOTICE_FOCUS);
        }
        self.retarget();
        true
    }

    /// Показывает входящее системное уведомление как плавающую капсулу-островок (если разрешено).
    pub(crate) unsafe fn show_notice_toast(&mut self, p: crate::tabs::notifications::PopupNotice) -> bool {
        if !self.cfg.live_toasts || !self.cfg.popup_notifications || self.expanded || self.hidden || self.gfx.is_none() {
            return false;
        }
        self.before_toast(live::Toast::Notice);
        self.live.show_notice(p);
        SetTimer(Some(self.hwnd), TOAST_TIMER, live::Toast::Notice.lifetime().as_millis() as u32, None);
        self.retarget();
        true
    }

    /// Закрывает уведомление и возвращает остров в прежнее состояние. Фокус ввода, если он был
    /// у острова ради уведомления, уходит прежнему окну. `true` — что-то изменилось.
    pub(crate) unsafe fn dismiss_toast(&mut self) -> bool {
        self.discard_shot_file();
        let _ = KillTimer(Some(self.hwnd), TOAST_TIMER);
        self.notice_pressed = false;
        let was = self.live.clear_toast();
        if self.ui.focus == Some(NOTICE_FOCUS) {
            self.ui.blur();
        }
        self.retarget();
        self.sync_focus();
        self.trim_pending = true;
        was
    }

    /// Центр острова по горизонтали и прямоугольник его уведомления (логические пиксели).
    pub(crate) fn toast_rect(&self) -> ui::Rect {
        let collapsed = self.collapsed();
        let ts = self.toast_size();
        let fw = ts.0.max(collapsed.0);
        let y = if self.live.display_toast().is_some_and(|t| t.is_capsule()) {
            live::CAPSULE_TOP_Y
        } else {
            0.0
        };
        ui::Rect::new(self.win_w as f32 / self.scale / 2.0 - fw / 2.0, y, fw, ts.1.max(collapsed.1))
    }

    /// Клик (в пикселях окна) попал в × уведомления о таймере.
    pub(crate) fn hits_toast_close(&self, px: i32, py: i32) -> bool {
        if !self.live.alert() || self.expanded {
            return false;
        }
        let x = live::Live::close_rect(self.toast_rect());
        let (px, py) = (px as f32 / self.scale, py as f32 / self.scale);
        px >= x.x - 4.0 && px < x.right() + 4.0 && py >= x.y - 4.0 && py < x.bottom() + 4.0
    }

    /// Клик (в пикселях окна) попал во всплывающее системное уведомление (`Toast::Notice`).
    pub(crate) fn hits_toast_notice(&self, px: i32, py: i32) -> bool {
        if !self.live.is_notice() || self.expanded {
            return false;
        }
        let (lx, ly) = (px as f32 / self.scale, py as f32 / self.scale);
        self.toast_rect().contains((lx, ly))
    }

    /// Курсор сейчас находится над прямоугольником активного тоста.
    pub(crate) unsafe fn cursor_in_toast(&self) -> bool {
        let mut p = POINT::default();
        if GetCursorPos(&mut p).is_err() {
            return false;
        }
        let (lx, ly) = ((p.x - self.win_x) as f32 / self.scale, (p.y - self.win_y) as f32 / self.scale);
        self.toast_rect().contains((lx, ly))
    }

    /// Открывает приложение, отправившее всплывающее уведомление, и закрывает тост.
    pub(crate) unsafe fn activate_toast_notice(&mut self) -> bool {
        let Some(notice) = self.live.notice().cloned() else {
            return false;
        };
        self.hover_suppress_until = Some(Instant::now() + std::time::Duration::from_millis(800));
        self.dismiss_toast();
        if !notice.is_calendar && sys::open_notification_app(&notice.app_id, &notice.app_name) {
            self.tabs.mark_notif_read(&notice.key, notice.win_id);
        }
        true
    }

    /// Сворачивает остров после явного действия (копирование, открытие, Esc, повторная горячая клавиша)
    /// и кратко подавляет раскрытие по наведению, чтобы курсор над свёрнутой плашкой не открыл её заново.
    pub(crate) unsafe fn collapse_after_action(&mut self) {
        self.hover_suppress_until = Some(Instant::now() + std::time::Duration::from_millis(600));
        self.disarm_leave();
        self.set_expanded(false);
    }

    pub(crate) unsafe fn set_expanded(&mut self, expanded: bool) {
        // Раскрытый остров должен принимать клики, а пипетка их съедает: выбор цвета отменяется.
        if expanded && crate::tools::picker_active() {
            self.stop_picker_hooks();
        }
        if expanded && !self.expanded {
            self.capture_prev_fg();
            self.ensure_topmost(true);
            self.ui.reset_marquees();
        }
        self.expanded = expanded;
        self.leave_hold = None;
        if expanded {
            self.dismiss_toast();
            if !self.settings_open
                && !self.notifications_open
                && matches!(self.normal_id(), tabs::CLIPBOARD | tabs::APPS)
            {
                self.ui.focus = Some(tabs::id(self.normal_id(), 0));
            }
        }
        if expanded && self.cfg.system_colors {
            // Подстраховка на случай, если уведомление об смене системных цветов не пришло.
            self.apply_theme();
        }
        if expanded {
            // Остров берёт фокус клавиатуры сам, как Пункт управления Windows 11: иначе Tab/Enter
            // не на что было бы послать (NOACTIVATE-окно без фокуса их просто не получает).
            self.sync_focus();
        }
        if !expanded {
            self.cursor_entered = false;
            self.shot_keep_until = None;
            crate::state::flush();
            self.trim_pending = true;
            // После сворачивания карточка снова показывает то, что реально играет.
            crate::bg::reset_card_session();
            self.ui.sticky_focus = None;
            self.ui.blur();
            self.sync_focus();
            self.ui.down = false;
            // Настройки и уведомления — временные виды: после сворачивания остров открывается на вкладке.
            let _ = KillTimer(Some(self.hwnd), NOTIF_MENU_TIMER);
            if self.settings_open || self.notifications_open {
                self.settings_open = false;
                self.notifications_open = false;
                self.tab_prev = None;
                self.tab_t.snap();
            }
        }
        self.retarget();
        if expanded {
            self.cursor_entered = self.cursor_inside();
        }
        self.open.target = if expanded { 1.0 } else { 0.0 };
    }

    // ---------- Мониторы ----------

    /// Ставит остров по центру верхнего края монитора `mon`. Если у монитора другой DPI,
    /// пересоздаёт буфер и шрифт. `snap` — перейти к целевой форме без анимации.
    pub(crate) unsafe fn apply_monitor(&mut self, mon: HMONITOR, snap: bool) {
        let mut mi = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
        if !GetMonitorInfoW(mon, &mut mi).as_bool() {
            return;
        }
        let rc = mi.rcMonitor;
        let scale = monitor_scale(mon);
        let cw = (WIN_LOGICAL.0 * scale).ceil() as i32;
        let ch = (WIN_LOGICAL.1 * scale).ceil() as i32;

        let mut resized = false;
        if (scale - self.scale).abs() > 0.001 || cw != self.win_w || ch != self.win_h {
            self.scale = scale;
            self.win_w = cw;
            self.win_h = ch;
            if let Some(g) = &mut self.gfx {
                if let Err(e) = g.resize(cw, ch, scale, &self.dwrite) {
                    log::error(&format!("не удалось изменить размер буфера: {e}"));
                    self.lose_gfx();
                }
            }
            match measure_tabs(&self.dwrite, scale, &self.cfg) {
                Ok(w) => self.tab_widths = w,
                Err(e) => log::error(&format!("не удалось измерить вкладки: {e}")),
            }
            resized = true;
        }

        self.mon = mon;
        self.win_x = rc.left + ((rc.right - rc.left) - cw) / 2;
        self.win_y = rc.top;
        self.rgn = (-1, -1, -1, -1);
        self.rgn_drop = None;
        self.place_window(false);
        if resized || snap {
            self.retarget();
            self.body.snap();
        }
        self.apply_region();
    }

    /// Остров переезжает на другой монитор свёрнутым, дальше раскрывается обычным образом.
    pub(crate) unsafe fn move_to(&mut self, mon: HMONITOR) {
        self.disarm_leave();
        self.expanded = false;
        self.cursor_entered = false;
        self.open.target = 0.0;
        self.open.snap();
        self.apply_monitor(mon, true);
        self.refresh_environment();
        self.rebuild_hot();
    }

    /// Пересоздаёт горячие зоны: по одной на каждый монитор, кроме того, где остров.
    pub(crate) unsafe fn rebuild_hot(&mut self) {
        for z in self.hot.drain(..) {
            let _ = DestroyWindow(z.hwnd);
        }
        let mut list: Vec<(HMONITOR, RECT)> = Vec::new();
        let _ = EnumDisplayMonitors(None, None, Some(enum_monitor), LPARAM(&mut list as *mut _ as isize));
        for (mon, rc) in list {
            if mon == self.mon {
                continue;
            }
            let zw = (self.collapsed().0 * monitor_scale(mon)).ceil() as i32;
            let x = rc.left + ((rc.right - rc.left) - zw) / 2;
            let created = CreateWindowExW(
                WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
                w!("IslandHotZone"),
                w!(""),
                WS_POPUP,
                x,
                rc.top,
                zw,
                HOT_H,
                None,
                None,
                Some(self.hinst),
                None,
            );
            match created {
                Ok(hwnd) => {
                    // Альфа 1/255: окно невидимо, но в отличие от полностью прозрачного получает мышь.
                    let _ = SetLayeredWindowAttributes(hwnd, Default::default(), 1, LWA_ALPHA);
                    if !self.hidden {
                        let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
                    }
                    self.hot.push(HotZone { hwnd, mon });
                }
                Err(e) => log::error(&format!("не удалось создать горячую зону: {e}")),
            }
        }
    }

    pub(crate) unsafe fn on_hot(&mut self, hwnd: isize) -> bool {
        if self.hidden {
            return false;
        }
        let Some(mon) = self.hot.iter().find(|z| z.hwnd.0 as isize == hwnd).map(|z| z.mon) else {
            return false;
        };
        self.move_to(mon);
        self.set_expanded(true);
        self.check_hover();
        true
    }

    /// Мониторы, разрешение или DPI изменились.
    pub(crate) unsafe fn reconfigure(&mut self) -> bool {
        let mut mi = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
        let mon = if GetMonitorInfoW(self.mon, &mut mi).as_bool() {
            self.mon
        } else {
            // Монитор, на котором был остров, отключили.
            MonitorFromPoint(POINT::default(), MONITOR_DEFAULTTOPRIMARY)
        };
        self.apply_monitor(mon, false);
        self.rebuild_hot();
        true
    }

    // ---------- Область острова: регион окна, наведение, окружение ----------

    pub(crate) fn timer_drop_font_size(&self) -> f32 {
        live::timer_drop_box(self.collapsed().1, 0.0).2
    }

    pub(crate) fn timer_drop_text_w(&self, label: &str, font_size: f32) -> f32 {
        if let Some(g) = &self.gfx {
            // SAFETY: DirectWrite-фабрика и шрифты живут в `Gfx` в том же потоке UI.
            unsafe {
                let fmt = g.fonts.display(font_size, ui::weight::EMPHASIZED, ui::Align::Center);
                if let Some(l) = g.fonts.layout(label, &fmt, 200.0, 40.0) {
                    let mut m = windows::Win32::Graphics::DirectWrite::DWRITE_TEXT_METRICS::default();
                    if l.GetMetrics(&mut m).is_ok() {
                        return m.widthIncludingTrailingWhitespace.ceil();
                    }
                }
            }
        }
        live::approx_timer_text_w(label, font_size)
    }

    /// Логический прямоугольник отдельной капли таймера (с текущим сдвигом и деформацией) и её кадр.
    pub(crate) fn timer_drop_geom(&self) -> Option<(ui::Rect, live::TimerDropFrame)> {
        let frame = self.live.timer_drop_frame()?;
        let anchor = self.live.timer_drop_anchor()?;
        let fs = self.timer_drop_font_size();
        let tw = self.timer_drop_text_w(self.live.timer_drop_label(), fs);
        let (drop_w, drop_h, _) = live::timer_drop_box(self.collapsed().1, tw);
        let r = live::timer_drop_rect(anchor, drop_w, drop_h, frame.pos, frame.sx, frame.sy);
        Some((r, frame))
    }

    /// Прямоугольник клика/региона для капли таймера в физических пикселях окна.
    pub(crate) fn timer_drop_hit_rect_px(&self) -> Option<(i32, i32, i32, i32)> {
        let (r, _) = self.timer_drop_geom()?;
        let pad = 1.0;
        let s = self.scale;
        let l = ((r.x - pad) * s).floor().max(0.0) as i32;
        let t = ((r.y - pad) * s).floor().max(0.0) as i32;
        let rr = ((r.right() + pad) * s).ceil().min(self.win_w as f32) as i32;
        let b = ((r.bottom() + pad) * s).ceil().min(self.win_h as f32) as i32;
        (rr > l && b > t).then_some((l, t, rr, b))
    }

    /// Клик попал в отдельную каплю таймера (когда остров свёрнут).
    pub(crate) fn hits_timer_drop(&self, px: i32, py: i32) -> bool {
        if self.expanded || self.hidden || self.stripped() || !self.live.timer_drop_clickable() {
            return false;
        }
        self.timer_drop_hit_rect_px()
            .is_some_and(|(l, t, r, b)| px >= l && px < r && py >= t && py < b)
    }

    /// Курсор сейчас находится над отдельной каплей таймера (свёрнутое состояние).
    pub(crate) unsafe fn cursor_in_timer_drop(&self) -> bool {
        if self.expanded || self.hidden || self.stripped() || !self.live.timer_drop_clickable() {
            return false;
        }
        let mut p = POINT::default();
        if GetCursorPos(&mut p).is_err() {
            return false;
        }
        self.hits_timer_drop(p.x - self.win_x, p.y - self.win_y)
    }

    /// Прямоугольник основного тела острова (без отдельной капли таймера) в пикселях окна.
    pub(crate) fn notch_hit_rect(&self) -> (i32, i32, i32, i32) {
        let win_w = self.win_w as f32;
        let (tw, th) = self.target_size();
        let (cw, ch) = self.body_size();
        let (_, cur_y0, _, _, cur_ear, _, _) = self.body_geometry();
        let target_y0 = if !self.expanded && self.capsule.target > 0.5 {
            live::CAPSULE_TOP_Y * self.scale
        } else {
            0.0
        };
        let l = ((win_w - cw) / 2.0).min((win_w - tw) / 2.0);
        let r = ((win_w + cw) / 2.0).max((win_w + tw) / 2.0);
        let t = cur_y0.min(target_y0);
        let b = (cur_y0 + ch).max(target_y0 + th);
        // «Ушки» и боковые аудиоволны выходят за тело свёрнутой чёлки с обеих сторон.
        let wave_ears = if !self.expanded && !self.stripped() && !self.hidden && target_y0 == 0.0 && self.live.wave_alpha() > 0.004 {
            crate::render::WAVE_EDGE_REACH * self.scale
        } else {
            0.0
        };
        let base_ears = cur_ear.max(if target_y0 == 0.0 { EAR * self.scale } else { 0.0 });
        let left_ears = base_ears.max(wave_ears);
        // Когда справа вынесена капля таймера, правые волны гасятся, чтобы зазор между чёлкой
        // и каплей не перехватывал клики и не сливался с телом.
        let right_ears = if self.live.timer_drop_visible() {
            base_ears
        } else {
            left_ears
        };
        // Допуск нужен только раскрытому острову, чтобы край не «дрожал»; свёрнутый — без запаса.
        let slop = if self.expanded { HIT_SLOP * self.scale } else { 0.0 };
        (
            (l - left_ears - slop).floor().max(0.0) as i32,
            t.floor().max(0.0) as i32,
            (r + right_ears + slop).ceil().min(win_w) as i32,
            (b + slop).ceil().min(self.win_h as f32) as i32,
        )
    }

    /// Область, которую остров занимает или займёт к концу анимации: (left, top, right, bottom)
    /// в пикселях окна. Это и регион окна, и граница «мышь на острове».
    pub(crate) fn hit_rect(&self) -> (i32, i32, i32, i32) {
        let mut rect = self.notch_hit_rect();
        if !self.expanded {
            if let Some(dr) = self.timer_drop_hit_rect_px() {
                rect = (rect.0.min(dr.0), rect.1.min(dr.1), rect.2.max(dr.2), rect.3.max(dr.3));
            }
        }
        rect
    }

    /// Обрезает окно регионом по области острова: всё остальное окно не существует для мыши,
    /// и другие приложения получают клики/наведение как обычно. (`HTTRANSPARENT` пропускает
    /// мышь только окнам того же потока, поэтому для чужих процессов не работает.)
    pub(crate) unsafe fn apply_region(&mut self) {
        let mut rect = self.hit_rect();
        let body_moving = self.expanded || self.open.value > 0.005 || !self.body.settled() || !self.capsule.settled();
        // Регион меняется сразу, а кадр в swap chain и подложка блюра доходят до экрана на пару кадров
        // позже. Пока тело острова сжимается, берём объединение с последними кадрами: иначе регион обрезает
        // ещё большое тело прямоугольником, а подложка блюра торчит вокруг как отдельная плита.
        if self.animating() && body_moving {
            for &(l, t, r, b) in &self.rgn_hist {
                rect = (rect.0.min(l), rect.1.min(t), rect.2.max(r), rect.3.max(b));
            }
            self.rgn_hist.push(self.hit_rect());
            if self.rgn_hist.len() > RGN_TRAIL_FRAMES {
                self.rgn_hist.remove(0);
            }
        } else {
            self.rgn_hist.clear();
        }
        let notch = self.notch_hit_rect();
        let drop_rect = if !self.expanded && self.rgn_hist.is_empty() {
            self.timer_drop_hit_rect_px().filter(|dr| dr.0 > notch.2)
        } else {
            None
        };
        if rect == self.rgn && drop_rect == self.rgn_drop {
            return;
        }
        self.rgn = rect;
        self.rgn_drop = drop_rect;
        let rgn = if let Some(dr) = drop_rect {
            let base = CreateRectRgn(notch.0, notch.1, notch.2, notch.3);
            let drop = CreateRectRgn(dr.0, dr.1, dr.2, dr.3);
            let _ = windows::Win32::Graphics::Gdi::CombineRgn(
                Some(base),
                Some(base),
                Some(drop),
                windows::Win32::Graphics::Gdi::RGN_OR,
            );
            let _ = windows::Win32::Graphics::Gdi::DeleteObject(drop.into());
            base
        } else {
            CreateRectRgn(rect.0, rect.1, rect.2, rect.3)
        };
        // Система забирает регион себе; при отказе освобождаем дескриптор сами.
        if SetWindowRgn(self.hwnd, Some(rgn), false) == 0 {
            let _ = windows::Win32::Graphics::Gdi::DeleteObject(rgn.into());
        }
    }

    pub(crate) unsafe fn cursor_inside(&self) -> bool {
        let mut p = POINT::default();
        if GetCursorPos(&mut p).is_err() {
            return true;
        }
        let (x, y) = (p.x - self.win_x, p.y - self.win_y);
        if self.expanded {
            let (l, t, r, b) = self.hit_rect();
            return x >= l && x < r && y >= t && y < b;
        }
        let (l, t, r, b) = self.notch_hit_rect();
        let in_notch = x >= l && x < r && y >= t && y < b;
        let in_drop = self
            .timer_drop_hit_rect_px()
            .is_some_and(|(dl, dt, dr, db)| x >= dl && x < dr && y >= dt && y < db);
        in_notch || in_drop
    }

    pub(crate) unsafe fn arm_leave(&mut self) {
        if !self.leave_armed {
            SetTimer(Some(self.hwnd), LEAVE_TIMER, self.cfg.leave_delay_ms, None);
            self.leave_armed = true;
        }
    }

    pub(crate) unsafe fn disarm_leave(&mut self) {
        if self.leave_armed {
            let _ = KillTimer(Some(self.hwnd), LEAVE_TIMER);
            self.leave_armed = false;
        }
    }

    /// Удерживает раскрытый остров от автосворачивания по уходу курсора:
    /// активное перетаскивание виджета или файла наружу, запись горячей клавиши,
    /// открытие с клавиатуры до первого захода мыши на остров, либо ввод текста
    /// в обычное поле (не автофокусный поиск вкладки).
    pub(crate) fn holds_open(&self) -> bool {
        if self.ui.holds_pointer() || crate::dnd::is_self_drag() || self.tabs.recording_hotkey() {
            return true;
        }
        if !self.cursor_entered {
            return true;
        }
        // Черновик задачи сохраняется при сворачивании, поэтому поле задач не удерживает остров.
        if self.ui.focus == Some(tabs::today::todo_field_id()) {
            return false;
        }
        let auto_focus_id = match self.cur_id() {
            tabs::CLIPBOARD => Some(tabs::id(tabs::CLIPBOARD, 0)),
            tabs::APPS => Some(tabs::id(tabs::APPS, 0)),
            _ => None,
        };
        self.ui.has_active_field_input(auto_focus_id)
    }

    /// Раскрытый остров: курсор вне занимаемой области — запускаем отсчёт сворачивания,
    /// вернулся — отменяем. Вызывается и на каждом кадре, потому что область меняется
    /// (смена вкладки, анимация), а мышь при этом может стоять на месте.
    pub(crate) unsafe fn check_hover(&mut self) {
        if self.shot_keep_until.is_some_and(|t| Instant::now() < t) {
            self.disarm_leave();
            return;
        }
        if self.expanded && self.cursor_inside() {
            self.cursor_entered = true;
        }
        if let Some(held) = self.leave_hold {
            let mut p = POINT::default();
            let moved = GetCursorPos(&mut p).is_ok() && (p.x != held.x || p.y != held.y);
            if moved || self.cursor_inside() {
                self.leave_hold = None;
            } else {
                self.disarm_leave();
                return;
            }
        }
        // Перетаскивание ползунка и ввод текста в обычное поле не должны сворачивать остров.
        if self.expanded && !self.cursor_inside() && !self.holds_open() {
            self.arm_leave();
        } else {
            self.disarm_leave();
        }
        if !self.expanded {
            self.live.set_timer_drop_hover(self.cursor_in_timer_drop());
        }
    }

    /// Движение мыши: раскрывает остров; у раскрытого нужен кадр для hover-анимаций.
    pub(crate) unsafe fn on_move(&mut self) -> bool {
        if self.hidden {
            return false;
        }
        // Над отдельной каплей таймера остров не раскрывается по наведению:
        // нужно нажать по ней, чтобы открыть вкладку с таймером (кадр — на подсветку).
        if !self.expanded && self.cursor_in_timer_drop() {
            self.live.set_timer_drop_hover(true);
            return true;
        }
        // Над уведомлением (таймер, событие, всплывающее уведомление) остров не раскрывается:
        // нужно успеть нажать × или открыть приложение (кадр — на подсветку).
        if self.live.blocks_hover_expand() && !self.expanded {
            return true;
        }
        if !self.expanded && self.hover_suppress_until.is_some_and(|t| Instant::now() < t) {
            return false;
        }
        let was_collapsed = !self.expanded;
        if was_collapsed {
            self.set_expanded(true);
        }
        self.check_hover();
        true
    }

    pub(crate) unsafe fn on_leave_timer(&mut self) -> bool {
        self.disarm_leave();
        if self.shot_keep_until.is_some_and(|t| Instant::now() < t) {
            return false;
        }
        if self.expanded && self.cursor_inside() {
            self.cursor_entered = true;
            return false;
        }
        if self.expanded && self.leave_hold.is_none() && !self.cursor_inside() && !self.holds_open() {
            self.set_expanded(false);
            return true;
        }
        false
    }

    /// Что сейчас на экране: (окно развёрнуто на весь экран, активна настоящая полноэкранная игра).
    /// Развёрнутость определяется самым верхним реальным окном монитора острова, а не окном
    /// в фокусе: после сворачивания фокус может уйти на панель задач или рабочий стол,
    /// и по нему состояние не восстановить.
    /// Скрытие острова разрешено для эксклюзивных D3D-игр и игр в borderless fullscreen (QUNS_BUSY);
    /// обычные приложения и браузеры в F11 или развёрнутом виде остров не прячут.
    pub(crate) unsafe fn probe(&self) -> Option<(bool, bool)> {
        let quns = SHQueryUserNotificationState().ok().map(|s| s.0 as u32);
        let mon = if !self.mon.0.is_null() {
            self.mon
        } else {
            MonitorFromWindow(self.hwnd, MONITOR_DEFAULTTONEAREST)
        };
        let mut mi = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
        if !GetMonitorInfoW(mon, &mut mi).as_bool() {
            return Some((false, false));
        }

        let mut game = false;
        let fg = GetForegroundWindow();
        if !fg.0.is_null() && IsWindow(Some(fg)).as_bool() && IsWindowVisible(fg).as_bool() && !IsIconic(fg).as_bool() {
            let mut cloaked = 0u32;
            let _ = DwmGetWindowAttribute(
                fg,
                DWMWA_CLOAKED,
                &mut cloaked as *mut u32 as *mut std::ffi::c_void,
                size_of::<u32>() as u32,
            );
            if cloaked == 0 && fg != self.hwnd && fg != self.glass_wnd {
                let fg_mon = MonitorFromWindow(fg, MONITOR_DEFAULTTONEAREST);
                let fg_on_island_mon = fg_mon == mon;
                let mut rc = RECT::default();
                let has_rc = GetWindowRect(fg, &mut rc).is_ok();
                let m = mi.rcMonitor;
                let covers = has_rc && rc.left <= m.left && rc.top <= m.top && rc.right >= m.right && rc.bottom >= m.bottom;
                let zoomed = IsZoomed(fg).as_bool();
                let style = GetWindowLongW(fg, GWL_STYLE) as u32;
                let has_caption = (style & WS_CAPTION.0) == WS_CAPTION.0;
                let mut buf = [0u16; 64];
                let n = GetClassNameW(fg, &mut buf).max(0) as usize;
                let class_name = String::from_utf16_lossy(&buf[..n]);
                game = is_fullscreen_game(quns, fg_on_island_mon, covers, zoomed, has_caption, &class_name);
            }
        }

        let mut ctx = ScanCtx { own: self.hwnd, mon: mi.rcMonitor, covered: false };
        // EnumWindows идёт сверху вниз по Z-порядку; колбэк останавливает перебор на первом подходящем окне.
        let _ = EnumWindows(Some(scan_window), LPARAM(&mut ctx as *mut _ as isize));
        Some((ctx.covered, game))
    }

    /// Нажата клавиша скриншота: раскрытый остров остаётся видимым (и удерживается на экране
    /// на время выделения области), а свёрнутый прячется, если включено в настройках.
    pub(crate) unsafe fn on_shot(&mut self) -> bool {
        if self.hidden {
            return false;
        }
        if self.expanded {
            self.disarm_leave();
            self.shot_keep_until = Some(Instant::now() + std::time::Duration::from_millis(SHOT_HIDE_MS));
            return false;
        }
        if should_hide_on_screenshot(self.cfg.hide_on_screenshot, self.expanded, self.hidden) {
            self.hide_for_shot();
        }
        false
    }

    /// Скриншот: свёрнутый остров скрывается вместе с подложкой, чтобы не попасть в кадр
    /// и не перекрыть окно выбора области. Через `SHOT_HIDE_MS` он вернётся (`restore_after_shot`).
    pub(crate) unsafe fn hide_for_shot(&mut self) {
        if self.hidden {
            return;
        }
        self.disarm_leave();
        self.set_expanded(false);
        self.body.snap();
        self.shot_until = Some(Instant::now() + std::time::Duration::from_millis(SHOT_HIDE_MS));
        self.hide_glass();
        let _ = ShowWindow(self.hwnd, SW_HIDE);
        for z in &self.hot {
            let _ = ShowWindow(z.hwnd, SW_HIDE);
        }
    }

    /// Возвращает остров после скриншота, когда время вышло.
    unsafe fn restore_after_shot(&mut self) -> bool {
        match self.shot_until {
            Some(t) if Instant::now() >= t => {
                // Пока открыта область выбора Ножниц, остров остаётся скрытым; вернётся сразу после съёмки.
                if FindWindowW(w!("SnipOverlayRootWindow"), PCWSTR::null()).is_ok() {
                    self.shot_until = Some(Instant::now() + std::time::Duration::from_millis(300));
                    return false;
                }
                self.shot_until = None;
                if !self.hidden {
                    let _ = ShowWindow(self.hwnd, SW_SHOWNOACTIVATE);
                    for z in &self.hot {
                        let _ = ShowWindow(z.hwnd, SW_SHOWNOACTIVATE);
                    }
                    self.place_window(true);
                    self.ensure_topmost(true);
                }
                true
            }
            _ => false,
        }
    }

    /// Возвращает `true`, если нужно перерисовать.
    pub(crate) unsafe fn refresh_environment(&mut self) -> bool {
        if let Some(t) = self.shot_keep_until {
            if Instant::now() >= t {
                if FindWindowW(w!("SnipOverlayRootWindow"), PCWSTR::null()).is_ok() {
                    self.shot_keep_until = Some(Instant::now() + std::time::Duration::from_millis(300));
                } else {
                    self.shot_keep_until = None;
                }
            }
        }
        if self.shot_until.is_some() {
            return self.restore_after_shot();
        }
        let Some((covered, game)) = self.probe() else {
            return false;
        };
        let mut changed = false;
        if self.ext_drag && !self.drag_over {
            let down = GetAsyncKeyState(VK_LBUTTON.0 as i32) < 0 || GetAsyncKeyState(VK_RBUTTON.0 as i32) < 0;
            if !down {
                changed |= self.on_ext_drag(false);
            }
        }
        // У яркости нет системного события, как у громкости: встроенную панель читаем на каждом опросе.
        if !self.hidden {
            if let Some(level) = crate::bright::get_panel() {
                if self.live.brightness_changed(level) {
                    changed |= self.show_toast(live::Toast::Brightness { level });
                }
            }
        }
        // Раскладка клавиатуры окна в фокусе: событий об её смене нет, проверяем вместе с окружением.
        // Опрашиваем, когда остров свёрнут, не полоска, не скрыт игрой и показ лица разрешён.
        if self.face.uses_layout()
            && should_poll_lang(self.expanded, self.hidden, self.stripped(), self.cfg.idle_face)
            && self.face.poll_lang()
        {
            self.trigger_peek();
            changed = true;
        }
        if game != self.hidden {
            self.hidden = game;
            self.retarget();
            let show = if game { SW_HIDE } else { SW_SHOWNOACTIVATE };
            if game {
                self.disarm_leave();
                self.set_expanded(false);
                self.hide_glass();
            }
            let _ = ShowWindow(self.hwnd, show);
            for z in &self.hot {
                let _ = ShowWindow(z.hwnd, show);
            }
            if !game {
                self.place_window(true);
            }
            changed = true;
        }
        let covered_changed = covered != self.covered;
        if covered_changed {
            self.covered = covered;
            self.retarget();
            changed = true;
        }

        // Переутверждаем HWND_TOPMOST при смене разворота или потере Z-порядка/стиля.
        self.ensure_topmost(covered_changed);

        // Если остров был развёрнут, но курсор уже вне его (например, после перетаскивания окна),
        // запускаем задержку сворачивания.
        self.check_hover();

        changed
    }

    // ---------- Сон, блокировка, потеря устройства ----------

    /// Остров не нужен на экране блокировки: сворачиваем, чтобы после входа не висел раскрытым.
    /// Подписка на состояние дисплея и энергосбережения (Energy Saver влияет на прозрачность DWM).
    pub(crate) unsafe fn watch_display_power(&self) {
        let h = windows::Win32::Foundation::HANDLE(self.hwnd.0);
        if let Err(e) = RegisterPowerSettingNotification(h, &GUID_CONSOLE_DISPLAY_STATE, DEVICE_NOTIFY_WINDOW_HANDLE) {
            log::error(&format!("не удалось подписаться на состояние экрана: {e}"));
        }
        if let Err(e) = RegisterPowerSettingNotification(h, &windows::Win32::System::SystemServices::GUID_POWER_SAVING_STATUS, DEVICE_NOTIFY_WINDOW_HANDLE) {
            log::error(&format!("не удалось подписаться на энергосбережение: {e}"));
        }
    }

    /// Показывает напоминание о событии календаря, если оно наступило, а экран включён и сессия
    /// не заблокирована. Звук играет и когда остров спрятан из-за игры. `true` — нужен кадр.
    pub(crate) unsafe fn show_event_notice(&mut self) -> bool {
        let Some((n, popup)) = self.tabs.take_event_notice(!self.locked && !self.screen_off) else { return false };
        if !popup || !self.cfg.live_toasts || !self.cfg.popup_notifications || self.expanded || self.hidden || self.gfx.is_none() {
            return false;
        }
        self.before_toast(live::Toast::Event);
        self.live.show_event(n.title, n.tag);
        self.show_toast(live::Toast::Event)
    }

    pub(crate) unsafe fn on_lock(&mut self) -> bool {
        self.disarm_leave();
        if self.expanded {
            self.set_expanded(false);
            return true;
        }
        false
    }

    /// Пробуждение или разблокировка: графика могла умереть, окружение — измениться.
    pub(crate) unsafe fn on_resume(&mut self) -> bool {
        crate::bg::send(crate::bg::Cmd::Refresh);
        let mut changed = self.refresh_environment();
        changed |= self.check_sys_colors();
        if self.gfx.as_ref().is_some_and(|g| g.removed()) {
            log::error("устройство D3D потеряно после сна/блокировки, пересоздаю");
            self.gfx = None;
            self.ui.reset_gfx();
            changed |= self.try_recover();
        }
        changed | self.reconfigure()
    }

    /// Графика недоступна: ждём и пробуем создать заново.
    pub(crate) unsafe fn lose_gfx(&mut self) {
        self.gfx = None;
        self.ui.reset_gfx();
        SetTimer(Some(self.hwnd), RECOVER_TIMER, RECOVER_MS, None);
    }

    pub(crate) unsafe fn try_recover(&mut self) -> bool {
        let _ = KillTimer(Some(self.hwnd), RECOVER_TIMER);
        // Старый Gfx должен быть уничтожен до создания нового: у окна одна цель DComp.
        self.gfx = None;
        let result = Gfx::new(self.hwnd, self.win_w, self.win_h, self.scale, &self.dwrite)
            .and_then(|g| measure_tabs(&self.dwrite, self.scale, &self.cfg).map(|t| (g, t)));
        match result {
            Ok((g, tabs)) => {
                self.gfx = Some(g);
                self.tab_widths = tabs;
                self.rgn = (-1, -1, -1, -1);
                let _ = self.refresh_glass();
                let _ = self.check_sys_colors();
                log::info("графика восстановлена");
                true
            }
            Err(e) => {
                log::error(&format!("не удалось восстановить графику: {e}"));
                SetTimer(Some(self.hwnd), RECOVER_TIMER, RECOVER_MS * 2, None);
                false
            }
        }
    }

    // ---------- Трей ----------

    pub(crate) unsafe fn tray_menu(&mut self) -> bool {
        let Ok(menu) = CreatePopupMenu() else { return false };
        let autostart = sys::autostart_enabled();
        let item = |id: usize, flags: MENU_ITEM_FLAGS, text: &str| {
            let wide = sys::wz(&crate::i18n::tr(text));
            let _ = AppendMenuW(menu, flags, id, PCWSTR(wide.as_ptr()));
        };
        item(CMD_SETTINGS, MF_STRING, "Открыть config.toml");
        item(CMD_RELOAD, MF_STRING, "Перечитать конфиг");
        item(CMD_AUTOSTART, if autostart { MF_STRING | MF_CHECKED } else { MF_STRING }, "Автозапуск");
        let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());
        item(CMD_PICKER, MF_STRING, "Пипетка цвета");
        let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());
        item(CMD_EXIT, MF_STRING, "Выход");

        let mut p = POINT::default();
        let _ = GetCursorPos(&mut p);
        // Без этого меню не закроется по клику вне его.
        let _ = SetForegroundWindow(self.hwnd);
        let cmd = TrackPopupMenu(menu, TPM_RETURNCMD | TPM_RIGHTBUTTON | TPM_BOTTOMALIGN, p.x, p.y, Some(0), self.hwnd, None);
        let _ = PostMessageW(Some(self.hwnd), WM_NULL, WPARAM(0), LPARAM(0));
        let _ = DestroyMenu(menu);

        match cmd.0 as usize {
            CMD_SETTINGS => {
                let path = sys::wz(&format!("\"{}\"", config::path().display()));
                ShellExecuteW(None, w!("open"), w!("notepad.exe"), PCWSTR(path.as_ptr()), PCWSTR::null(), SW_SHOWNORMAL);
                false
            }
            CMD_RELOAD => {
                self.apply_config(config::load());
                log::info("конфиг перечитан");
                true
            }
            CMD_AUTOSTART => {
                if !sys::set_autostart(!autostart) {
                    log::error("не удалось изменить автозапуск");
                }
                false
            }
            CMD_EXIT => {
                PostQuitMessage(0);
                false
            }
            // Меню ещё закрывается: пипетка включится следующим сообщением, когда фокус вернётся.
            CMD_PICKER => {
                crate::tools::request_picker();
                false
            }
            _ => false,
        }
    }

    pub(crate) unsafe fn add_tray(&self) {
        if let Some(icon) = self.icon {
            if !sys::tray_add(self.hwnd, icon, WM_TRAY) {
                log::error("не удалось добавить значок в трей");
            }
        }
    }

    /// (Пере)регистрирует глобальные горячие клавиши из конфига: Apps и «Быстрый доступ».
    pub(crate) unsafe fn register_hotkey(&mut self) {
        let _ = UnregisterHotKey(Some(self.hwnd), HOTKEY_ID);
        let _ = UnregisterHotKey(Some(self.hwnd), QUICK_HOTKEY_ID);
        let _ = UnregisterHotKey(Some(self.hwnd), crate::tools::PICKER_HOTKEY_ID);
        let apps = self.cfg.hotkey.clone();
        let quick = self.cfg.quick_hotkey.clone();
        self.register_hotkey_id(HOTKEY_ID, &apps);
        // Одно сочетание на два действия не занять: побеждает Apps.
        if !quick.eq_ignore_ascii_case(&apps) {
            self.register_hotkey_id(QUICK_HOTKEY_ID, &quick);
        }
        let picker = self.cfg.picker_hotkey.clone();
        if !picker.eq_ignore_ascii_case(&apps) && !picker.eq_ignore_ascii_case(&quick) {
            self.register_hotkey_id(crate::tools::PICKER_HOTKEY_ID, &picker);
        }
    }

    /// Занимает сочетание `text` («ctrl+alt+space») под номером `id`. Пустое — ничего не делает.
    /// `false` — не занято (неверная запись или оно у другой программы).
    pub(crate) unsafe fn register_hotkey_id(&mut self, id: i32, text: &str) -> bool {
        if text.is_empty() {
            return false;
        }
        let Some((mods, vk)) = config::parse_hotkey(text) else { return false };
        match RegisterHotKey(Some(self.hwnd), id, HOT_KEY_MODIFIERS(mods) | MOD_NOREPEAT, vk) {
            Ok(()) => true,
            Err(e) => {
                log::error(&format!("не удалось занять горячую клавишу «{text}»: {e}"));
                false
            }
        }
    }
}

/// Проверяет, принадлежит ли класс окна известным не-игровым приложениям
/// (браузеры, системные окна, офисные программы, медиаплееры).
pub(crate) fn is_known_non_game_class(class: &str) -> bool {
    if class.starts_with("Qt") {
        return true;
    }
    matches!(
        class,
        // Chromium / Electron (Chrome, Edge, Brave, Opera, Vivaldi, VS Code, Discord, Slack, Spotify и др.)
        "Chrome_WidgetWin_1"
        | "Chrome_WidgetWin_0"
        // Mozilla Firefox, Thunderbird
        | "MozillaWindowClass"
        // Проводник Windows и системные окна
        | "CabinetWClass"
        | "ExploreWClass"
        | "Progman"
        | "WorkerW"
        | "Shell_TrayWnd"
        | "Shell_SecondaryTrayWnd"
        // UWP-приложения
        | "ApplicationFrameWindow"
        | "Windows.UI.Core.CoreWindow"
        // PowerPoint и презентации
        | "screenClass"
        | "PP12FrameClass"
        | "PPTFrameClass"
        // Медиаплееры
        | "mpv"
        | "vlc"
        | "MediaPlayerClassicW"
        | "PotPlayer"
        | "PotPlayer64"
        // Терминалы
        | "CASCADIA_HOSTING_WINDOW_CLASS"
        | "ConsoleWindowClass"
        // Системные оверлеи переключения задач (Alt-Tab / Task View)
        | "XamlExplorerHostIslandWindow"
        | "MultitaskingViewFrame"
        | "TaskSwitcherWnd"
        | "ForegroundStaging"
    )
}

/// Чистая логика определения полноэкранной игры: проверяет, нужно ли скрывать остров (`SW_HIDE`).
///
/// Остров скрывается при эксклюзивном Direct3D полноэкранном режиме (`QUNS_RUNNING_D3D_FULL_SCREEN = 3`)
/// и в borderless fullscreen (`QUNS_BUSY = 2`) для настоящего игрового окна на том же мониторе.
/// Обычные приложения, развёрнутые на весь экран, браузеры в F11, плееры и презентации остров не скрывают.
pub(crate) fn is_fullscreen_game(
    quns_state: Option<u32>,
    fg_on_island_monitor: bool,
    fg_covers_monitor: bool,
    fg_is_zoomed: bool,
    fg_has_caption: bool,
    fg_class: &str,
) -> bool {
    // Скрываемся при эксклюзивном Direct3D полноэкранном режиме (QUNS_RUNNING_D3D_FULL_SCREEN = 3)
    // и при полноэкранном режиме без рамок — borderless fullscreen (QUNS_BUSY = 2).
    // Состояния вроде QUNS_PRESENTATION_MODE (4), QUNS_ACCEPTS_NOTIFICATIONS (5)
    // не являются игрой и не должны прятать остров.
    const QUNS_BUSY: u32 = 2;
    const QUNS_D3D_FULL_SCREEN: u32 = 3;
    if !matches!(quns_state, Some(QUNS_BUSY) | Some(QUNS_D3D_FULL_SCREEN)) {
        return false;
    }

    // Окно должно быть на том же мониторе, где расположен остров.
    if !fg_on_island_monitor {
        return false;
    }

    // Окно должно полностью закрывать монитор острова.
    if !fg_covers_monitor {
        return false;
    }

    // Обычные развёрнутые окна со стилем WS_MAXIMIZE (IsZoomed) — это приложения, а не эксклюзивные игры.
    if fg_is_zoomed {
        return false;
    }

    // Окна со стандартным заголовком (WS_CAPTION) не являются эксклюзивными играми на весь экран.
    if fg_has_caption {
        return false;
    }

    // Браузеры в полноэкранном режиме (F11/видео), системный интерфейс, плееры и презентации не прячут остров.
    if is_known_non_game_class(fg_class) {
        return false;
    }

    true
}

/// Нужно ли опрашивать раскладку клавиатуры окна в фокусе:
/// только когда остров свёрнут, не скрыт полноэкранной игрой, не является полоской
/// и показ лица включён в настройках.
#[inline]
pub(crate) fn should_poll_lang(expanded: bool, hidden: bool, stripped: bool, idle_face: bool) -> bool {
    !expanded && !hidden && !stripped && idle_face
}

/// Определяет, нужно ли прятать остров при нажатии PrtSc / Win+Shift+S.
/// Параметр `hide_on_screenshot` действует только на свёрнутый остров; раскрытый всегда попадает в снимок.
#[inline]
pub(crate) fn should_hide_on_screenshot(hide_cfg: bool, expanded: bool, hidden: bool) -> bool {
    hide_cfg && !expanded && !hidden
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn poll_lang_gated_by_idle_face() {
        // При idle_face = false опрос раскладки заблокирован (не тратит CPU)
        assert!(!should_poll_lang(false, false, false, false));

        // Если idle_face включён, опрос разрешён на свёрнутом острове (не полоска)
        assert!(should_poll_lang(false, false, false, true));

        // В режиме полоски (stripped == true) опрос всегда запрещён
        assert!(!should_poll_lang(false, false, true, true));
        assert!(!should_poll_lang(false, false, true, false));

        // На развёрнутом или скрытом игрой острове опрос всегда запрещён
        assert!(!should_poll_lang(true, false, false, true));
        assert!(!should_poll_lang(false, true, false, true));
        assert!(!should_poll_lang(true, true, false, true));
        assert!(!should_poll_lang(true, true, true, true));
    }

    #[test]
    fn quns_non_game_states_do_not_hide_island() {
        // Состояния вроде презентаций и обычного рабочего стола не должны скрывать остров.
        for state in [None, Some(1), Some(4), Some(5), Some(6), Some(7)] {
            assert!(
                !is_fullscreen_game(state, true, true, false, false, "UnrealWindow"),
                "state {state:?} should not hide island"
            );
        }
    }

    #[test]
    fn borderless_fullscreen_game_hides_island() {
        const QUNS_BUSY: Option<u32> = Some(2);
        assert!(is_fullscreen_game(QUNS_BUSY, true, true, false, false, "UnrealWindow"));
        assert!(!is_fullscreen_game(QUNS_BUSY, true, true, false, false, "Chrome_WidgetWin_1"));
        assert!(!is_fullscreen_game(QUNS_BUSY, true, true, true, false, "UnrealWindow"));
        assert!(!is_fullscreen_game(QUNS_BUSY, true, true, false, true, "UnrealWindow"));
    }

    #[test]
    fn browsers_in_f11_do_not_hide_island() {
        const QUNS_D3D: Option<u32> = Some(3);
        // Браузеры на базе Chromium / Electron (Chrome, Edge, Brave, VS Code и т.д.)
        assert!(!is_fullscreen_game(QUNS_D3D, true, true, false, false, "Chrome_WidgetWin_1"));
        assert!(!is_fullscreen_game(QUNS_D3D, true, true, false, false, "Chrome_WidgetWin_0"));
        // Mozilla Firefox
        assert!(!is_fullscreen_game(QUNS_D3D, true, true, false, false, "MozillaWindowClass"));
    }

    #[test]
    fn maximized_apps_do_not_hide_island() {
        const QUNS_D3D: Option<u32> = Some(3);
        // Если окно развёрнуто через IsZoomed, это обычное приложение, а не эксклюзивная игра.
        assert!(!is_fullscreen_game(QUNS_D3D, true, true, true, false, "SomeAppWindow"));
        // Окно со стандартным заголовком (WS_CAPTION) также не скрывает остров.
        assert!(!is_fullscreen_game(QUNS_D3D, true, true, false, true, "SomeAppWindow"));
    }

    #[test]
    fn window_on_other_monitor_does_not_hide_island() {
        const QUNS_D3D: Option<u32> = Some(3);
        // Полноэкранная игра на втором мониторе не должна скрывать остров на основном.
        assert!(!is_fullscreen_game(QUNS_D3D, false, true, false, false, "UnrealWindow"));
    }

    #[test]
    fn window_not_covering_monitor_does_not_hide_island() {
        const QUNS_D3D: Option<u32> = Some(3);
        // Окно не на весь экран не должно скрывать остров.
        assert!(!is_fullscreen_game(QUNS_D3D, true, false, false, false, "UnrealWindow"));
    }

    #[test]
    fn system_and_media_apps_do_not_hide_island() {
        const QUNS_D3D: Option<u32> = Some(3);
        for class in [
            "CabinetWClass",
            "ExploreWClass",
            "Progman",
            "WorkerW",
            "Shell_TrayWnd",
            "Shell_SecondaryTrayWnd",
            "ApplicationFrameWindow",
            "Windows.UI.Core.CoreWindow",
            "screenClass",
            "PP12FrameClass",
            "PPTFrameClass",
            "mpv",
            "vlc",
            "MediaPlayerClassicW",
            "PotPlayer",
            "PotPlayer64",
            "CASCADIA_HOSTING_WINDOW_CLASS",
            "ConsoleWindowClass",
            "XamlExplorerHostIslandWindow",
            "MultitaskingViewFrame",
            "TaskSwitcherWnd",
            "ForegroundStaging",
            "Qt5QWindowIcon",
        ] {
            assert!(
                !is_fullscreen_game(QUNS_D3D, true, true, false, false, class),
                "class {class} should not hide island"
            );
        }
    }

    #[test]
    fn true_exclusive_d3d_game_hides_island() {
        const QUNS_D3D: Option<u32> = Some(3);
        // Настоящие игры на движках Unreal, Unity, Source или кастомных без заголовка и не zoomed.
        assert!(is_fullscreen_game(QUNS_D3D, true, true, false, false, "UnrealWindow"));
        assert!(is_fullscreen_game(QUNS_D3D, true, true, false, false, "UnityWndClass"));
        assert!(is_fullscreen_game(QUNS_D3D, true, true, false, false, "Valve001"));
        assert!(is_fullscreen_game(QUNS_D3D, true, true, false, false, "D3D Window"));
        assert!(is_fullscreen_game(QUNS_D3D, true, true, false, false, "GameMainWnd"));
    }

    #[test]
    fn screenshot_hides_only_collapsed_island_when_enabled() {
        // Раскрытый остров всегда остаётся на скриншоте, даже если hide_on_screenshot = true.
        assert!(!should_hide_on_screenshot(true, true, false));
        assert!(!should_hide_on_screenshot(false, true, false));
        // Свёрнутый остров скрывается только при включённом параметре и если не скрыт игрой.
        assert!(should_hide_on_screenshot(true, false, false));
        assert!(!should_hide_on_screenshot(false, false, false));
        assert!(!should_hide_on_screenshot(true, false, true));
        assert!(!should_hide_on_screenshot(true, true, true));
    }
}
