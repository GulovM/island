//! Карточка «Курсы валют»: официальный курс Нацбанка Таджикистана к сомони (`online::rates`).
//! Три вида по размеру; клик открывает страницу курсов на nbt.tj.

use windows::Win32::Graphics::Direct2D::Common::D2D1_COLOR_F;

use super::Today;
use crate::online::{self, Rate};
use crate::tabs::{id, TODAY};
use crate::ui::{dim, fg, status_green, status_red, txt, Align, Canvas, Rect, Ui};

const ID_CARD: u32 = 75;

/// Занятые карточкой ID вкладки для теста непересечения в `mod.rs`.
#[cfg(test)]
pub(super) const ID_RANGES: &[(u32, u32)] = &[(ID_CARD, ID_CARD + 1)];

const PAGE: &str = "https://nbt.tj/ru/kurs/";

/// «9.2575»: четыре знака, как публикует банк; крупные курсы — два.
pub(super) fn format_rate(v: f64) -> String {
    if v >= 100.0 {
        format!("{v:.2}")
    } else {
        format!("{v:.4}")
    }
}

/// Направление изменения: `Some(true)` — вырос, `Some(false)` — упал, `None` — не изменился.
pub(super) fn trend(delta: f64) -> Option<bool> {
    (delta.abs() >= 0.000_05).then_some(delta > 0.0)
}

impl Today {
    /// Курсы. `size`: 0 — 2×1 (первая валюта), 1 — 2×2 (список), 2 — 4×1 (до трёх в ряд).
    pub(super) unsafe fn rates_card(&mut self, ui: &mut Ui, cv: &Canvas, r: Rect, size: usize) {
        // Дешёвая проверка срока: сеть — не чаще раза в три часа и только пока карточка на экране.
        online::refresh_rates(&self.rates);
        let f = &cv.g.fonts;
        cv.card(r);
        let (_, clicked) = ui.click_area(id(TODAY, ID_CARD), r);
        let hv = ui.hover_of(id(TODAY, ID_CARD));
        if hv > 0.01 {
            cv.rr(r, crate::ui::card_radius(), D2D1_COLOR_F { a: 0.04 * hv, ..fg() });
        }
        if clicked {
            crate::sys::open(PAGE);
        }
        ui.tip(id(TODAY, ID_CARD), r, "Курс НБТ к сомони — открыть nbt.tj");

        let items: Vec<Rate> = self.online.rates.as_ref().map(|r| r.items.clone()).unwrap_or_default();
        if items.is_empty() {
            let note = if self.online.rates.is_some() { "Нет таких валют" } else { "Загрузка…" };
            cv.line("КУРС НБТ", &f.caps, r.x + 10.0, r.w - 20.0, r.y + 15.0, Align::Leading, dim());
            cv.line(note, &f.small, r.x + 10.0, r.w - 20.0, r.y + 33.0, Align::Leading, dim());
            return;
        }
        match size {
            1 => {
                cv.line("КУРС НБТ", &f.caps, r.x + 10.0, r.w - 20.0, r.y + 16.0, Align::Leading, dim());
                for (k, it) in items.iter().take(3).enumerate() {
                    let cy = r.y + 40.0 + k as f32 * 22.0;
                    cv.line(&it.code, &f.small_b, r.x + 10.0, 34.0, cy, Align::Leading, txt());
                    let vx = r.x + 42.0;
                    let vw = r.right() - 20.0 - vx;
                    cv.digits(&format_rate(it.value), vx, vw, cy, 13.0, 600, Align::Trailing, txt());
                    Self::trend_mark(cv, r.right() - 13.0, cy, it.delta);
                }
            }
            2 => {
                let n = items.len().min(3);
                let cw = (r.w - 16.0) / n as f32;
                for (k, it) in items.iter().take(n).enumerate() {
                    let x = r.x + 8.0 + k as f32 * cw;
                    cv.line(&it.code, &f.caps, x + 4.0, cw - 8.0, r.y + 15.0, Align::Leading, dim());
                    let w = cv.digits_w(&format_rate(it.value), 15.0, 600);
                    cv.digits(&format_rate(it.value), x + 4.0, cw - 8.0, r.y + 32.0, 15.0, 600, Align::Leading, txt());
                    Self::trend_mark(cv, x + 4.0 + w + 7.0, r.y + 32.0, it.delta);
                }
            }
            _ => {
                let it = &items[0];
                cv.line(&it.code, &f.caps, r.x + 10.0, 40.0, r.y + 15.0, Align::Leading, dim());
                cv.line("НБТ", &f.caps, r.x + 10.0, r.w - 20.0, r.y + 15.0, Align::Trailing, dim());
                let w = cv.digits_w(&format_rate(it.value), 18.0, 600);
                cv.digits(&format_rate(it.value), r.x + 10.0, r.w - 30.0, r.y + 33.0, 18.0, 600, Align::Leading, txt());
                Self::trend_mark(cv, (r.x + 10.0 + w + 8.0).min(r.right() - 10.0), r.y + 33.0, it.delta);
            }
        }
    }

    /// Стрелка изменения к прошлому дню: вверх — зелёная, вниз — красная, без изменений — точка.
    unsafe fn trend_mark(cv: &Canvas, cx: f32, cy: f32, delta: f64) {
        match trend(delta) {
            Some(up) => cv.arrow(cx, cy, 6.0, up, if up { status_green() } else { status_red() }),
            None => cv.circle(cx, cy, 1.5, dim()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rate_format_and_trend() {
        assert_eq!(format_rate(9.2575), "9.2575");
        assert_eq!(format_rate(0.1125), "0.1125");
        assert_eq!(format_rate(123.456), "123.46");
        assert_eq!(trend(0.0), None);
        assert_eq!(trend(0.00001), None);
        assert_eq!(trend(0.01), Some(true));
        assert_eq!(trend(-0.01), Some(false));
    }
}
