//! Официальные курсы Национального банка Таджикистана (nbt.tj) к сомони. Тот же XML, что и
//! выгрузка на сайте банка (`ValCurs` → `Valute` → `CharCode`, `Nominal`, `Value`), за сегодня
//! и за вчера — ради стрелки изменения. В снимке весь список банка: какие валюты показать, решает
//! карточка (`rates` в config.toml), поэтому смена списка не требует новой загрузки. Обновляется
//! не чаще раза в три часа и только пока виджет на экране.

use std::time::{Duration, Instant};

use crate::{bg, log};

use super::datetime::{civil_from_days, now_local_minutes};
use super::http::get_text;
use super::{spawn, stale, with, RETRY_AFTER};

const RATES_TTL: Duration = Duration::from_secs(3 * 60 * 60);
const URL: &str = "https://nbt.tj/ru/kurs/export_xml.php";

/// Курс одной валюты: сколько сомони за одну её единицу.
#[derive(Clone, Debug, PartialEq)]
pub struct Rate {
    pub code: String,
    pub value: f64,
    /// Изменение к прошлому дню (в сомони за единицу); 0 — без изменений или нет данных.
    pub delta: f64,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Rates {
    /// Дата курса из ответа банка («2026-11-30»).
    pub date: String,
    pub items: Vec<Rate>,
}

/// Текст первого тега `<tag>…</tag>` внутри `s`.
fn tag<'a>(s: &'a str, tag: &str) -> Option<&'a str> {
    let open = format!("<{tag}>");
    let close = format!("</{tag}>");
    let a = s.find(&open)? + open.len();
    let b = a + s[a..].find(&close)?;
    Some(s[a..b].trim())
}

/// Число из ответа банка: точка или запятая как разделитель.
fn num(s: &str) -> Option<f64> {
    s.trim().replace(',', ".").parse::<f64>().ok().filter(|v| v.is_finite())
}

/// Разбор `ValCurs`: (дата, [(код, сомони за единицу)]). Неполные записи пропускаются.
pub(crate) fn parse(xml: &str) -> Option<(String, Vec<(String, f64)>)> {
    let date = xml
        .find("<ValCurs")
        .and_then(|i| {
            let head = &xml[i..i + xml[i..].find('>')?];
            let a = head.find("Date=\"")? + 6;
            Some(head[a..a + head[a..].find('"')?].to_string())
        })
        .unwrap_or_default();
    let mut out = Vec::new();
    for block in xml.split("<Valute").skip(1) {
        let block = block.split("</Valute>").next().unwrap_or(block);
        let (Some(code), Some(value)) = (tag(block, "CharCode"), tag(block, "Value").and_then(num)) else { continue };
        let nominal = tag(block, "Nominal").and_then(num).filter(|n| *n > 0.0).unwrap_or(1.0);
        if code.len() == 3 && value > 0.0 {
            out.push((code.to_ascii_uppercase(), value / nominal));
        }
    }
    (!out.is_empty()).then_some((date, out))
}

/// Курсы `codes` в порядке списка; изменение — к `prev`, если он есть.
pub(crate) fn pick(codes: &[String], date: String, today: &[(String, f64)], prev: Option<&[(String, f64)]>) -> Rates {
    let items = codes
        .iter()
        .filter_map(|c| {
            let v = today.iter().find(|(k, _)| k == c)?.1;
            let delta = prev.and_then(|p| p.iter().find(|(k, _)| k == c)).map_or(0.0, |(_, old)| v - old);
            Some(Rate { code: c.clone(), value: v, delta })
        })
        .collect();
    Rates { date, items }
}

fn ymd(days: i64) -> String {
    let (y, m, d) = civil_from_days(days);
    format!("{y:04}-{m:02}-{d:02}")
}

fn fetch() -> Result<Rates, String> {
    let today = now_local_minutes().div_euclid(24 * 60);
    let get = |days: i64| -> Result<(String, Vec<(String, f64)>), String> {
        let xml = get_text(&format!("{URL}?date={}&export=xmlout", ymd(days)))?;
        parse(&xml).ok_or_else(|| "в ответе nbt.tj нет курсов".to_string())
    };
    let (date, now) = get(today)?;
    // Вчерашний курс нужен только для стрелки: без него виджет всё равно показывает курс.
    let prev = get(today - 1).ok().map(|(_, v)| v);
    let codes: Vec<String> = now.iter().map(|(c, _)| c.clone()).collect();
    Ok(pick(&codes, date, &now, prev.as_deref()))
}

/// Обновляет курсы, если они устарели.
pub fn refresh_rates() {
    let go = with(|s| {
        if s.rates_busy || !stale(s.rates_at, RATES_TTL) {
            return false;
        }
        s.rates_busy = true;
        true
    });
    if !go {
        return;
    }
    let started = spawn("island-rates", move || {
        let r = fetch();
        with(|s| {
            s.rates_busy = false;
            match r {
                Ok(rates) => {
                    s.snap.rates = Some(rates);
                    s.snap.rates_failed = false;
                    s.rates_at = Some(Instant::now());
                }
                Err(e) => {
                    log::error(&format!("курсы валют: {e}"));
                    // Прошлые курсы остаются на карточке; повтор — по обычному расписанию ошибок.
                    s.snap.rates_failed = true;
                    s.rates_at = Instant::now().checked_sub(RATES_TTL - RETRY_AFTER).or_else(|| Some(Instant::now()));
                }
            }
        });
        bg::notify();
    });
    if !started {
        with(|s| s.rates_busy = false);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::online::datetime::days_from_civil;

    const XML: &str = r#"<?xml version="1.0" encoding="windows-1251" ?>
<ValCurs Date="2026-11-27" name="Котировки">
<Valute ID="840">
   <CharCode>USD</CharCode>
   <Nominal>1</Nominal>
   <Name>Доллар США</Name>
   <Value>9.2575</Value>
</Valute>
<Valute ID="860">
   <CharCode>UZS</CharCode>
   <Nominal>100</Nominal>
   <Value>0,0772</Value>
</Valute>
<Valute ID="1"><CharCode>BAD</CharCode></Valute>
</ValCurs>"#;

    #[test]
    fn parses_nbt_xml_with_nominal_and_comma() {
        let (date, v) = parse(XML).unwrap();
        assert_eq!(date, "2026-11-27");
        assert_eq!(v.len(), 2);
        assert_eq!(v[0], ("USD".into(), 9.2575));
        assert!((v[1].1 - 0.000772).abs() < 1e-12);
        assert!(parse("<html>ошибка</html>").is_none());
    }

    #[test]
    fn pick_keeps_order_and_computes_delta() {
        let today = vec![("USD".to_string(), 9.30), ("EUR".to_string(), 10.1)];
        let prev = vec![("USD".to_string(), 9.25)];
        let codes = vec!["EUR".to_string(), "RUB".to_string(), "USD".to_string()];
        let r = pick(&codes, "d".into(), &today, Some(&prev));
        let got: Vec<&str> = r.items.iter().map(|i| i.code.as_str()).collect();
        assert_eq!(got, ["EUR", "USD"]);
        assert_eq!(r.items[0].delta, 0.0);
        assert!((r.items[1].delta - 0.05).abs() < 1e-9);
    }

    #[test]
    fn ymd_formats_with_zero_padding() {
        assert_eq!(ymd(days_from_civil(2026, 1, 5)), "2026-01-05");
    }
}
