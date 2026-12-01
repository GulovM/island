//! Микшер громкости по приложениям: аудиосессии устройства вывода по умолчанию
//! (`IAudioSessionManager2`), сгруппированные по программе. Читается и меняется только в фоновом
//! потоке `bg`; вкладка Controls берёт готовый список через [`apps`].

use std::collections::HashMap;
use std::path::Path;
use std::sync::{Arc, Mutex};

use windows::core::{Interface, PWSTR};
use windows::Win32::Foundation::{CloseHandle, S_OK};
use windows::Win32::Media::Audio::{
    AudioSessionStateExpired, IAudioSessionControl2, IAudioSessionManager2, ISimpleAudioVolume,
};
use windows::Win32::System::Com::CLSCTX_ALL;
use windows::Win32::System::Threading::{
    OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
};

use super::devices::device;

/// Ключ строки «Системные звуки» (у неё нет процесса).
pub const SYSTEM_KEY: &str = "system";

/// Одна строка микшера: программа (все её сессии вместе) или системные звуки.
#[derive(Clone, Debug, Default)]
pub struct AppVol {
    /// Путь к exe в нижнем регистре или [`SYSTEM_KEY`].
    pub key: String,
    /// Название программы (FileDescription) или «Системные звуки».
    pub name: String,
    pub volume: f32,
    pub muted: bool,
    /// Иконка программы (BGRA `icons::SIZE_PX`²), если её удалось получить.
    pub icon: Option<Arc<Vec<u8>>>,
}

impl PartialEq for AppVol {
    fn eq(&self, o: &Self) -> bool {
        self.key == o.key
            && self.name == o.name
            && (self.volume - o.volume).abs() < 0.002
            && self.muted == o.muted
            && self.icon.is_some() == o.icon.is_some()
    }
}

static APPS: Mutex<Vec<AppVol>> = Mutex::new(Vec::new());

/// Последний прочитанный список программ (пустой, пока список «Аудио» не открывали).
pub fn apps() -> Vec<AppVol> {
    APPS.lock().map(|a| a.clone()).unwrap_or_default()
}

/// Кэш «путь → (название, иконка)»: описание и иконка exe читаются с диска — один раз на путь.
type Meta = HashMap<String, (String, Option<Arc<Vec<u8>>>)>;
static META: Mutex<Option<Meta>> = Mutex::new(None);

/// Путь к exe процесса.
unsafe fn process_path(pid: u32) -> Option<String> {
    let hp = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
    let mut buf = [0u16; 520];
    let mut len = buf.len() as u32;
    let ok = QueryFullProcessImageNameW(hp, PROCESS_NAME_WIN32, PWSTR(buf.as_mut_ptr()), &mut len).is_ok();
    let _ = CloseHandle(hp);
    ok.then(|| String::from_utf16_lossy(&buf[..len as usize]))
}

unsafe fn meta(path: &str) -> (String, Option<Arc<Vec<u8>>>) {
    let key = path.to_lowercase();
    let mut guard = META.lock().unwrap_or_else(|e| e.into_inner());
    let cache = guard.get_or_insert_with(HashMap::new);
    if let Some(m) = cache.get(&key) {
        return m.clone();
    }
    let name = crate::tabs::stats::exe_description(path);
    let icon = crate::icons::exe_icon(path, Some(&name));
    // Иконки пишутся в общий кэш на диске пачкой.
    crate::icons::flush_cache();
    let m = (name, icon);
    cache.insert(key, m.clone());
    m
}

/// Сессия устройства вывода: ключ программы и её громкость.
struct Session {
    key: String,
    path: Option<String>,
    vol: ISimpleAudioVolume,
}

/// Все живые сессии устройства вывода по умолчанию (истёкшие пропускаются).
unsafe fn sessions() -> Vec<Session> {
    let mut out = Vec::new();
    let Some(dev) = device() else { return out };
    let Ok(mgr) = dev.Activate::<IAudioSessionManager2>(CLSCTX_ALL, None) else { return out };
    let Ok(en) = mgr.GetSessionEnumerator() else { return out };
    let own = std::process::id();
    for i in 0..en.GetCount().unwrap_or(0) {
        let Ok(ctl) = en.GetSession(i) else { continue };
        if ctl.GetState().is_ok_and(|s| s == AudioSessionStateExpired) {
            continue;
        }
        let Ok(ctl2) = ctl.cast::<IAudioSessionControl2>() else { continue };
        let Ok(vol) = ctl.cast::<ISimpleAudioVolume>() else { continue };
        if ctl2.IsSystemSoundsSession() == S_OK {
            out.push(Session { key: SYSTEM_KEY.into(), path: None, vol });
            continue;
        }
        let pid = ctl2.GetProcessId().unwrap_or(0);
        if pid == 0 || pid == own {
            continue;
        }
        let Some(path) = process_path(pid) else { continue };
        out.push(Session { key: path.to_lowercase(), path: Some(path), vol });
    }
    out
}

