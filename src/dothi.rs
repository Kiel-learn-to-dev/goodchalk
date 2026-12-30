//! Hàm số: đọc công thức gõ vào, vẽ đồ thị lên hệ trục và lập bảng biến thiên, tất cả bằng nét phấn.
use crate::{geo::{dist, Geo, Pen, P}, glyph_lines, stroke_from, Builder, Pt, Seg};
use std::f64::consts::{E as EU, PI};

#[derive(Clone, Debug, PartialEq)]
enum Ex { X, N(f64), Add(Box<Ex>, Box<Ex>), Sub(Box<Ex>, Box<Ex>), Mul(Box<Ex>, Box<Ex>), Div(Box<Ex>, Box<Ex>), Pow(Box<Ex>, Box<Ex>), Neg(Box<Ex>), F(&'static str, Box<Ex>), /// căn bậc n
    Can(i32, Box<Ex>) }
use Ex::*;
const FN: [&str; 11] = ["sqrt", "sin", "cos", "tan", "cot", "exp", "log", "abs", "ln", "lg", "√"];

/// Hàm số một biến, có thể kèm đoạn xét [a; b].
#[derive(Clone, Debug, PartialEq)]
pub struct Ham { e: Ex, pub doan: Option<(f64, f64)> }

struct Doc { c: Vec<char>, i: usize, bars: u32 }
impl Doc {
    fn peek(&self) -> char { self.c.get(self.i).copied().unwrap_or('\0') }
    fn eat(&mut self, c: char) -> bool { if self.peek() == c { self.i += 1; true } else { false } }
    fn func(&self) -> Option<&'static str> { FN.iter().find(|f| self.c[self.i..].iter().copied().take(f.chars().count()).eq(f.chars())).copied() }
    fn sum(&mut self) -> Option<Ex> { let mut a = self.prod()?; loop { if self.eat('+') { a = Add(a.into(), self.prod()?.into()); } else if self.eat('-') { a = Sub(a.into(), self.prod()?.into()); } else { return Some(a); } } }
    /// Đầu một thừa số viết liền không có dấu nhân: 2x, 3(x+1), xsinx.
    fn starts(&self) -> bool { let c = self.peek(); c.is_ascii_digit() || matches!(c, 'x' | 'e' | 'π' | '(' | '√') || (c == '|' && self.bars == 0) || (c.is_ascii_lowercase() && (self.func().is_some() || self.c[self.i..].starts_with(&['p', 'i']))) }
    fn prod(&mut self) -> Option<Ex> { let mut a = self.sign()?; loop { if self.eat('*') { a = Mul(a.into(), self.sign()?.into()); } else if self.eat('/') { a = Div(a.into(), self.sign()?.into()); } else if self.starts() { a = Mul(a.into(), self.pow()?.into()); } else { return Some(a); } } }
    fn sign(&mut self) -> Option<Ex> { if self.eat('-') { Some(Neg(self.sign()?.into())) } else if self.eat('+') { self.sign() } else { self.pow() } }
    fn pow(&mut self) -> Option<Ex> { let a = self.atom()?; if self.eat('^') { let b = if self.eat('-') { Neg(self.pow()?.into()) } else { self.pow()? }; Some(Pow(a.into(), b.into())) } else { Some(a) } }
    fn atom(&mut self) -> Option<Ex> {
        let c = self.peek();
        if c.is_ascii_digit() || c == '.' { let s = self.i; while self.peek().is_ascii_digit() || self.peek() == '.' { self.i += 1; } return self.c[s..self.i].iter().collect::<String>().parse().ok().map(N); }
        if self.eat('(') { let b = std::mem::take(&mut self.bars); let e = self.sum()?; self.bars = b; return self.eat(')').then_some(e); }
        if self.eat('|') { self.bars += 1; let e = self.sum()?; self.bars -= 1; return self.eat('|').then_some(F("abs", e.into())); }
        if let Some(f) = self.func() {
            self.i += f.chars().count(); let f = if f == "lg" { "log" } else { f };
            // √[3](x): căn bậc ba; log_(2)(x): logarit cơ số 2
            if f == "√" && self.eat('[') { let N(n) = self.sum()? else { return None }; if !self.eat(']') || n.fract() != 0.0 || !(2.0..=99.0).contains(&n) { return None; } return Some(Can(n as i32, self.atom()?.into())); }
            let co = if matches!(f, "log" | "ln") && self.eat('_') { Some(self.atom()?) } else { None }; let up = if self.eat('^') { Some(self.atom()?) } else { None };
            // sin2x, ln x: đối số là cả tích viết liền; có ngoặc thì chỉ lấy trong ngoặc
            let a = if self.peek() == '(' { self.atom()? } else { let mut a = if self.eat('-') { Neg(self.pow()?.into()) } else { self.pow()? }; while f != "√" && self.starts() && self.func().is_none() { a = Mul(a.into(), self.pow()?.into()); } a }; let e = match co { Some(b) => Div(F("ln", a.into()).into(), F("ln", b.into()).into()), None => F(if f == "√" { "sqrt" } else { f }, a.into()) };
            return Some(match up { Some(k) => Pow(e.into(), k.into()), None => e });
        }
        if self.eat('x') { return Some(X); } if self.eat('e') { return Some(N(EU)); } if self.eat('π') { return Some(N(PI)); } if self.c[self.i..].starts_with(&['p', 'i']) { self.i += 2; return Some(N(PI)); } None
    }
}
fn expr(s: &str) -> Option<Ex> { let mut d = Doc { c: s.chars().collect(), i: 0, bars: 0 }; let e = d.sum()?; (d.i == d.c.len()).then_some(e) }
/// Đọc một hàm: "y = x^3 - 3x + 2", "f(x) = (2x+1)/(x-1)", thêm "[-1; 3]" ở cuối nếu chỉ xét trên một đoạn.
pub fn doc(t: &str) -> Result<Ham, &'static str> {
    let mut s = String::new(); for c in t.to_lowercase().chars() { match c { ' ' | '\t' => {} '²' => s += "^2", '³' => s += "^3", '⁴' => s += "^4", '−' | '–' => s.push('-'), '·' | '×' => s.push('*'), ':' => s.push('/'), ',' => s.push('.'), c => s.push(c) } }
    let mut doan = None; if s.ends_with([']', ')']) { let mut k = 0; if let Some((i, _)) = s.char_indices().rev().find(|(_, c)| { match c { ']' | ')' => k += 1, '[' | '(' => k -= 1, _ => {} } k == 0 }) { if s[i..].contains(';') { let b: Vec<&str> = s[i + 1..s.len() - 1].split(';').collect(); let v: Vec<f64> = b.iter().filter_map(|q| expr(q)).map(|e| run(&e, 0.0).0).collect(); if v.len() != 2 || !(v[0] < v[1]) || !v[1].is_finite() { return Err("đoạn không hợp lệ, ví dụ [-1; 3]"); } doan = Some((v[0], v[1])); s.truncate(i); let q = s.trim_end_matches(['∈', 'x']).len(); if s[q..].contains('∈') { s.truncate(q); } } } }
    let body = match s.split_once('=') { Some((l, r)) if matches!(l, "y" | "f(x)" | "g(x)" | "h(x)") => r, Some(_) => return Err("cần dạng y = f(x)"), None => &s[..] }; if body.is_empty() { return Err("thiếu công thức"); }
    expr(body).map(|e| Ham { e, doan }).ok_or("công thức chưa đúng")
}
/// Giá trị và đạo hàm cùng lúc.
fn run(e: &Ex, x: f64) -> (f64, f64) {
    match e {
        X => (x, 1.0), N(v) => (*v, 0.0), Neg(a) => { let a = run(a, x); (-a.0, -a.1) }
        Add(a, b) => { let (a, b) = (run(a, x), run(b, x)); (a.0 + b.0, a.1 + b.1) } Sub(a, b) => { let (a, b) = (run(a, x), run(b, x)); (a.0 - b.0, a.1 - b.1) }
        Mul(a, b) => { let (a, b) = (run(a, x), run(b, x)); (a.0 * b.0, a.1 * b.0 + a.0 * b.1) }
        Div(a, b) => { let (a, b) = (run(a, x), run(b, x)); if b.0 == 0.0 { (f64::NAN, f64::NAN) } else { (a.0 / b.0, (a.1 * b.0 - a.0 * b.1) / (b.0 * b.0)) } }
        Pow(a, b) => { let (a, b) = (run(a, x), run(b, x)); if b.1 == 0.0 && b.0.fract() == 0.0 && b.0.abs() < 60.0 { let n = b.0 as i32; if a.0 == 0.0 && n < 0 { return (f64::NAN, f64::NAN); } (a.0.powi(n), if n == 0 { 0.0 } else { b.0 * a.0.powi(n - 1) * a.1 }) } else if a.0 > 0.0 { let v = a.0.powf(b.0); (v, v * (b.1 * a.0.ln() + b.0 * a.1 / a.0)) } else if a.0 == 0.0 && b.0 > 0.0 && b.1 == 0.0 { (0.0, if b.0 > 1.0 { 0.0 } else { f64::INFINITY }) } else { (f64::NAN, f64::NAN) } }
        Can(n, a) => { let (v, d) = run(a, x); if v == 0.0 { (0.0, f64::NAN) } else if v < 0.0 && n % 2 == 0 { (f64::NAN, f64::NAN) } else { let r = v.signum() * v.abs().powf(1.0 / *n as f64); (r, d * r / (*n as f64 * v)) } }
        F(f, a) => { let (v, d) = run(a, x); let bad = (f64::NAN, f64::NAN); match *f {
            "sin" => (v.sin(), v.cos() * d), "cos" => (v.cos(), -v.sin() * d), "tan" => (v.tan(), d / v.cos().powi(2)), "cot" => (1.0 / v.tan(), -d / v.sin().powi(2)), "exp" => (v.exp(), v.exp() * d),
            "ln" => if v > 0.0 { (v.ln(), d / v) } else { bad }, "log" => if v > 0.0 { (v.log10(), d / v / std::f64::consts::LN_10) } else { bad }, "abs" => (v.abs(), if v == 0.0 { f64::NAN } else { d * v.signum() }), _ => if v > 0.0 { (v.sqrt(), d / 2.0 / v.sqrt()) } else if v == 0.0 { (0.0, f64::NAN) } else { bad } } }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Moc { /// y' = 0
    Dung, /// xác định nhưng không có đạo hàm, như |x| tại 0
    Gay, /// không xác định: tiệm cận đứng hoặc biên hở
    Ho, /// đầu mút của tập xác định, có giá trị
    Mut }
/// Khảo sát trên khoảng `lo..hi`: các mốc xếp tăng dần.
#[derive(Clone, Debug)]
pub struct KhaoSat { pub moc: Vec<(f64, Moc)>, pub nghiem: Vec<f64>, lo: f64, hi: f64, /// tiệm cận ngang hoặc xiên: hệ số góc, tung độ gốc
    pub xien: Vec<(f64, f64)>, pub dung: Vec<f64>, pub wave: bool }
const FAR: f64 = 60.0;
fn round(v: f64) -> f64 { let r = (v * 12.0).round() / 12.0; if (v - r).abs() < 1e-7 { r } else { v } }

/// Biểu thức viết bằng LaTeX, kèm độ ưu tiên: 1 tổng, 2 tích, 3 lũy thừa, 4 thừa số.
fn tex_ex(e: &Ex) -> (String, u8) {
    let ng = |e: &Ex, k: u8| { let (s, p) = tex_ex(e); if p < k { format!("\\left({s}\\right)") } else { s } };
    match e {
        X => ("x".into(), 4), N(v) => if (v - PI).abs() < 1e-12 { ("\\pi ".into(), 4) } else if (v - EU).abs() < 1e-12 { ("e".into(), 4) } else { (format!("{v}").replace('.', "{,}"), if *v < 0.0 { 1 } else { 4 }) },
        Add(a, b) => (format!("{}+{}", ng(a, 1), ng(b, if matches!(**b, Neg(_)) { 2 } else { 1 })), 1), Sub(a, b) => (format!("{}-{}", ng(a, 1), ng(b, 2)), 1), Neg(a) => (format!("-{}", ng(a, 2)), 1),
        Mul(a, b) => { let (l, r) = (ng(a, 2), ng(b, 2)); let so = r.starts_with(|c: char| c.is_ascii_digit()) || r.starts_with("\\dfrac") && l.ends_with(|c: char| c.is_ascii_digit()); (format!("{l}{}{r}", if so { "\\cdot " } else { "" }), 2) }
        Div(a, b) => if let (F("ln", a), F("ln", b)) = (&**a, &**b) { (format!("\\log_{{{}}}{}", tex_ex(b).0, ng(a, 4)), 2) } else { (format!("\\dfrac{{{}}}{{{}}}", tex_ex(a).0, tex_ex(b).0), 2) },
        Pow(a, b) => { let m = tex_ex(b).0; if let F(f, x) = &**a { if matches!(*f, "sin" | "cos" | "tan" | "cot" | "ln" | "log") { return (format!("\\{f}^{{{m}}}{}", ng(x, 2)), 2); } } (format!("{}^{{{m}}}", ng(a, 4)), 3) }
        Can(n, a) => (format!("\\sqrt[{n}]{{{}}}", tex_ex(a).0), 4), F("sqrt", a) => (format!("\\sqrt{{{}}}", tex_ex(a).0), 4), F("abs", a) => (format!("\\left|{}\\right|", tex_ex(a).0), 4), F("exp", a) => (format!("e^{{{}}}", tex_ex(a).0), 3), F(f, a) => (format!("\\{f} {}", ng(a, 2)), 2),
    }
}
/// Bước chia tính theo π, như π/2: trả về số phần mười hai của π.
pub fn theo_pi(st: f32) -> Option<i32> { let k = st as f64 / (PI / 12.0); let r = k.round(); (r >= 1.0 && r < 1e4 && (k - r).abs() < 1e-4 * r).then_some(r as i32) }
/// Viết `k` phần mười hai của π trên một dòng, như -3π/2.
pub fn viet_pi(k: i32) -> String { if k == 0 { return "0".into(); } let (mut a, mut b) = (k.abs(), 12); while b != 0 { (a, b) = (b, a % b); } let (p, q) = (k.abs() / a, 12 / a); format!("{}{}π{}", if k < 0 { "-" } else { "" }, if p == 1 { String::new() } else { p.to_string() }, if q == 1 { String::new() } else { format!("/{q}") }) }
/// x chỉ đứng trong sin, cos, tan, cot: trục hoành nên chia theo π.
fn chi_luong_giac(e: &Ex) -> bool { fn di(e: &Ex, co: &mut bool) -> bool { match e { X => false, N(_) => true, F(f, _) if matches!(*f, "sin" | "cos" | "tan" | "cot") => { *co = true; true } F(_, a) | Neg(a) | Can(_, a) => di(a, co), Add(a, b) | Sub(a, b) | Mul(a, b) | Div(a, b) | Pow(a, b) => di(a, co) && di(b, co) } } let mut co = false; di(e, &mut co) && co }
impl Ham {
    pub fn tex(&self) -> String { tex_ex(&self.e).0 }
    pub fn tai(&self, x: f64) -> f64 { let v = run(&self.e, x).0; if v.is_finite() { v } else { f64::NAN } }
    fn dao(&self, x: f64) -> f64 { let v = run(&self.e, x).1; if v.is_finite() { v } else { f64::NAN } }
    /// Giới hạn khi x tiến về `a` từ một phía: số, hoặc vô cực kèm dấu.
    fn gan(&self, a: f64, s: f64) -> f64 { let f = |k: f64| self.tai(a + s * k * a.abs().max(1.0)); let (u, v, w) = (f(1e-4), f(1e-6), f(1e-8)); let grow = w.abs() > v.abs() + 1e-3 && v.abs() > u.abs() + 1e-3; if grow && (w.abs() > 1e2 || (w - v).abs() > 0.5 * (v - u).abs()) { f64::INFINITY * w.signum() } else { round(w) } }
    fn xa(&self, s: f64) -> Option<f64> { let f = |x: f64| run(&self.e, s * x).0; let (u, v, w) = (f(1e3), f(1e4), f(1e5)); if w.is_infinite() { return Some(w); } if w.is_nan() { let e = f(500.0); return if e.is_nan() { None } else { Some(f64::INFINITY * e.signum()) }; } if (w - v).abs() < 2e-3 && (v - u).abs() < 2e-2 { return Some((w * 1e3).round() / 1e3).map(|q| if (q - w).abs() < 1e-2 { (q * 12.0).round() / 12.0 } else { q }); } (w.abs() > v.abs() + 1e-3 && v.abs() > u.abs() + 1e-3).then_some(f64::INFINITY * w.signum()) }
    pub fn khao_sat(&self) -> KhaoSat {
        let (lo, hi) = self.doan.unwrap_or((-FAR, FAR)); let n = 12000; let st = (hi - lo) / n as f64; let x = |i: usize| if self.doan.is_some() && (i == 0 || i == n) { if i == 0 { lo } else { hi } } else { lo + st * (i as f64 + if self.doan.is_some() { 0.0 } else { 0.3719 }) };
        let mut m: Vec<(f64, Moc)> = vec![]; let (mut nghiem, mut dung) = (vec![], vec![]); let add = |m: &mut Vec<(f64, Moc)>, x: f64, k: Moc| { let x = round(x); if !m.iter().any(|q| (q.0 - x).abs() < 1e-5) { m.push((x, k)); } };
        let cut = |mut a: f64, mut b: f64, same: &dyn Fn(f64) -> bool| { for _ in 0..90 { let c = (a + b) / 2.0; if same(c) { a = c; } else { b = c; } } (a, b) }; // a luôn ở phía có tính chất
        let (mut p, mut fp, mut dp) = (x(0), self.tai(x(0)), self.dao(x(0)));
        for i in 1..=n {
            let q = x(i); let (fq, dq) = (self.tai(q), self.dao(q));
            if fp.is_nan() != fq.is_nan() { let (a, b) = if fp.is_nan() { cut(q, p, &|c| !self.tai(c).is_nan()) } else { cut(p, q, &|c| !self.tai(c).is_nan()) }; let e = round((a + b) / 2.0); let s = if fp.is_nan() { 1.0 } else { -1.0 }; let v = self.tai(e); let g = self.gan(e, s); if g.is_infinite() { dung.push(e); } add(&mut m, e, if v.is_nan() { Moc::Ho } else { Moc::Mut }); }
            else if !fp.is_nan() {
                if fp * fq <= 0.0 && fp != fq { let s = fp.signum(); let (a, b) = if fp == 0.0 { (p, p) } else if fq == 0.0 { (q, q) } else { cut(p, q, &|c| self.tai(c).signum() == s) }; if self.tai(a).abs().min(self.tai(b).abs()) < 1e-3 { let r = round((a + b) / 2.0); if !nghiem.iter().any(|q: &f64| (q - r).abs() < 1e-5) { nghiem.push(r); } } else { let e = round((a + b) / 2.0); if self.gan(e, -1.0).is_infinite() || self.gan(e, 1.0).is_infinite() { dung.push(e); } add(&mut m, e, Moc::Ho); } }
                if !dp.is_nan() && !dq.is_nan() && dp * dq <= 0.0 && dp != dq { let s = dp.signum(); let (a, b) = cut(p, q, &|c| self.dao(c).signum() == s); let e = round((a + b) / 2.0); let v = self.tai(e); if v.is_nan() || v.abs() > 1e9 || self.gan(e, 1.0).is_infinite() { dung.push(e); add(&mut m, e, Moc::Ho); } else { let d = self.dao(e); add(&mut m, e, if d.is_nan() || d.abs() > 1e-3 { Moc::Gay } else { Moc::Dung }); if v.abs() < 1e-9 && !nghiem.iter().any(|q| (q - e).abs() < 1e-5) { nghiem.push(e); } } }
                else if i > 1 && i < n { let r = self.dao(x(i + 1)); // y' chạm 0 mà không đổi dấu, như x³ tại 0
                    if dq.abs() <= dp.abs() && dq.abs() < r.abs() && dq.abs() < 0.2 && dp * r > 0.0 { let (mut a, mut b) = (p, x(i + 1)); for _ in 0..80 { let (c, d) = (a + (b - a) * 0.382, a + (b - a) * 0.618); if self.dao(c).abs() < self.dao(d).abs() { b = d; } else { a = c; } } let e = round((a + b) / 2.0); if self.dao(e).abs() < 1e-9 && !self.tai(e).is_nan() { add(&mut m, e, Moc::Dung); } } }
            }
            p = q; fp = fq; dp = dq;
        }
        // lỗ hổng một điểm mà lưới bước qua: thử các số đẹp
        for k in -240..=240 { let e = k as f64 / 4.0; if e <= lo || e >= hi || m.iter().any(|q| (q.0 - e).abs() < 1e-6) { continue; } let (l, r) = (self.tai(e - 1e-6), self.tai(e + 1e-6)); if self.tai(e).is_nan() && !l.is_nan() && !r.is_nan() { add(&mut m, e, Moc::Ho); } }
        m.sort_by(|a, b| a.0.total_cmp(&b.0)); nghiem.sort_by(f64::total_cmp); dung.sort_by(f64::total_cmp); dung.dedup_by(|a, b| (*a - *b).abs() < 1e-5); let wave = self.doan.is_none() && (m.len() > 12 || nghiem.len() > 12);
        let mut xien: Vec<(f64, f64)> = vec![]; if self.doan.is_none() && !wave { for s in [1.0, -1.0] { let f = |x: f64| self.tai(s * x); let (u, v) = (f(1e4), f(1e5)); let a = round(((v - u) / 9e4 * s * 1e5).round() / 1e5); let b = (v - a * s * 1e5) * 1.0; let b0 = f(3e4) - a * s * 3e4; if a.is_finite() && b.is_finite() && (b - b0).abs() < 2e-2 { let b = { let r = (b * 12.0).round() / 12.0; if (r - b).abs() < 2e-3 { r } else { b } }; if !xien.iter().any(|q| (q.0 - a).abs() < 1e-6 && (q.1 - b).abs() < 1e-3) { xien.push((a, b)); } } } 
            // đường thẳng hay hàm hằng thì chính nó không phải tiệm cận
            xien.retain(|(a, b)| [1.7, 3.3, -2.9, 7.1].iter().any(|&x| { let v = self.tai(x); v.is_nan() || (v - a * x - b).abs() > 1e-6 })); }
        KhaoSat { moc: m, nghiem, lo, hi, xien, dung, wave }
    }
}

// ---- viết số ----
/// Viết số cho đẹp: 3/2, √2, 1+√3, π/2, 1/e; không ra dạng nào thì hai chữ số thập phân.
pub fn so(v: f64) -> String {
    if v.is_infinite() { return if v > 0.0 { "+∞".into() } else { "-∞".into() }; } let near = |a: f64, b: f64| (a - b).abs() < 1e-7 * (1.0 + b.abs()); let neg = if v < 0.0 { "-" } else { "" }; let a = v.abs(); if near(a, 0.0) { return "0".into(); }
    for q in 1..=16 { let p = (a * q as f64).round(); if near(a, p / q as f64) { return if q == 1 { format!("{neg}{p}") } else { format!("{neg}{p}/{q}") }; } }
    let surd = |a: f64| -> Option<String> { for q in 1..=9u32 { let n = (a * q as f64).powi(2); let r = n.round(); if r < 2000.0 && r > 1.0 && near(a, r.sqrt() / q as f64) { let (mut k, mut r) = (1u32, r as u32); for d in (2..45).rev() { if r % (d * d) == 0 { r /= d * d; k *= d; } } if r == 1 { return None; } return Some(format!("{}√{r}{}", if k == 1 { String::new() } else { k.to_string() }, if q == 1 { String::new() } else { format!("/{q}") })); } } None };
    if let Some(s) = surd(a) { return format!("{neg}{s}"); }
    for q in 1..=12 { let p = (a / PI * q as f64).round(); if p > 0.0 && p < 100.0 && near(a, p * PI / q as f64) { let n = if p == 1.0 { String::new() } else { format!("{p}") }; return if q == 1 { format!("{neg}{n}π") } else { format!("{neg}{n}π/{q}") }; } }
    for k in 1..=20 { let f = k as f64; let n = if k == 1 { String::new() } else { k.to_string() }; if near(a, f * EU) { return format!("{neg}{n}e"); } if near(a, f / EU) { return format!("{neg}{k}/e"); } }
    for m in -80..=80i32 { if m == 0 || m % 4 != 0 { continue; } let w = m as f64 / 4.0; let r = v - w; if r.abs() > 40.0 { continue; } if let Some(s) = surd(r.abs()) { return format!("{}{}{s}", so(w), if r < 0.0 { "-" } else { "+" }); } }
    let r = (v * 100.0).round() / 100.0; format!("{r}").replace('.', ",")
}
fn net_chu(c: char) -> Vec<Vec<P>> {
    let arc = |cx: f32, cy: f32, rx: f32, ry: f32, a0: f32, a1: f32| -> Vec<P> { (0..=14).map(|i| { let t = (a0 + (a1 - a0) * i as f32 / 14.0).to_radians(); [cx + rx * t.cos(), cy + ry * t.sin()] }).collect() };
    match c {
        '∞' => vec![(0..=40).map(|i| { let t = i as f32 / 40.0 * std::f32::consts::TAU; let d = 1.0 + t.sin().powi(2); [0.62 + 0.58 * t.cos() / d, 0.62 + 0.72 * t.sin() * t.cos() / d] }).collect()],
        '√' => vec![vec![[0.0, 0.62], [0.14, 0.52], [0.34, 1.0], [0.62, -0.08]]], '/' => vec![vec![[0.5, -0.02], [0.05, 1.08]]], '\'' => vec![vec![[0.2, -0.02], [0.1, 0.26]]], 'π' => vec![vec![[0.02, 0.42], [0.8, 0.4]], vec![[0.25, 0.42], [0.16, 1.0]], vec![[0.58, 0.42], [0.58, 0.9], [0.72, 1.0]]],
        'e' => vec![[vec![[0.08, 0.7], [0.62, 0.68]], arc(0.35, 0.7, 0.28, 0.31, -5.0, -320.0)].concat()], '-' => vec![vec![[0.06, 0.6], [0.6, 0.6]]], c => glyph_lines(c),
    }
}
fn rong(c: char) -> f32 { match c { '1' => 0.62, ',' => 0.36, '\'' => 0.3, '/' => 0.58, '∞' => 1.32, '√' => 0.62, '-' => 0.72, _ => 0.82 } }
pub fn dai(s: &str) -> f32 { s.chars().map(rong).sum() }
/// Viết chữ, `at` là góc trên trái. Mỗi nét bút là một phần tử để tẩy được từng nét.
pub fn viet(pen: Pen, s: &str, at: P, h: f32, o: &mut Vec<Vec<Seg>>) {
    let c: Vec<char> = s.chars().collect(); let mut x = at[0];
    for (i, k) in c.iter().enumerate() { for l in net_chu(*k) { let v: Vec<P> = l.iter().map(|g| [x + g[0] * h, at[1] + g[1] * h]).collect(); o.push(ke(pen, &v, 0)); } x += rong(*k) * h; if *k == '√' { let n: f32 = c[i + 1..].iter().take_while(|c| c.is_ascii_digit()).map(|c| rong(*c)).sum(); o.push(ke(pen, &[[x, at[1] - 0.08 * h], [x + n * h, at[1] - 0.08 * h]], 0)); } }
}
/// Một nét phấn đi qua các điểm.
pub fn ke(pen: Pen, v: &[P], dash: u8) -> Vec<Seg> {
    let mut p: Vec<Pt> = vec![Pt { x: v[0][0], y: v[0][1], p: 0.5 }]; for w in v.windows(2) { let n = (dist(w[0], w[1]) / 6.0).ceil().max(1.0) as i32; for i in 1..=n { let t = i as f32 / n as f32; p.push(Pt { x: w[0][0] + (w[1][0] - w[0][0]) * t, y: w[0][1] + (w[1][1] - w[0][1]) * t, p: 0.5 }); } }
    if dash == 0 { return stroke_from(&p, pen.base, pen.feel); } let mut b = Builder::new(pen.base, pen.feel, p[0]).dashed(dash); let mut o = vec![]; for q in &p[1..] { b.push(*q, &mut o); } let t = b.tail(); if t.r[0] > 0.0 { o.push(t); } o
}

// ---- đồ thị ----
fn dep(span: f64, n: f64) -> f64 { let r = (span / n).max(1e-9); let m = 10f64.powf(r.log10().floor()); for k in [1.0, 2.0, 5.0, 10.0] { if k * m >= r * 0.999 { return k * m; } } 10.0 * m }
/// Khung vừa đủ thấy các điểm đáng chú ý: [x0, x1, y0, y1] tính theo vạch, và độ lớn mỗi vạch.
pub fn khung(v: &[(Ham, KhaoSat)]) -> ([f64; 4], [f64; 2]) {
    let (mut xs, mut ys) = (vec![0.0], vec![0.0]); for (h, k) in v { if k.wave { xs.extend([-6.5, 6.5]); for i in 0..200 { let y = h.tai(-6.5 + i as f64 * 0.065); if y.abs() < 8.0 { ys.push(y); } } continue; }
        if let Some((a, b)) = h.doan { for x in [a, b] { xs.push(x); let y = h.tai(x); if y.is_finite() { ys.push(y); } } } for (x, m) in &k.moc { if x.abs() > 40.0 { continue; } xs.push(*x); let y = h.tai(*x); if *m != Moc::Ho && y.is_finite() { ys.push(y); } } xs.extend(k.nghiem.iter().filter(|x| x.abs() < 40.0)); let y0 = h.tai(0.0); if y0.is_finite() && y0.abs() < 60.0 { ys.push(y0); } for (a, b) in &k.xien { if *a == 0.0 { ys.push(*b); } } if let ([d, ..], Some(q)) = (&k.dung[..], k.xien.first()) { let c = q.0 * d + q.1; ys.extend([c - 3.0, c + 3.0]); xs.extend([d - 3.0, d + 3.0]); } // thấy đủ hai nhánh quanh tâm đối xứng
        }
    let fit = |v: &[f64], least: f64, n: f64| { let (a, b) = v.iter().fold((0.0f64, 0.0f64), |s, x| (s.0.min(*x), s.1.max(*x))); let st = if b - a <= n { 1.0 } else { dep(b - a, n) }; let (mut a, mut b) = ((a / st - 1.6).floor(), (b / st + 1.6).ceil()); while b - a < least { a -= 1.0; if b - a < least { b += 1.0; } } (a, b, st) };
    let pi = !v.is_empty() && v.iter().all(|(h, _)| chi_luong_giac(&h.e)); let (x0, x1, sx) = if pi { let h = PI / 2.0; let q: Vec<f64> = xs.iter().map(|x| x / h).collect(); let (a, b, s) = fit(&q, 8.0, 14.0); (a, b, s * h) } else { fit(&xs, 8.0, 14.0) }; let (y0, y1, sy) = fit(&ys, 8.0, 12.0); ([x0, x1, y0, y1], [sx, sy])
}
/// Đồ thị trong hệ trục `ax`: đường cong, tiệm cận nét đứt, cực trị kèm đường gióng. `phan` như f[0] của `K::Func`.
pub fn ve(g: &Geo, ax: u32, pos: &[P], h: &Ham, k: &KhaoSat, pen: Pen, dash: u8, phan: u8) -> Vec<Vec<Seg>> {
    let f = g.frame(ax, pos); let mut o = vec![]; let (t, b) = (f[1] + 6.0, f[3] + 2.0); let at = |x: f64, y: f64| g.at_value(ax, [x as f32, y as f32], pos); let lo = g.value(ax, [f[0], 0.0], pos)[0] as f64; let hi = g.value(ax, [f[2] - 8.0, 0.0], pos)[0] as f64; let (lo, hi) = (lo.max(if h.doan.is_some() { k.lo } else { lo }), hi.min(if h.doan.is_some() { k.hi } else { hi })); if !(lo < hi) { return o; }
    // chia theo từng khoảng liên tục, hai đầu sát biên
    let mut cuts = vec![lo]; cuts.extend(k.moc.iter().filter(|m| matches!(m.1, Moc::Ho | Moc::Mut) && m.0 > lo && m.0 < hi).map(|m| m.0)); cuts.push(hi); let per = ((hi - lo) / ((f[2] - f[0]) as f64 / 3.0)).max(1e-9);
    if phan == 0 { for w in cuts.windows(2) {
        let n = ((w[1] - w[0]) / per * 1.6).ceil().max(24.0) as usize; // dày hơn ở hai đầu, nơi đường cong hay dốc đứng
        let e = (w[1] - w[0]) * 1e-7; let mut run: Vec<P> = vec![]; let mut last: Option<(f64, P)> = None; let ok = |p: &P| p[1] >= t && p[1] <= b;
        let mut close = |run: &mut Vec<P>| { if run.len() > 1 { o.push(ke(pen, run, dash)); } run.clear(); };
        for i in 0..=n { let x = if i == 0 { w[0] + e } else if i == n { w[1] - e } else { w[0] + (w[1] - w[0]) * (1.0 - (PI * i as f64 / n as f64).cos()) / 2.0 }; let y = h.tai(x); if y.is_nan() { close(&mut run); last = None; continue; } let p = at(x, y.clamp(-1e7, 1e7));
            if let Some((lx, l)) = last { if ok(&l) != ok(&p) { // cắt đúng mép khung
                let (mut a, mut c) = (lx, x); let inside = ok(&l); for _ in 0..40 { let m = (a + c) / 2.0; if ok(&at(m, h.tai(m).clamp(-1e7, 1e7))) == inside { a = m; } else { c = m; } } let q = at(a, h.tai(a).clamp(-1e7, 1e7)); let q = [q[0], q[1].clamp(t, b)]; run.push(q); if inside { close(&mut run); } } }
            if ok(&p) { run.push(p); } last = Some((x, p)); }
        close(&mut run);
    } }
    let thin = Pen { base: (pen.base * 0.55).clamp(1.0, 2.6), ..pen }; let inside = |p: P| p[0] > f[0] - 2.0 && p[0] < f[2] - 2.0 && p[1] > t && p[1] < b;
    if phan == 1 && !k.wave { for &x in &k.dung { let p = at(x, 0.0); if x != 0.0 && p[0] > f[0] && p[0] < f[2] { o.push(ke(thin, &[[p[0], t], [p[0], b]], 1)); } }
    for &(a, c) in &k.xien { if a == 0.0 && c == 0.0 { continue; } let (p, q) = (at(lo, a * lo + c), at(hi, a * hi + c)); let d = [q[0] - p[0], q[1] - p[1]]; let (mut u, mut v) = (0.0f32, 1.0f32); if d[1].abs() > 1e-3 { let (m, n) = ((t - p[1]) / d[1], (b - p[1]) / d[1]); u = u.max(m.min(n)); v = v.min(m.max(n)); } else if p[1] < t || p[1] > b { continue; } if u < v { o.push(ke(thin, &[[p[0] + d[0] * u, p[1] + d[1] * u], [p[0] + d[0] * v, p[1] + d[1] * v]], 1)); } }
    }
    if phan == 2 && !k.wave { for (x, m) in &k.moc { if *m == Moc::Ho { continue; } let y = h.tai(*x); let p = at(*x, y); if !inside(p) { continue; } let z = at(0.0, 0.0); let r = pen.base * 1.4 + 1.2; o.push(vec![Seg { a: p, b: p, r: [r, r], d: [1.0; 2] }]);
        if (p[1] - z[1]).abs() > 12.0 && (p[0] - z[0]).abs() > 12.0 { o.push(ke(thin, &[p, [p[0], z[1]]], 1)); o.push(ke(thin, &[p, [z[0], p[1]]], 1)); } } }
    // hàm dao động quá nhanh thì dừng ở mức bảng còn vẽ mượt
    let mut n = 0; o.retain_mut(|s| { s.truncate(20000usize.saturating_sub(n)); n += s.len(); !s.is_empty() }); o
}

/// Hàm và kết quả khảo sát, nhớ lại để kéo hệ trục không phải khảo sát lại mỗi khung hình.
pub fn nho(t: &str) -> Option<std::rc::Rc<(Ham, KhaoSat)>> {
    thread_local! { static M: std::cell::RefCell<std::collections::HashMap<String, Option<std::rc::Rc<(Ham, KhaoSat)>>>> = Default::default(); }
    M.with(|m| { let mut m = m.borrow_mut(); if m.len() > 200 { m.clear(); } m.entry(t.to_string()).or_insert_with(|| doc(t).ok().map(|h| { let k = h.khao_sat(); std::rc::Rc::new((h, k)) })).clone() })
}
/// Dựng nét cho một nút `K::Func`.
pub fn dung(g: &Geo, id: u32, pos: &[P], dash: u8, out: &mut Vec<Seg>) { let n = &g.n[id as usize]; let Some(q) = g.tx.get(n.i[1] as usize).and_then(|t| nho(t)) else { return }; if g.n[n.i[0] as usize].k != crate::geo::K::Axes { return; } for v in ve(g, n.i[0], pos, &q.0, &q.1, n.pen, dash, n.f[0] as u8) { out.extend(v); } }
/// Đọc khung nhìn người dùng gõ: hai dòng "x: đầu; cuối; mỗi vạch". Bỏ phần mỗi vạch thì tự chọn. Trả về khoảng x, khoảng y và bước chia.
pub fn doc_khung(t: &str) -> Result<([f64; 4], [f64; 2]), String> {
    let l: Vec<&str> = t.lines().map(str::trim).filter(|l| !l.is_empty()).collect(); if l.len() != 2 { return Err("Cần hai dòng, một cho x và một cho y".into()); } let (mut r, mut st) = ([0.0; 4], [1.0; 2]);
    for i in 0..2 { let ten = ["x", "y"][i]; let s = l[i].split_once(':').map_or(l[i], |q| q.1); let v: Option<Vec<f64>> = s.replace(',', ".").replace('−', "-").split(';').map(|q| { let q: String = q.chars().filter(|c| !c.is_whitespace()).collect(); expr(&q).map(|e| run(&e, 0.0).0).filter(|v| v.is_finite() && v.abs() < 1e6) }).collect();
        let Some(v) = v.filter(|v| v.len() == 2 || v.len() == 3) else { return Err(format!("Dòng {ten} chưa đúng, ví dụ {ten}: -3; 5; 1")) }; let (a, b) = (v[0].min(0.0), v[1].max(0.0)); if v[0] >= v[1] { return Err(format!("Khoảng {ten}: số đầu phải nhỏ hơn số cuối")); }
        let s = v.get(2).copied().unwrap_or(if b - a <= 16.0 && b - a >= 3.0 { 1.0 } else { dep(b - a, 12.0) }); if s <= 0.0 || (b - a) / s > 60.0 { return Err(format!("Độ chia trục {ten} phải dương và không quá 60 vạch")); } r[2 * i] = a; r[2 * i + 1] = b; st[i] = s; }
    Ok((r, st))
}

// ---- bảng biến thiên ----
/// Lập bảng biến thiên, góc trên trái tại `at`. Lỗi khi hàm lặp vô hạn (sin, cos) mà chưa cho đoạn xét.
pub fn bang(h: &Ham, k: &KhaoSat, at: P, pen: Pen) -> Result<(Vec<Vec<Seg>>, P), &'static str> {
    if k.wave { return Err("Hàm tuần hoàn: thêm đoạn xét, ví dụ [0; 2π]"); } let mut o = vec![]; let line = Pen { base: (pen.base * 0.7).clamp(1.2, 3.0), ..pen }; let txt = Pen { base: (pen.base * 0.85).clamp(1.3, 3.2), ..pen };
    // cột: đầu trái, các mốc, đầu phải
    let mut c: Vec<(f64, Option<Moc>)> = vec![]; if let Some((a, b)) = h.doan { c.push((a, if h.tai(a).is_nan() { Some(Moc::Ho) } else { Some(Moc::Mut) })); c.extend(k.moc.iter().filter(|m| m.0 > a + 1e-6 && m.0 < b - 1e-6).map(|m| (m.0, Some(m.1)))); c.push((b, if h.tai(b).is_nan() { Some(Moc::Ho) } else { Some(Moc::Mut) })); }
    else { c.push((f64::NEG_INFINITY, None)); c.extend(k.moc.iter().map(|m| (m.0, Some(m.1)))); c.push((f64::INFINITY, None)); }
    let test = |a: f64, b: f64| { let x = if a.is_infinite() && b.is_infinite() { 0.713 } else if a.is_infinite() { b - 1.37 } else if b.is_infinite() { a + 1.37 } else { a + (b - a) * 0.4713 }; let d = h.dao(x); if h.tai(x).is_nan() { None } else { Some(if d.abs() < 1e-12 { 0 } else if d > 0.0 { 1i32 } else { -1 }) } };
    let mut sign: Vec<Option<i32>> = c.windows(2).map(|w| test(w[0].0, w[1].0)).collect(); // ngoài tập xác định ở hai đầu thì bỏ hẳn cột
    while sign.first() == Some(&None) && c.len() > 2 { sign.remove(0); c.remove(0); } while sign.last() == Some(&None) && c.len() > 2 { sign.pop(); c.pop(); } if sign.iter().all(|s| s.is_none()) { return Err("Tập xác định rỗng"); }
    let ch = 27.0; let lab = |x: f64| so(x); let side: f32 = 78.0; let n = c.len(); let val = |i: usize, s: f64| -> f64 { let x = c[i].0; if x.is_infinite() { h.xa(x.signum()).unwrap_or(f64::NAN) } else if c[i].1 == Some(Moc::Ho) { h.gan(x, s) } else { h.tai(x) } };
    let half: Vec<f32> = (0..n).map(|i| { let a = dai(&lab(c[i].0)) * ch / 2.0; let e = dai(&so(val(i, 1.0))).max(dai(&so(val(i, -1.0)))) * ch; (if c[i].1 == Some(Moc::Ho) { e + 16.0 } else { e / 2.0 }).max(a) + 12.0 }).collect();
    let mut cx = vec![at[0] + side + half[0]]; for i in 1..n { cx.push(cx[i - 1] + half[i - 1] + half[i] + 74.0); } let right = cx[n - 1] + half[n - 1]; let (y1, y2, y3) = (at[1] + 50.0, at[1] + 100.0, at[1] + 100.0 + 150.0);
    for y in [y1, y2] { o.push(ke(line, &[[at[0], y], [right, y]], 0)); } o.push(ke(line, &[[at[0] + side, at[1]], [at[0] + side, y3]], 0)); let mid = |s: &str, x: f32, y: f32, o: &mut Vec<Vec<Seg>>| viet(txt, s, [x - dai(s) * ch / 2.0, y - ch / 2.0], ch, o);
    viet(txt, "x", [at[0] + 26.0, at[1] + 8.0], ch, &mut o); viet(txt, "y'", [at[0] + 26.0, y1 + 8.0], ch, &mut o); viet(txt, "y", [at[0] + 26.0, y2 + 58.0], ch, &mut o);
    let (top, low, ctr) = (y2 + 26.0, y3 - 24.0, (y2 + y3) / 2.0); // vị trí giá trị: đầu mũi tên lên ở trên, xuống ở dưới
    let lv = |i: usize, left: bool| -> f32 { let (l, r) = (if i > 0 { sign[i - 1] } else { None }, sign.get(i).copied().flatten()); let one = if left { l } else { r }; let hole = c[i].1 == Some(Moc::Ho); match (hole, l, r) { (false, Some(a), Some(b)) if a == b && a != 0 => ctr, (false, Some(a), Some(_)) if a != 0 => if a > 0 { top } else { low }, _ => { let s = one.or(if hole { None } else if left { r.map(|v| -v) } else { l.map(|v| -v) }); match (s, left) { (Some(1), true) | (Some(-1), false) => top, (Some(-1), true) | (Some(1), false) => low, _ => ctr } } } };
    for i in 0..n {
        mid(&lab(c[i].0), cx[i], at[1] + 25.0, &mut o); let (hl, hr) = (i > 0 && sign[i - 1].is_some(), i < n - 1 && sign[i].is_some());
        match c[i].1 {
            Some(Moc::Ho) => { for d in [-3.5, 3.5] { o.push(ke(line, &[[cx[i] + d, y1 + 2.0], [cx[i] + d, y3]], 0)); } for (on, s) in [(hl, -1.0f64), (hr, 1.0)] { if on { let t = so(val(i, s)); let w = dai(&t) * ch; let y = lv(i, s < 0.0); viet(txt, &t, [if s < 0.0 { cx[i] - 12.0 - w } else { cx[i] + 12.0 }, y - ch / 2.0], ch, &mut o); } } }
            m => { match m { Some(Moc::Dung) => mid("0", cx[i], y1 + 25.0, &mut o), Some(Moc::Gay) => for d in [-3.5, 3.5] { o.push(ke(line, &[[cx[i] + d, y1 + 8.0], [cx[i] + d, y2 - 8.0]], 0)); }, _ => {} } mid(&so(val(i, 1.0)), cx[i], lv(i, hl), &mut o); }
        }
    }
    for i in 0..n - 1 {
        let gap = |j: usize, s: f64| { let w = dai(&so(val(j, s))) * ch; 9.0 + if c[j].1 == Some(Moc::Ho) { 12.0 + w } else { w / 2.0 } }; let (a, b) = (cx[i] + gap(i, 1.0), cx[i + 1] - gap(i + 1, -1.0));
        match sign[i] { None => { let m = ((cx[i + 1] - cx[i] - 20.0) / 13.0) as i32; for j in 1..m { let x = cx[i] + 10.0 + j as f32 * 13.0; o.push(ke(Pen { base: line.base * 0.6, ..line }, &[[x, y1 + 5.0], [x - 9.0, y3]], 0)); } }
            Some(s) => { let m = (cx[i] + cx[i + 1]) / 2.0; if s != 0 { mid(if s > 0 { "+" } else { "-" }, m, y1 + 25.0, &mut o); } else { mid("0", m, y1 + 25.0, &mut o); } let (p, q) = ([a, lv(i, false)], [b, lv(i + 1, true)]); let l = dist(p, q).max(1.0); let u = [(p[0] - q[0]) / l, (p[1] - q[1]) / l]; o.push(ke(line, &[p, q], 0)); let w = |t: f32| { let (sn, cs) = t.sin_cos(); [q[0] + (u[0] * cs - u[1] * sn) * 15.0, q[1] + (u[0] * sn + u[1] * cs) * 15.0] }; o.push(ke(line, &[w(0.42), q, w(-0.42)], 0)); } }
    }
    o.retain(|s| !s.is_empty()); Ok((o, [right - at[0], y3 - at[1]]))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn f(s: &str) -> Ham { doc(s).unwrap_or_else(|e| panic!("{s}: {e}")) }
    #[test] fn pi_axes() { assert_eq!(viet_pi(-18), "-3π/2"); assert_eq!(viet_pi(12), "π"); assert_eq!(theo_pi(std::f32::consts::FRAC_PI_2), Some(6)); assert_eq!(theo_pi(1.0), None); let k = |t: &str| { let h = doc(t).unwrap(); let k = h.khao_sat(); khung(&[(h, k)]).1[0] }; assert!((k("2sin(x-π/3)+1") - PI / 2.0).abs() < 1e-9); assert_eq!(k("x+sin x"), 1.0); assert_eq!(k("x^2"), 1.0); assert!(theo_pi(doc_khung("x: -2π; 2π; π/2\ny: -2; 2").unwrap().1[0] as f32).is_some()); }
    #[test] fn reads_formulas() {
        for (s, x, y) in [("y = x^3 - 3x + 2", 2.0, 4.0), ("f(x)=(2x+1)/(x-1)", 3.0, 3.5), ("-x²+4", 3.0, -5.0), ("sin2x", 0.5, 1f64.sin()), ("2sin x + 1", 0.5, 2.0 * 0.5f64.sin() + 1.0), ("sin²x", 0.7, 0.7f64.sin().powi(2)), ("√(x+1)", 3.0, 2.0), ("sqrt(4-x^2)", 0.0, 2.0), ("|x-2|", 0.0, 2.0), ("2|x|-1", -3.0, 5.0), ("e^-x", 1.0, (-1f64).exp()), ("x·e^x", 1.0, EU), ("ln x", EU, 1.0), ("2^x", 3.0, 8.0), ("0,5x", 4.0, 2.0), ("1/2x^2", 4.0, 8.0), ("x(x-1)(x+2)", 2.0, 8.0), ("cos(pi x)", 1.0, -1.0), ("xsinx", 1.0, 1f64.sin()), ("√x", 9.0, 3.0), ("2√x", 9.0, 6.0), ("log100x", 1.0, 2.0), ("log_(2)(x)", 8.0, 3.0), ("log_2 x + 1", 8.0, 4.0), ("log_(1/2)(x)", 4.0, -2.0), ("√[3](x)", -8.0, -2.0), ("2√[4](x)-1", 16.0, 3.0), ("abs(x-3)", 1.0, 2.0), ("((x^(2)+1)/(x-1))", 3.0, 5.0), ("lg x", 100.0, 2.0)] { let v = f(s).tai(x); assert!((v - y).abs() < 1e-9, "{s} tại {x}: {v} chứ không phải {y}"); }
        assert_eq!(f("y = sin x [0; 2π]").doan, Some((0.0, 2.0 * PI))); assert_eq!(f("y=sinx[0;((π)/(2))]").doan, Some((0.0, PI / 2.0))); assert_eq!(f("y=x^2 x∈[-1;3]").doan, Some((-1.0, 3.0))); for bad in ["", "y=", "x+", "2x+3y", "x = 3", "sin", "(x+1", "|x", "x^2 [3;1]", "√[1](x)", "((x)/(□))", "log_()x"] { assert!(doc(bad).is_err(), "{bad}"); }
    }
    #[test] fn derivative_matches() { for s in ["x^3-3x", "(x^2+1)/(x-3)", "sin(x^2)", "e^(2x)", "ln(x+5)", "√(x+4)", "x^x", "tan x", "|x-9|", "2^x/x"] { let h = f(s); let x = 1.234; let d = (h.tai(x + 1e-6) - h.tai(x - 1e-6)) / 2e-6; assert!((d - h.dao(x)).abs() < 1e-5 * (1.0 + d.abs()), "{s}"); } }
    fn moc(s: &str) -> Vec<(String, Moc)> { f(s).khao_sat().moc.iter().map(|m| (so(m.0), m.1)).collect() }
    #[test] fn studies_school_functions() {
        use Moc::*; let w = |v: &[(&str, Moc)]| v.iter().map(|q| (q.0.to_string(), q.1)).collect::<Vec<_>>();
        assert_eq!(moc("x^3-3x+2"), w(&[("-1", Dung), ("1", Dung)])); assert_eq!(moc("x^3"), w(&[("0", Dung)])); assert_eq!(moc("x^4-2x^2"), w(&[("-1", Dung), ("0", Dung), ("1", Dung)])); assert_eq!(moc("(2x+1)/(x-1)"), w(&[("1", Ho)])); assert_eq!(moc("1/x^2"), w(&[("0", Ho)]));
        assert_eq!(moc("(x^2+x+2)/(x+1)"), { let k = moc("(x^2+x+2)/(x+1)"); assert_eq!(k.len(), 3); assert_eq!(k[0].0, "-1-√2"); assert_eq!(k[2].0, "-1+√2"); k }); assert_eq!(moc("√(4-x^2)"), w(&[("-2", Mut), ("0", Dung), ("2", Mut)])); assert_eq!(moc("ln x"), w(&[("0", Ho)])); assert_eq!(moc("x*e^x"), w(&[("-1", Dung)])); assert_eq!(moc("|x-2|"), w(&[("2", Gay)])); assert_eq!(moc("x^3-6x+1"), w(&[("-√2", Dung), ("√2", Dung)])); assert_eq!(moc("2x+1"), w(&[])); assert_eq!(moc("(x^2-1)/(x-1)"), w(&[("1", Ho)]));
        let k = f("(2x+1)/(x-1)").khao_sat(); assert_eq!((k.xien, k.dung), (vec![(0.0, 2.0)], vec![1.0])); let k = f("(x^2+x+2)/(x+1)").khao_sat(); assert_eq!((k.xien, k.dung), (vec![(1.0, 0.0)], vec![-1.0])); assert!(f("x^3-3x").khao_sat().xien.is_empty() && f("2x+1").khao_sat().xien.is_empty()); assert!(f("(x^2-1)/(x-1)").khao_sat().dung.is_empty()); assert_eq!(f("ln x").khao_sat().dung, vec![0.0]); assert_eq!(f("x^3-3x+2").khao_sat().nghiem, vec![-2.0, 1.0]); assert!(f("sin x").khao_sat().wave && f("tan x").khao_sat().wave);
        assert_eq!(f("ln x").gan(0.0, 1.0), f64::NEG_INFINITY); assert_eq!(f("(2x+1)/(x-1)").gan(1.0, -1.0), f64::NEG_INFINITY); assert_eq!(f("(2x+1)/(x-1)").xa(1.0), Some(2.0)); assert_eq!(f("x^3-3x").xa(-1.0), Some(f64::NEG_INFINITY)); assert_eq!(f("x*e^x").xa(-1.0), Some(0.0)); assert_eq!(f("ln x").xa(1.0), Some(f64::INFINITY)); assert_eq!(f("e^x").xa(1.0), Some(f64::INFINITY)); assert_eq!(f("√x").xa(1.0), Some(f64::INFINITY));
    }
    #[test] fn writes_nice_numbers() { for (v, s) in [(3.0, "3"), (-1.5, "-3/2"), (2f64.sqrt(), "√2"), (-(12f64.sqrt()), "-2√3"), (3f64.sqrt() / 2.0, "√3/2"), (1.0 + 3f64.sqrt(), "1+√3"), (PI / 2.0, "π/2"), (1.0 / EU, "1/e"), (0.123456, "0,12"), (0.0, "0"), (f64::INFINITY, "+∞")] { assert_eq!(so(v), s); } }
    const PEN: Pen = Pen { color: 13, base: 3.0, feel: crate::Feel { contrast: 0.6, direction: false, kind: 0 } };
    #[test] fn curve_lies_on_the_function() {
        for s in ["x^3-3x+2", "(2x+1)/(x-1)", "√(4-x^2)", "sin x", "tan x", "ln x", "1/x^2", "e^x", "x^2 [-1;2]", "100x^2", "|x-2|"] {
            let h = f(s); let k = h.khao_sat(); let (r, st) = khung(&[(h.clone(), k.clone())]); let mut g = Geo::default(); let u = 55.0f32; let ax = crate::geo::axes_at(&mut g, crate::geo::Snap::New(crate::geo::K::Free, [0; 4], [900.0, 900.0]), [r[0] as f32 * u, -r[3] as f32 * u], [r[1] as f32 * u, -r[2] as f32 * u], u, [st[0] as f32, st[1] as f32], PEN); let pos = g.eval(); let fr = g.frame(ax, &pos);
            let v = ve(&g, ax, &pos, &h, &k, PEN, 0, 0); assert!(!v.is_empty(), "{s}"); let mut n = 0;
            for q in v.iter().filter(|q| q.len() > 1).flatten() { assert!(q.a[0] >= fr[0] - 1.0 && q.a[0] <= fr[2] + 1.0 && q.a[1] >= fr[1] - 1.0 && q.a[1] <= fr[3] + 2.5, "{s} tràn khung {:?} {fr:?}", q.a); assert!(dist(q.a, q.b) < 40.0, "{s}: nối ngang qua chỗ gián đoạn"); let e = (-300..=300).map(|j| { let x = g.value(ax, [q.a[0] + j as f32 * 0.02, 0.0], &pos)[0] as f64; let y = h.tai(x); if y.is_nan() { 1e9 } else { dist(q.a, g.at_value(ax, [x as f32, y as f32], &pos)) } }).fold(1e9f32, f32::min); assert!(e < 8.0, "{s}: lệch {e} tại {:?}", q.a); n += 1; } assert!(n > 20, "{s}"); assert!(ve(&g, ax, &pos, &h, &k, PEN, 1, 0).len() < 160);
        }
    }
    /// Dời gốc O, đổi khung, đổi vạch: đồ thị vẫn đi qua đúng các điểm của hàm số và không tràn khung. Xóa hệ trục thì đồ thị mất theo.
    #[test] fn graph_follows_its_axes() {
        use crate::geo::{axes_at, Snap, K}; let mut g = Geo::default(); let ax = axes_at(&mut g, Snap::New(K::Free, [0; 4], [900.0, 900.0]), [-440.0, -440.0], [440.0, 440.0], 55.0, [1.0, 1.0], PEN); let id = g.func(ax, "x^2-2x", 0, PEN).unwrap(); assert_eq!(id.len(), 2); assert!(g.func(ax, "x+", 0, PEN).is_none());
        for (o, f, u, st) in [([700.0, 1100.0], [460.0, 460.0, 1340.0, 1340.0], 55.0, [1.0, 1.0]), ([900.0, 900.0], [400.0, 500.0, 1500.0, 1000.0], 80.0, [1.0, 5.0]), ([600.0, 800.0], [580.0, 300.0, 1400.0, 1300.0], 30.0, [0.5, 2.0])] {
            let d = g.set_axes(ax, o, f, u, st); assert!(id.iter().all(|i| d[*i as usize])); let pos = g.eval(); assert_eq!(g.frame(ax, &pos), f); let mut v = vec![]; g.build(id[0], &pos, &mut v); assert!(v.len() > 20);
            for s in &v { let p = s.a; assert!(p[0] >= f[0] - 1.0 && p[0] <= f[2] + 1.0 && p[1] >= f[1] - 1.0 && p[1] <= f[3] + 2.5); let q = g.value(ax, p, &pos); let y = q[0] * q[0] - 2.0 * q[0]; let slope = (2.0 * q[0] - 2.0).abs() * st[0] / st[1]; assert!((y - q[1]).abs() / st[1] * u < 4.0 + 1.5 * slope, "{q:?} {y}"); } }
        g.n[ax as usize].vis = false; g.orphan(); assert!(id.iter().all(|i| !g.n[*i as usize].vis));
        assert_eq!(doc_khung("x: -3; 5\ny: -10; 40"), Ok(([-3.0, 5.0, -10.0, 40.0], [1.0, 5.0]))); assert_eq!(doc_khung("x: 1; 4; 0,5\ny: -1; 1; 1/2").unwrap(), ([0.0, 4.0, -1.0, 1.0], [0.5, 0.5])); for b in ["", "x: 1;2", "x: 5; 1\ny: 0; 1", "x: 0; 1000; 1\ny: 0;5", "x: a;b\ny: 0;1", "x: 0;4;0\ny: 0;4"] { assert!(doc_khung(b).is_err(), "{b}"); }
    }
    #[test] fn tables_for_school_functions() { for s in ["x^3-3x+2", "x^4-2x^2+1", "(2x+1)/(x-1)", "(x^2+x+2)/(x+1)", "√(x^2-1)", "ln x", "x^3", "|x-2|", "2x+1", "5", "sin x [0;2π]", "x*e^x"] { let h = f(s); let (v, size) = bang(&h, &h.khao_sat(), [200.0, 200.0], PEN).unwrap_or_else(|e| panic!("{s} {e}")); assert!(v.len() > 10 && size[0] > 200.0 && size[0] < 1900.0, "{s} {size:?}"); } assert!(bang(&f("sin x"), &f("sin x").khao_sat(), [0.0; 2], PEN).is_err()); }
}
