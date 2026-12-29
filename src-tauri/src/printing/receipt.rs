//! Receipt facts -> printable rows -> monochrome ESC/POS. Text is never command input.
use super::{Graphics, Printer};
use ab_glyph::{Font, FontRef, PxScale, ScaleFont, point};
use api_server::api::routes::retail::Sale;
use chrono::Local;
use rust_decimal::Decimal;

pub(super) enum Row {
    Text(String),
    Title(String),
    Pair(String, String),
    Rule,
}
fn money(value: Decimal) -> String {
    format!("{value:.2} €").replace('.', ",")
}
pub(super) fn document(store: &str, sale: Option<&Sale>, copy: bool) -> Vec<Row> {
    use Row::*;
    let mut rows = vec![Title(store.to_string())];
    let Some(sale) = sale else {
        rows.extend([
            Title("测试小票".into()),
            Rule,
            Text("中文 · España · 1234567890".into()),
            Pair("商品 × 2".into(), "9,90 €".into()),
            Rule,
            Text("请检查文字、边距和走纸".into()),
        ]);
        return rows;
    };
    let refund = sale.refunded_at.is_some();
    let title = if refund {
        "退货凭证"
    } else {
        "购物小票"
    };
    rows.push(Title(if copy {
        format!("{title} · 补打")
    } else {
        title.into()
    }));
    rows.push(Text(format!(
        "单号 #{}   {}",
        sale.id,
        sale.created_at
            .with_timezone(&Local)
            .format("%Y-%m-%d %H:%M")
    )));
    rows.push(Text(format!(
        "收银员 {}   客户 {}",
        sale.cashier, sale.customer_name
    )));
    rows.push(Rule);
    for line in sale.lines.iter() {
        rows.push(Text(format!("{} · {}", line.name, line.unit)));
        rows.push(Pair(
            format!("{} × {}", line.quantity, money(line.price)),
            money(line.price * Decimal::from(line.quantity)),
        ));
    }
    rows.push(Rule);
    rows.push(Pair("合计".into(), money(sale.total)));
    rows.push(Pair(
        if sale.payment == "cash" {
            "现金实收"
        } else {
            "银行卡"
        }
        .into(),
        money(sale.received),
    ));
    if sale.payment == "cash" {
        rows.push(Pair("找零".into(), money(sale.change_due)))
    }
    if let Some(at) = sale.refunded_at {
        rows.extend([
            Rule,
            Pair("退回金额".into(), money(sale.total)),
            Text(format!(
                "{}  {}",
                at.with_timezone(&Local).format("%Y-%m-%d %H:%M"),
                sale.refunded_by.as_deref().unwrap_or_default()
            )),
            Text(format!(
                "原因 {}",
                sale.refund_reason.as_deref().unwrap_or_default()
            )),
        ]);
    }
    rows.extend([Rule, Text("感谢光临 · Gracias".into())]);
    rows
}

