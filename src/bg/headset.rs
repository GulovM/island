//! Заряд Bluetooth-наушников. Windows хранит процент, который присылают наушники (HFP или BLE
//! Battery Service), в свойстве PnP-узла устройства `{104EA319-6EE2-4701-BD47-8DDBF425BBE5} 2`.
//! Узел ищем по ContainerId сопряжённого устройства.
//!
//! При подключении наушников процент появляется не сразу (его присылают через секунды после
//! соединения), поэтому короткий поток несколько раз заглядывает в свойство и, найдя заряд,
//! оставляет событие для главного окна (`take_event`). В простое потоков нет.

use std::sync::Mutex;

use windows::core::{Interface, HSTRING};
use windows::Win32::System::Com::{CoInitializeEx, COINIT_MULTITHREADED};

use super::bluetooth::{audio_endpoints, paired_all_ids};
use super::winrt::wait;
use super::notify;
use crate::log;

const PKEY_BATTERY: &str = "{104EA319-6EE2-4701-BD47-8DDBF425BBE5} 2";
/// Когда (с момента подключения) проверять заряд: наушники присылают его не сразу.
const PROBE_MS: [u64; 4] = [1500, 3500, 7000, 14000];

/// «Подключились наушники `имя` с зарядом `%`» — забирает главное окно.
static EVENT: Mutex<Option<(String, u8)>> = Mutex::new(None);

/// Последнее событие о подключении наушников (одно: новое вытесняет старое).
pub fn take_event() -> Option<(String, u8)> {
    EVENT.lock().ok().and_then(|mut e| e.take())
}

/// AQS-фильтр PnP-узлов контейнера: ContainerId в фигурных скобках.
fn container_aqs(container: &str) -> String {
    format!("System.Devices.ContainerId:=\"{{{}}}\"", container.trim_matches(['{', '}']))
}

/// Заряд устройства с ContainerId `container`, 0..=100; `None` — устройство его не сообщает.
pub(super) unsafe fn battery_of(container: &str) -> Option<u8> {
    use windows::Devices::Enumeration::{DeviceInformation, DeviceInformationKind};
    use windows::Foundation::IReference;
    if container.is_empty() {
        return None;
    }
    let key = HSTRING::from(PKEY_BATTERY);
    let props = windows_collections::IIterable::<HSTRING>::from(vec![key.clone()]);
    let aqs = HSTRING::from(container_aqs(container));
    let coll = wait(DeviceInformation::FindAllAsyncWithKindAqsFilterAndAdditionalProperties(&aqs, &props, DeviceInformationKind::Device)).ok()?;
    // У наушников несколько узлов (A2DP, HFP, AVRCP): заряд есть у одного-двух из них.
    coll.into_iter()
        .filter_map(|info| {
            let v = info.Properties().ok()?.Lookup(&key).ok()?;
            v.cast::<IReference<u8>>().ok()?.Value().ok()
        })
        .filter(|&p| p <= 100)
        .max()
}

/// Подключилось Bluetooth-устройство `id` (идентификатор WinRT из наблюдателя): если это
/// наушники или колонка с известным зарядом, через несколько секунд появится событие.
pub(super) fn on_connected(id: String) {
    let spawned = std::thread::Builder::new().name("island-headset".into()).spawn(move || unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        let mut waited = 0;
        for at in PROBE_MS {
            std::thread::sleep(std::time::Duration::from_millis(at - waited));
            waited = at;
            // Свежий список без склейки двухрежимных устройств: идентификатор мог прийти от BLE-наблюдателя.
            let Some(dev) = paired_all_ids().into_iter().find(|p| p.id == id) else { continue };
            if dev.container.is_empty() {
                return;
            }
            let endpoints = audio_endpoints();
            // Перечисление конечных точек звука могло временно не удаться — попробуем на следующей проверке.
            if endpoints.is_empty() {
                continue;
            }
            // Мыши, клавиатуры и прочее (без конечной точки звука) не объявляем.
            if !endpoints.iter().any(|e| e.container == dev.container) {
                return;
            }
            if let Some(pct) = battery_of(&dev.container) {
                if let Ok(mut e) = EVENT.lock() {
                    *e = Some((dev.name, pct));
                }
                notify();
                return;
            }
        }
        log::info("наушники подключены, но заряд не сообщают");
    });
    if let Err(e) = spawned {
        log::error(&format!("не удалось запустить поток заряда наушников: {e}"));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn container_filter_has_single_braces() {
        assert_eq!(container_aqs("ABC-1"), "System.Devices.ContainerId:=\"{ABC-1}\"");
        assert_eq!(container_aqs("{ABC-1}"), "System.Devices.ContainerId:=\"{ABC-1}\"");
    }

    #[test]
    fn probes_are_increasing() {
        assert!(PROBE_MS.windows(2).all(|w| w[0] < w[1]));
    }
}
