use bigdecimal::{BigDecimal, ToPrimitive};
use std::cmp;

/// HP 48 Display Modes
#[derive(Clone, Copy)]
pub enum DisplayMode {
    Fix(u32),
    Sci(u32),
    Eng(u32),
}

pub struct DisplayFormatter {
    pub mode: DisplayMode,
    pub max_width: usize,
}

impl DisplayFormatter {
    pub fn new(mode: DisplayMode) -> Self {
        Self { mode, max_width: 16 }
    }

    pub fn format(&self, val: &BigDecimal) -> String {
        match self.mode {
            DisplayMode::Fix(prec) => self.format_fix(val, prec),
            DisplayMode::Sci(prec) => self.format_sci(val, prec),
            DisplayMode::Eng(prec) => self.format_eng(val, prec),
        }
    }

    fn format_fix(&self, val: &BigDecimal, max_prec: u32) -> String {
        let (_, num_prec) = val.as_bigint_and_scale();
        let prec = cmp::max(
            cmp::min(num_prec, max_prec.to_i64().unwrap_or_default()),
            0
        );
        let mut s = format!("{:.*}", prec as usize, val);
        if s.len() > self.max_width {
            s = self.fallback_sci(val);
        }
        pad_left(&s, self.max_width)
    }

    fn format_sci(&self, val: &BigDecimal, prec: u32) -> String {
        let fval = val.to_f64().unwrap_or(0.0);
        let mut s = format!("{:.*E}", prec as usize, fval);
        if s.len() > self.max_width {
            s = self.fallback_sci(&val);
        }
        pad_left(&s, self.max_width)
    }

    fn format_eng(&self, val: &BigDecimal, prec: u32) -> String {
        let fval = val.to_f64().unwrap_or(0.0);
        if fval == 0.0 {
            return pad_left("0", self.max_width);
        }

        let exponent = (fval.abs().log10() / 3.0).floor() * 3.0;
        let eng_exp = exponent as i32;
        let scaled = fval / 10f64.powi(eng_exp);

        let mut s = format!("{:.*}E{:+03}", prec as usize, scaled, eng_exp);
        if s.len() > self.max_width {
            s = self.fallback_sci(val);
        }
        pad_left(&s, self.max_width)
    }

    fn fallback_sci(&self, val: &BigDecimal) -> String {
        let fval = val.to_f64().unwrap_or(0.0);
        format!("{:.*E}", 8, fval)
    }
}

fn pad_left(s: &str, width: usize) -> String {
    let mut buf = String::new();
    for _ in 0..width.saturating_sub(s.len()) {
        buf.push(' ');
    }
    buf.push_str(s);
    buf
}