struct Paper {
    width: usize,
    bits: Vec<u8>,
    fonts: [FontRef<'static>; 2],
}
impl Paper {
    fn new(width: usize) -> Result<Self, String> {
        let latin = FontRef::try_from_slice(include_bytes!("../../fonts/NotoSans-Regular.ttf"))
            .map_err(|_| "拉丁字体不可用")?;
        let cjk = FontRef::try_from_slice(include_bytes!("../../fonts/NotoSansSC-Regular.ttf"))
            .map_err(|_| "中文字体不可用")?;
        Ok(Self {
            width,
            bits: vec![],
            fonts: [latin, cjk],
        })
    }
    fn font(&self, c: char) -> (&FontRef<'static>, char) {
        for face in &self.fonts {
            if face.glyph_id(c).0 != 0 {
                return (face, c);
            }
        }
        (&self.fonts[0], '?')
    }
    fn scale(face: &FontRef<'_>, em: f32) -> PxScale {
        PxScale::from(em * face.height_unscaled() / face.units_per_em().unwrap_or(1000.))
    }
    fn width_of(&self, c: char, em: f32) -> f32 {
        let (face, c) = self.font(c);
        face.as_scaled(Self::scale(face, em))
            .h_advance(face.glyph_id(c))
    }
    fn measure(&self, s: &str, em: f32) -> f32 {
        s.chars().map(|c| self.width_of(c, em)).sum()
    }
    fn paint(&mut self, s: &str, mut x: f32, em: f32, start: usize, height: usize) {
        let stride = self.width / 8;
        for c in s.chars() {
            let (face, ch) = self.font(c);
            let scale = Self::scale(face, em);
            let id = face.glyph_id(ch);
            let next = face.as_scaled(scale).h_advance(id);
            if let Some(g) =
                face.outline_glyph(id.with_scale_and_position(scale, point(x, em * 1.1)))
            {
                let bounds = g.px_bounds();
                g.draw(|dx, dy, v| {
                    if v < 0.37 {
                        return;
                    }
                    let x = bounds.min.x as i32 + dx as i32;
                    let y = bounds.min.y as i32 + dy as i32;
                    if x >= 0 && y >= 0 && (x as usize) < self.width && (y as usize) < height {
                        self.bits[start + y as usize * stride + x as usize / 8] |=
                            0x80 >> (x as usize % 8);
                    }
                })
            }
            x += next;
        }
    }
    fn add(&mut self, row: Row) {
        let stride = self.width / 8;
        let (text, right, center) = match row {
            Row::Rule => {
                self.bits.extend(vec![0; stride * 6]);
                self.bits.extend(vec![255; stride * 2]);
                self.bits.extend(vec![0; stride * 6]);
                return;
            }
            Row::Title(s) => (s, None, true),
            Row::Text(s) => (s, None, false),
            Row::Pair(s, r) => (s, Some(r), false),
        };
        let mut em: f32 = if center { 30. } else { 22. };
        let max = self.width as f32 - 12.;
        if let Some(ref r) = right {
            em = em.min(em * max / self.measure(r, em))
        }
        let height = (em * 1.53).ceil() as usize;
        let mut lines = vec![String::new()];
        let mut w = 0.;
        for c in text.chars().filter(|c| !c.is_control()) {
            let advance = self.width_of(c, em);
            if w + advance > max {
                lines.push(String::new());
                w = 0.;
            }
            lines.last_mut().unwrap().push(c);
            w += advance;
        }
        if let Some(ref r) = right
            && self.measure(r, em) + w + 12. > max
        {
            lines.push(String::new())
        }
        for (index, line) in lines.iter().enumerate() {
            let start = self.bits.len();
            self.bits.resize(start + height * stride, 0);
            let x = if center {
                (self.width as f32 - self.measure(line, em)) / 2.
            } else {
                6.
            };
            self.paint(line, x, em, start, height);
            if index + 1 == lines.len()
                && let Some(ref r) = right
            {
                self.paint(
                    r,
                    self.width as f32 - self.measure(r, em) - 6.,
                    em,
                    start,
                    height,
                );
            }
        }
    }
}

pub(super) fn encode(config: &Printer, rows: Vec<Row>) -> Result<Vec<u8>, String> {
    let width = config.dots;
    let mut paper = Paper::new(width.into())?;
    for row in rows {
        paper.add(row);
    }
    let mut bytes = vec![27, 64];
    let stride = width / 8;
    // Keep each raster band within the printer buffer, including on 58 mm devices.
    for band in paper.bits.chunks(stride as usize * 128) {
        let height = (band.len() / stride as usize) as u16;
        match config.graphics {
            Graphics::Raster => {
                bytes.extend([29, 118, 48, 0]);
                bytes.extend(stride.to_le_bytes());
                bytes.extend(height.to_le_bytes());
                bytes.extend(band);
            }
            Graphics::Epson => {
                bytes.extend([29, 40, 76]);
                bytes.extend((band.len() as u16 + 10).to_le_bytes());
                bytes.extend([48, 112, 48, 1, 1, 49]);
                bytes.extend(width.to_le_bytes());
                bytes.extend(height.to_le_bytes());
                bytes.extend(band);
                bytes.extend([29, 40, 76, 2, 0, 48, 50]);
            }
        }
    }
    if config.cut {
        bytes.extend([29, 86, 66, 100])
    } else {
        bytes.extend([27, 100, 5])
    }
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unicode_rows_and_bands_are_printable() {
        for width in [384, 512, 576] {
            let mut p = Paper::new(width).unwrap();
            for c in "中文收银员商品退货找零测试螃蟹€ñ".chars() {
                assert_eq!(p.font(c).1, c)
            }
            p.add(Row::Pair(
                "长商品名称测试 超长文字确保打印金额不会被截断 123456789012345678901234".into(),
                "1.020,00 €".into(),
            ));
            assert!(p.bits.iter().any(|b| *b != 0));
            assert!(p.bits.len() > width / 8 * 34);
            let mut config = Printer {
                dots: width as u16,
                ..Printer::default()
            };
            let bytes = encode(&config, document("店名\x1b@中文", None, false)).unwrap();
            assert_eq!(&bytes[..6], &[27, 64, 29, 118, 48, 0]);
            let mut start = 2;
            while bytes[start..].starts_with(&[29, 118, 48, 0]) {
                let stride = usize::from(bytes[start + 4]);
                assert_eq!(stride, width / 8);
                let h = usize::from(bytes[start + 6]);
                assert!((1..=128).contains(&h));
                start += 8 + stride * h;
            }
            assert_eq!(&bytes[start..], &[27, 100, 5]);
            config.graphics = Graphics::Epson;
            config.cut = true;
            let bytes = encode(&config, document("店名", None, false)).unwrap();
            assert_eq!(&bytes[..5], &[27, 64, 29, 40, 76]);
            assert!(bytes.ends_with(&[29, 86, 66, 100]));
        }
    }
}