/// Сортировка строк: системные звуки в конце, программы по названию.
fn order(a: &AppVol, b: &AppVol) -> std::cmp::Ordering {
    (a.key == SYSTEM_KEY).cmp(&(b.key == SYSTEM_KEY)).then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
}

/// Громкость и звук программы по всем её сессиям: громкость — самой громкой сессии, «без звука» —
/// только если заглушены все сессии (иначе программу всё ещё слышно).
pub(crate) fn aggregate(sessions: &[(f32, bool)]) -> (f32, bool) {
    let volume = sessions.iter().map(|(v, _)| v.clamp(0.0, 1.0)).fold(0.0f32, f32::max);
    let muted = !sessions.is_empty() && sessions.iter().all(|(_, m)| *m);
    (volume, muted)
}

/// Перечитывает список программ. `true` — он изменился.
pub(super) unsafe fn refresh() -> bool {
    let all = sessions();
    let mut rows: Vec<AppVol> = Vec::new();
    for s in &all {
        if rows.iter().any(|r| r.key == s.key) {
            continue;
        }
        let states: Vec<(f32, bool)> = all
            .iter()
            .filter(|o| o.key == s.key)
            .map(|o| (o.vol.GetMasterVolume().unwrap_or(1.0), o.vol.GetMute().is_ok_and(|m| m.as_bool())))
            .collect();
        let (volume, muted) = aggregate(&states);
        let (name, icon) = match &s.path {
            Some(p) => meta(p),
            None => (crate::i18n::tr("Системные звуки").to_string(), None),
        };
        let name = if name.trim().is_empty() {
            s.path.as_deref().and_then(|p| Path::new(p).file_stem()).and_then(|n| n.to_str()).unwrap_or("?").to_string()
        } else {
            name
        };
        rows.push(AppVol { key: s.key.clone(), name, volume, muted, icon });
    }
    rows.sort_by(order);
    let Ok(mut cur) = APPS.lock() else { return false };
    if *cur == rows {
        return false;
    }
    *cur = rows;
    true
}

/// Ставит громкость всем сессиям программы `key` и сразу отражает её в списке. Как у общей
/// громкости, ползунок выше нуля снимает «без звука»; `unmute` снимает его и при нуле — когда в той же
/// пачке команд ползунок уже проходил через ненулевое значение (см. склейку в `bg::start`).
pub(super) unsafe fn set_volume(key: &str, v: f32, unmute: bool) {
    let v = v.clamp(0.0, 1.0);
    let unmute = unmute || v > 0.0;
    for s in sessions().into_iter().filter(|s| s.key == key) {
        let _ = s.vol.SetMasterVolume(v, std::ptr::null());
        if unmute {
            let _ = s.vol.SetMute(false, std::ptr::null());
        }
    }
    update(key, |a| {
        a.volume = v;
        if unmute {
            a.muted = false;
        }
    });
}

/// Включает или выключает звук программы `key`.
pub(super) unsafe fn set_mute(key: &str, muted: bool) {
    for s in sessions().into_iter().filter(|s| s.key == key) {
        let _ = s.vol.SetMute(muted, std::ptr::null());
    }
    update(key, |a| a.muted = muted);
}

fn update(key: &str, f: impl FnOnce(&mut AppVol)) {
    if let Ok(mut cur) = APPS.lock() {
        if let Some(a) = cur.iter_mut().find(|a| a.key == key) {
            f(a);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(key: &str, name: &str) -> AppVol {
        AppVol { key: key.into(), name: name.into(), volume: 1.0, ..AppVol::default() }
    }

    #[test]
    fn system_sounds_go_last_and_apps_sort_by_name() {
        let mut v = [row(SYSTEM_KEY, "Системные звуки"), row("c:\\b.exe", "zoom"), row("c:\\a.exe", "Chrome")];
        v.sort_by(order);
        let names: Vec<&str> = v.iter().map(|a| a.name.as_str()).collect();
        assert_eq!(names, ["Chrome", "zoom", "Системные звуки"]);
    }

    #[test]
    fn program_is_muted_only_when_every_session_is() {
        assert_eq!(aggregate(&[(0.3, true), (0.8, false)]), (0.8, false));
        assert_eq!(aggregate(&[(0.3, true), (0.5, true)]), (0.5, true));
        assert_eq!(aggregate(&[(1.4, false)]), (1.0, false));
        assert_eq!(aggregate(&[]), (0.0, false));
    }

    #[test]
    fn tiny_volume_jitter_is_not_a_change() {
        let a = row("k", "A");
        let mut b = a.clone();
        b.volume = 0.9995;
        assert_eq!(a, b);
        b.volume = 0.9;
        assert_ne!(a, b);
    }
}
