//! Сетевые данные вкладок (WinHTTP, без сторонних библиотек): погода Open-Meteo, ближайшее
//! событие из iCal-ссылки (например, «секретный адрес» Google Calendar), замер скорости через
//! speed.cloudflare.com. Каждый запрос — в коротком потоке, результат в общем снимке, окно
//! будится `bg::notify`. В простое потоков нет.

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use crate::log;

pub mod caldav;
mod calendar;
mod datetime;
mod gwrite;
mod http;
mod local;
pub mod oauth;
mod rates;
mod speedtest;
mod weather;

pub use calendar::{
    cal_account_status, clear_cal_auth_error, connect_apple, connect_google, disconnect_apple,
    disconnect_google, events_by_day, init_cached_calendar, next_of, refresh_calendar,
    refresh_calendar_age, DayEvent, Event, RawEvent,
};
pub use gwrite::{flush_async as flush_google_push, local_sync_enabled, set_local_snapshot, set_synced, synced_gids};
pub use local::{due_reminders, merge_local_synced, Due, DueKind, LocalEvent, Repeat, MAX_LOCAL, MISSED_WINDOW, REMIND_CHOICES};
pub use datetime::{civil_from_days, days_from_civil, now_local_minutes, utc_offset_minutes, weekday};
pub(crate) use http::{get_bytes, get_text, json_str, json_str_multiline};
pub use rates::{refresh_rates, Rate, Rates};
pub use speedtest::{init_cached_speed, run_speedtest, Speed};
pub use weather::{init_cached_weather, refresh_weather, weather_text, Weather};

/// После ошибки повторяем раньше, чем через полный срок.
pub(super) const RETRY_AFTER: Duration = Duration::from_secs(2 * 60);

#[derive(Clone, Debug, Default)]
pub struct Online {
    pub weather: Option<Weather>,
    /// Почему погоды нет (не задан город, нет сети).
    pub weather_note: Option<String>,
    /// Все события загруженного календаря.
    pub cal: Arc<Vec<RawEvent>>,
    /// Растёт при каждой смене `cal` (ключ кэша месячного вида).
    pub cal_ver: u64,
    pub calendar_set: bool,
    /// Последняя загрузка календаря не удалась.
    pub calendar_failed: bool,
    pub speed: Speed,
    /// Курсы валют НБТ для виджета на вкладке Today (последние удачно полученные).
    pub rates: Option<Rates>,
    /// Последнее обновление курсов не удалось: без `rates` — «нет связи», с ними — показан прошлый курс.
    pub rates_failed: bool,
}

#[derive(Default)]
pub(super) struct State {
    pub(super) snap: Online,
    pub(super) weather_at: Option<Instant>,
    pub(super) weather_busy: bool,
    pub(super) weather_key: String,
    pub(super) cal_at: Option<Instant>,
    pub(super) cal_busy: bool,
    pub(super) cal_key: String,
    pub(super) rates_at: Option<Instant>,
    pub(super) rates_busy: bool,
}

static STATE: Mutex<Option<State>> = Mutex::new(None);

pub(super) fn with<R>(f: impl FnOnce(&mut State) -> R) -> R {
    let mut g = STATE.lock().unwrap_or_else(|e| e.into_inner());
    f(g.get_or_insert_with(State::default))
}

pub fn snapshot() -> Online {
    with(|s| s.snap.clone())
}

/// Запускает поток. `false` — не удалось (ошибка уже в журнале).
pub(super) fn spawn(name: &str, f: impl FnOnce() + Send + 'static) -> bool {
    match std::thread::Builder::new().name(name.into()).spawn(f) {
        Ok(_) => true,
        Err(e) => {
            log::error(&format!("не удалось запустить поток {name}: {e}"));
            false
        }
    }
}

pub(super) fn stale(at: Option<Instant>, ttl: Duration) -> bool {
    at.is_none_or(|t| t.elapsed() >= ttl)
}
