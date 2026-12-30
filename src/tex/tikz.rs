//! Hình TikZ thường gặp trong đề: đường, cung, đồ thị, điểm có tên, tkz-euclide, trục pgfplots.
//! Chỉ dựng nét và nhãn. Gặp lệnh lạ thì vẽ phần hiểu được và báo lại qua `Pic::odd`.
use super::{commas, In, P as Tex};
use std::collections::HashMap;

type P2 = [f32; 2];
#[derive(Clone, Debug, PartialEq)]
pub struct Stroke { pub l: Vec<P2>, /// 0 liền, 1 đứt, 2 chấm
    pub dash: u8, pub hi: bool }
#[derive(Clone, Debug, PartialEq)]
pub struct Label { pub at: P2, /// phía đặt chữ so với điểm: -1, 0, 1
    pub side: [i8; 2], pub t: Vec<In>, /// 0 không khung, 1 khung chữ nhật, 2 khung tròn, 3 nền che nét phía sau, 4 chữ hoa cân giữa theo chiều cao
    pub frame: u8, pub hi: bool }
/// Hình đã dựng, đơn vị cm, trục y hướng lên.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Pic { pub lines: Vec<Stroke>, pub dots: Vec<(P2, bool)>, pub labels: Vec<Label>, pub odd: bool, /// viết chung dòng với chữ, y = 0 ngang tầm giữa chữ hoa
    pub run: bool }

#[derive(Clone, Copy)]
struct Xf { x: P2, y: P2, z: P2, o: P2 }
impl Xf {
    fn v(&self, p: P2) -> P2 { [self.x[0] * p[0] + self.y[0] * p[1], self.x[1] * p[0] + self.y[1] * p[1]] }
    fn at(&self, p: P2) -> P2 { add(self.o, self.v(p)) }
    fn mul(&mut self, a: P2, b: P2) { let (x, y) = (self.v(a), self.v(b)); self.x = x; self.y = y; self.z = add(self.v([0.0; 2]), self.z); }
}
fn add(a: P2, b: P2) -> P2 { [a[0] + b[0], a[1] + b[1]] }
fn sub(a: P2, b: P2) -> P2 { [a[0] - b[0], a[1] - b[1]] }
fn mul(a: P2, k: f32) -> P2 { [a[0] * k, a[1] * k] }
fn mix(a: P2, b: P2, k: f32) -> P2 { add(a, mul(sub(b, a), k)) }
fn len(a: P2) -> f32 { a[0].hypot(a[1]) }
fn dot(a: P2, b: P2) -> f32 { a[0] * b[0] + a[1] * b[1] }
fn pol(a: f32, r: f32) -> P2 { let (s, c) = a.to_radians().sin_cos(); [r * c, r * s] }
fn ang(a: P2) -> f32 { a[1].atan2(a[0]).to_degrees() }
fn meet(a: P2, b: P2, c: P2, d: P2) -> Option<P2> { let (u, v) = (sub(b, a), sub(d, c)); let k = u[0] * v[1] - u[1] * v[0]; if k.abs() < 1e-7 { return None; } let w = sub(c, a); Some(add(a, mul(u, (w[0] * v[1] - w[1] * v[0]) / k))) }
fn foot(p: P2, a: P2, b: P2) -> P2 { let u = sub(b, a); add(a, mul(u, dot(sub(p, a), u) / dot(u, u).max(1e-9))) }

#[derive(Clone, Copy, Default)]
struct Sty { dash: u8, hi: bool, head: [bool; 2], draw: bool, hatch: bool, /// tô kín: chấm nhỏ thành điểm đặc
    solid: bool, white: bool, smooth: bool, wavy: u8 }
struct Node { side: [i8; 2], pos: Option<f32>, frame: u8, labels: Vec<([i8; 2], String)>, fill: bool, hi: bool, at: Option<P2> }

struct T<'a, 'b> { p: Tex, t: &'a mut Tex, v: HashMap<String, String>, c: &'b mut HashMap<String, P2>, named: HashMap<String, Vec<Vec<P2>>>, m: Xf, s: Sty, o: Pic, dom: [f32; 2], n: usize, var: String, clip: Option<[P2; 2]>, last: Vec<P2>, fuel: usize, /// đang đo khoảng giá trị của trục pgfplots
    probe: Option<[f32; 2]> }

/// Đọc nội dung `tikzpicture`. None nếu không ra được nét nào.
pub(super) fn read(t: &mut Tex, raw: &str) -> Option<Pic> {
    let mut c = HashMap::new(); let p = t.sub(raw); let mut q = T { p, t, v: HashMap::new(), c: &mut c, named: HashMap::new(), m: Xf { x: [1.0, 0.0], y: [0.0, 1.0], z: [-0.385, -0.385], o: [0.0; 2] }, s: Sty::default(), o: Pic::default(), dom: [-5.0, 5.0], n: 60, var: "x".into(), clip: None, last: vec![], fuel: 0, probe: None };
    if let Some(o) = q.p.opt() { q.opts(&o); } q.exec(); let o = q.o; let fine = o.lines.iter().flat_map(|l| &l.l).chain(o.labels.iter().map(|l| &l.at)).all(|p| p[0].is_finite() && p[1].is_finite() && len(*p) < 1e5); if fine && (!o.lines.is_empty() || o.labels.len() > 1) { Some(o) } else { None }
}
const COLORS: [&str; 14] = ["red", "blue", "green", "magenta", "orange", "violet", "cyan", "purple", "teal", "brown", "pink", "olive", "lime", "yellow"];
fn colored(s: &str) -> bool { let b = s.split('!').next().unwrap_or(""); COLORS.iter().any(|c| b.ends_with(c)) }
fn side(k: &str) -> Option<[i8; 2]> { Some(match k { "above" => [0, 1], "below" => [0, -1], "left" => [-1, 0], "right" => [1, 0], "above left" | "left above" => [-1, 1], "above right" | "right above" => [1, 1], "below left" | "left below" => [-1, -1], "below right" | "right below" => [1, -1], "center" => [0, 0], _ => return None }) }
fn from_angle(a: f32) -> [i8; 2] { let p = pol(a, 1.0); [if p[0].abs() < 0.383 { 0 } else { p[0].signum() as i8 }, if p[1].abs() < 0.383 { 0 } else { p[1].signum() as i8 }] }
fn cat(v: &[P2], closed: bool) -> Vec<P2> {
    let n = v.len(); if n < 3 { return v.to_vec(); } let g = |i: isize| if closed { v[i.rem_euclid(n as isize) as usize] } else { v[i.clamp(0, n as isize - 1) as usize] }; let mut o = vec![v[0]];
    for i in 0..(if closed { n } else { n - 1 }) as isize { let (a, b, c, d) = (g(i - 1), g(i), g(i + 1), g(i + 2)); let (p, q) = (add(b, mul(sub(c, a), 0.18)), sub(c, mul(sub(d, b), 0.18))); bez(b, p, q, c, &mut o); } o
}
fn bez(a: P2, b: P2, c: P2, d: P2, o: &mut Vec<P2>) { for i in 1..=16 { let t = i as f32 / 16.0; let u = 1.0 - t; let k = [u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t]; o.push([k[0] * a[0] + k[1] * b[0] + k[2] * c[0] + k[3] * d[0], k[0] * a[1] + k[1] * b[1] + k[2] * c[1] + k[3] * d[1]]); } }

/// Tính biểu thức kiểu pgfmath: góc theo độ, `r` đổi radian sang độ, có đơn vị cm, mm, pt.
struct Ev<'a> { s: Vec<char>, i: usize, v: &'a HashMap<String, String>, depth: u8 }
impl Ev<'_> {
    fn ws(&mut self) { while self.s.get(self.i).is_some_and(|c| c.is_whitespace() || *c == '{' || *c == '}') { self.i += 1; } }
    fn eat(&mut self, c: char) -> bool { self.ws(); if self.s.get(self.i) == Some(&c) { self.i += 1; true } else { false } }
    fn sum(&mut self) -> Option<f32> { let mut a = self.prod()?; loop { if self.eat('+') { a += self.prod()?; } else if self.eat('-') { a -= self.prod()?; } else { return Some(a); } } }
    fn prod(&mut self) -> Option<f32> { let mut a = self.sign()?; loop { if self.eat('*') { a *= self.sign()?; } else if self.eat('/') { a /= self.sign()?; } else { return Some(a); } } }
    fn sign(&mut self) -> Option<f32> { if self.eat('-') { return Some(-self.sign()?); } if self.eat('+') { return self.sign(); } self.pow() }
    fn pow(&mut self) -> Option<f32> { let a = self.atom()?; if self.eat('^') { let b = self.sign()?; return Some(if a < 0.0 && (b * 3.0).round() as i32 == 1 && (b - 1.0 / 3.0).abs() < 0.01 { -(-a).powf(b) } else if b.fract() == 0.0 { a.powi(b as i32) } else { a.powf(b) }); } Some(a) }
    fn atom(&mut self) -> Option<f32> {
        self.ws(); self.depth += 1; if self.depth > 90 { return None; } let c = *self.s.get(self.i)?; let r = if c == '(' { self.i += 1; let a = self.sum()?; if !self.eat(')') { return None; } a }
        else if c.is_ascii_digit() || c == '.' { let a = self.i; while self.s.get(self.i).is_some_and(|c| c.is_ascii_digit() || *c == '.') { self.i += 1; } self.s[a..self.i].iter().collect::<String>().parse().ok()? }
        else if c == '\\' || c.is_ascii_alphabetic() {
            if c == '\\' { self.i += 1; } let a = self.i; while self.s.get(self.i).is_some_and(|c| c.is_ascii_alphabetic() || (*c == '_')) { self.i += 1; } let n: String = self.s[a..self.i].iter().collect();
            if let Some(v) = self.v.get(&n) { Ev { s: v.chars().collect(), i: 0, v: self.v, depth: self.depth }.all()? } else if n == "pi" { std::f32::consts::PI } else if n == "e" { std::f32::consts::E } else {
                let mut a = vec![]; if self.eat('(') { loop { a.push(self.sum()?); if !self.eat(',') { break; } } if !self.eat(')') { return None; } } else { a.push(self.atom()?); } let x = *a.first()?; let r = x.to_radians();
                match n.as_str() { "sin" => r.sin(), "cos" => r.cos(), "tan" => r.tan(), "cot" => 1.0 / r.tan(), "sqrt" => x.sqrt(), "exp" => x.exp(), "ln" => x.ln(), "log" => if a.len() > 1 { x.ln() } else { x.log10() }, "logten" => x.log10(), "abs" => x.abs(), "deg" => x.to_degrees(), "rad" => r, "asin" => x.asin().to_degrees(), "acos" => x.acos().to_degrees(), "atan" => x.atan().to_degrees(), "pow" => x.powf(*a.get(1)?), "min" => a.iter().copied().fold(f32::MAX, f32::min), "max" => a.iter().copied().fold(f32::MIN, f32::max), "int" | "floor" => x.floor(), "round" => x.round(), "ceil" => x.ceil(), "sinh" => x.sinh(), "cosh" => x.cosh(), "tanh" => x.tanh(), "atan2" => x.atan2(*a.get(1)?).to_degrees(), "mod" => x % *a.get(1)?, "veclen" => x.hypot(*a.get(1)?), _ => return None }
            }
        } else { return None };
        self.depth -= 1; self.ws(); let u = |k: usize| self.s.get(self.i + k).copied().unwrap_or(' ');
        let (n, k) = match (u(0), u(1)) { ('c', 'm') => (2, 1.0), ('m', 'm') => (2, 0.1), ('p', 't') => (2, 0.03515), ('e', 'x') if u(2) != 'p' => (2, 0.15), ('e', 'm') => (2, 0.35), ('i', 'n') => (2, 2.54), ('r', c) if !c.is_ascii_alphabetic() => (1, 57.29578), _ => (0, 1.0) }; self.i += n; Some(r * k)
    }
    fn all(&mut self) -> Option<f32> { let a = self.sum()?; self.ws(); if self.i >= self.s.len() { Some(a) } else { None } }
}
/// Tách theo `c` ở ngoài mọi ngoặc.
fn split(s: &str, c: char) -> Vec<String> { let mut o = vec![String::new()]; let mut d = 0; for q in s.chars() { match q { '(' | '{' | '[' => d += 1, ')' | '}' | ']' => d -= 1, _ => {} } if q == c && d == 0 { o.push(String::new()); } else { o.last_mut().unwrap().push(q); } } o }
fn bare(s: &str) -> &str { let t = s.trim(); if let Some(q) = t.strip_prefix('{').and_then(|q| q.strip_suffix('}')) { let mut d = 0; if q.chars().all(|c| { if c == '{' { d += 1 } if c == '}' { d -= 1 } d >= 0 }) { return q.trim(); } } t }

impl T<'_, '_> {
    fn num(&self, s: &str) -> Option<f32> { Ev { s: s.chars().collect(), i: 0, v: &self.v, depth: 0 }.all().filter(|v| v.is_finite()) }
    /// Thay biến của \foreach vào chữ.
    fn fill(&self, s: &str) -> String { let mut o = String::new(); let b: Vec<char> = s.chars().collect(); let mut i = 0; while i < b.len() { if b[i] == '\\' { let mut j = i + 1; while j < b.len() && b[j].is_ascii_alphabetic() { j += 1; } let n: String = b[i + 1..j].iter().collect(); if j > i + 1 { if let Some(v) = self.v.get(&n) { o.push_str(v); i = j; continue; } } o.extend(&b[i..j.max(i + 2).min(b.len())]); i = j.max(i + 2); continue; } o.push(b[i]); i += 1; } o }
    fn odd(&mut self, n: &str) { self.o.odd = true; if !n.is_empty() { self.t.d.unknown.insert(format!("\\{n}")); } }

    // ---- tọa độ ----
    fn name(&self, s: &str) -> Option<P2> { let s = self.fill(s); let s = s.trim(); if let Some(p) = self.c.get(s) { return Some(*p); } let (a, b) = s.rsplit_once('.')?; let p = *self.c.get(a)?; Some(if let Ok(d) = b.parse::<f32>() { add(p, pol(d, 0.2)) } else { p }) }
    fn coord(&self, s: &str) -> Option<P2> {
        let mut s = s.trim(); let mut by = [0.0; 2]; if s.starts_with('[') { let e = s.find(']')?; for kv in commas(&s[1..e]) { if let Some((k, v)) = kv.split_once('=') { match k.trim() { "xshift" => by[0] = self.num(v)?, "yshift" => by[1] = self.num(v)?, "shift" => by = self.vec(bare(v))?, _ => {} } } } s = s[e + 1..].trim(); } if let Some(q) = s.strip_prefix("axis cs:") { s = q.trim(); }
        if let Some(q) = s.strip_prefix('$').and_then(|q| q.strip_suffix('$')) { return self.calc(q).map(|p| add(p, by)); }
        if let Some(q) = s.strip_prefix("intersection of") { let (a, b) = q.split_once(" and ")?; let l = |s: &str| -> Option<(P2, P2)> { let (a, b) = s.split_once("--")?; let g = |s: &str| { let s = s.trim(); let s = s.strip_prefix('(').and_then(|s| s.strip_suffix(')')).unwrap_or(s); self.coord(s) }; Some((g(a)?, g(b)?)) }; let (a, b) = (l(a)?, l(b)?); return meet(a.0, a.1, b.0, b.1); }
        for (k, f) in [("|-", false), ("-|", true)] { if let Some((a, b)) = s.split_once(k) { let g = |s: &str| { let s = s.trim(); let s = s.strip_prefix('(').and_then(|s| s.strip_suffix(')')).unwrap_or(s); self.coord(s) }; let (a, b) = (g(a)?, g(b)?); return Some(if f { [b[0], a[1]] } else { [a[0], b[1]] }); } }
        let v = split(s, ','); if v.len() > 1 { return self.vec(&format!("({s})")).map(|p| add(self.m.o, add(p, by))); }
        let v = split(s, ':'); if v.len() == 2 { return self.vec(&format!("({s})")).map(|p| add(self.m.o, add(p, by))); } self.name(s).map(|p| add(p, by))
    }
    /// Vectơ viết dạng (x,y), (x,y,z) hoặc (góc:dài), đã nhân phép biến hình.
    fn vec(&self, s: &str) -> Option<P2> {
        let s = s.trim(); let s = s.strip_prefix('(').and_then(|s| s.strip_suffix(')')).unwrap_or(s); let v = split(s, ','); if v.len() >= 2 { let (x, y) = (self.num(&v[0])?, self.num(&v[1])?); let z = v.get(2).map_or(Some(0.0), |z| self.num(z))?; return Some(add(self.m.v([x, y]), mul(self.m.z, z))); }
        let v = split(s, ':'); if v.len() == 2 { let r = split(&v[1].replace(" and ", "&"), '&'); let a = self.num(&v[0])?; let p = pol(a, 1.0); let x = self.num(&r[0])?; let y = r.get(1).map_or(Some(x), |y| self.num(y))?; return Some(self.m.v([p[0] * x, p[1] * y])); } self.name(s).map(|p| sub(p, self.m.o))
    }
    /// $(A)!0.5!(B)$, $(A)!(C)!(B)$, $(A)+2*(1,0)$, $(A)!2cm!90:(B)$.
    fn calc(&self, s: &str) -> Option<P2> {
        let b: Vec<char> = s.chars().collect(); let mut i = 0; let mut sum: Option<P2> = None; let mut sg = 1.0;
        let group = |i: &mut usize| -> Option<String> { while b.get(*i).is_some_and(|c| c.is_whitespace()) { *i += 1; } if b.get(*i) != Some(&'(') { return None; } let a = *i + 1; let mut d = 0; while *i < b.len() { if b[*i] == '(' { d += 1; } if b[*i] == ')' { d -= 1; if d == 0 { *i += 1; return Some(b[a..*i - 1].iter().collect()); } } *i += 1; } None };
        loop {
            while b.get(i).is_some_and(|c| c.is_whitespace()) { i += 1; } if i >= b.len() { return sum; } if b[i] == '+' { sg = 1.0; i += 1; } else if b[i] == '-' { sg = -1.0; i += 1; } while b.get(i).is_some_and(|c| c.is_whitespace()) { i += 1; }
            // hệ số đứng trước dấu *: có thể là số hay cả một ngoặc
            let mut k = 1.0; let mut j = i; let mut d = 0; while j < b.len() { match b[j] { '(' | '{' => d += 1, ')' | '}' => d -= 1, '*' if d == 0 => break, '!' | '+' | '-' if d == 0 && j > i => { j = b.len(); break; } _ => {} } j += 1; } let mut scaled = false; if j < b.len() && b[j + 1..].iter().find(|c| !c.is_whitespace()) == Some(&'(') { if let Some(v) = self.num(&b[i..j].iter().collect::<String>()) { k = v; i = j + 1; scaled = true; } }
            let g = group(&mut i)?; let first = sum.is_none(); let lit = split(&g, ',').len() > 1 || split(&g, ':').len() == 2; let mut p = if (!first || scaled) && lit && !g.trim().starts_with('$') { self.vec(&g)? } else { self.coord(&g)? };
            loop {
                while b.get(i).is_some_and(|c| c.is_whitespace()) { i += 1; } if b.get(i) != Some(&'!') { break; } i += 1; while b.get(i).is_some_and(|c| c.is_whitespace()) { i += 1; } let a = i; if b.get(i) == Some(&'(') { let mut j = i; let g = group(&mut j)?; let mut q = j; while b.get(q).is_some_and(|c| c.is_whitespace()) { q += 1; } if b.get(q) == Some(&'!') { if let Some(c) = self.coord(&g) { i = q + 1; let (_, e) = self.turned(&b, &mut i)?; p = foot(c, p, e); continue; } } }
                let mut d = 0; while i < b.len() && !(b[i] == '!' && d == 0) { match b[i] { '(' | '{' => d += 1, ')' | '}' => d -= 1, _ => {} } i += 1; } let t: String = b[a..i].iter().collect(); if i >= b.len() { return None; } i += 1; let (r, e) = self.turned(&b, &mut i)?; let mut u = sub(e, p); if r != 0.0 { let q = pol(r, 1.0); u = [u[0] * q[0] - u[1] * q[1], u[0] * q[1] + u[1] * q[0]]; }
                let v = self.num(&t)?; p = if ["cm", "mm", "pt"].iter().any(|x| t.trim().ends_with(x)) { add(p, mul(u, v / len(u).max(1e-6))) } else { add(p, mul(u, v)) };
            }
            sum = Some(add(sum.unwrap_or([0.0; 2]), mul(p, sg * k))); sg = 1.0;
        }
    }
    /// Đọc `90:(B)` hoặc `(B)`.
    fn turned(&self, b: &[char], i: &mut usize) -> Option<(f32, P2)> { let a = *i; while *i < b.len() && b[*i] != '(' { *i += 1; } let r: String = b[a..*i].iter().collect(); let r = r.trim().trim_end_matches(':'); let r = if r.is_empty() { 0.0 } else { self.num(r)? }; let a = *i; let mut d = 0; while *i < b.len() { if b[*i] == '(' { d += 1; } if b[*i] == ')' { d -= 1; if d == 0 { *i += 1; break; } } *i += 1; } let g: String = b[a + 1..(*i).max(a + 2) - 1].iter().collect(); Some((r, self.coord(&g)?)) }

    // ---- tùy chọn ----
    fn opts(&mut self, o: &str) {
        for kv in commas(o) { let kv = kv.trim(); let (k, v) = match kv.split_once('=') { Some((k, v)) if !k.contains(['>', '-']) || k.trim() == ">" => (k.trim(), Some(bare(v))), _ => (kv, None) };
            let n = |s: &T, v: Option<&str>| v.and_then(|v| s.num(v));
            match k {
                "scale" => if let Some(s) = n(self, v) { self.m.mul([s, 0.0], [0.0, s]); self.m.z = mul(self.m.z, s); }, "xscale" => if let Some(s) = n(self, v) { self.m.mul([s, 0.0], [0.0, 1.0]); }, "yscale" => if let Some(s) = n(self, v) { self.m.mul([1.0, 0.0], [0.0, s]); },
                "rotate" => if let Some(a) = n(self, v) { self.m.mul(pol(a, 1.0), pol(a + 90.0, 1.0)); }, "xshift" => if let Some(a) = n(self, v) { self.m.o = self.m.at([a, 0.0]); }, "yshift" => if let Some(a) = n(self, v) { self.m.o = self.m.at([0.0, a]); },
                "shift" => if let Some(p) = v.and_then(|v| self.vec(v)) { self.m.o = add(self.m.o, p); }, "rotate around" => if let Some((a, c)) = v.and_then(|v| v.split_once(':')).and_then(|(a, c)| Some((self.num(a)?, self.vec(c)?))) { let c = add(self.m.o, c); let d = sub(self.m.o, c); let q = pol(a, 1.0); self.m.o = add(c, [d[0] * q[0] - d[1] * q[1], d[0] * q[1] + d[1] * q[0]]); self.m.mul(pol(a, 1.0), pol(a + 90.0, 1.0)); },
                "x" | "y" | "z" => if let Some(v) = v { let p = if v.contains(['(', ':']) { self.vec(v) } else { self.num(v).map(|s| if k == "x" { self.m.v([s, 0.0]) } else { self.m.v([0.0, s]) }) }; if let Some(p) = p { match k { "x" => self.m.x = p, "y" => self.m.y = p, _ => self.m.z = p } } },
                "dashed" | "densely dashed" | "loosely dashed" | "dash pattern" | "dash dot" | "dashdotted" | "loosely dashdotted" | "densely dashdotted" => self.s.dash = 1, "dotted" | "densely dotted" | "loosely dotted" => self.s.dash = 2, "solid" => self.s.dash = 0,
                "draw" | "color" => { self.s.draw |= k == "draw"; if let Some(v) = v { self.s.hi = colored(v); if v == "none" { self.s.draw = false; } } } "fill" => { let c = v.unwrap_or(""); if c == "white" { self.s.white = true; self.s.solid = false; self.s.hatch = false; } else if c != "none" { self.s.solid = true; self.s.hatch = c != "black"; } } "pattern" => self.s.hatch = v != Some("none"), "smooth" | "smooth cycle" => self.s.smooth = true,
                "domain" => if let Some((a, b)) = v.and_then(|v| v.split_once(':')).and_then(|(a, b)| Some((self.num(a)?, self.num(b)?))) { self.dom = [a, b]; }, "samples" => if let Some(k) = n(self, v) { self.n = (k as usize).clamp(2, 400); }, "variable" => self.var = v.unwrap_or("x").trim_start_matches('\\').into(),
                "decorate" => self.s.wavy = self.s.wavy.max(1), "decoration" => { let v = v.unwrap_or(""); self.s.wavy = if v.contains("brace") { if v.contains("mirror") { 3 } else { 2 } } else if ["coil", "zigzag", "snake", "wave"].iter().any(|k| v.contains(k)) { 4 } else { 0 }; }
                "white" => self.s.white = true, "black" => self.s.hi = false, "name path" | "name path global" | "name intersections" => {}
                _ if v.is_none() && k.contains('-') && !k.contains("line") => { let (a, b) = k.split_once('-').unwrap(); let t = |s: &str| s.contains(['>', '<']) || s.to_lowercase().contains("stealth") || s.to_lowercase().contains("latex") || s.contains("To") || s.contains("triangle"); self.s.head = [t(a), t(b)]; }
                _ if v.is_none() && colored(k) => self.s.hi = true, _ => {}
            } }
    }
    fn node_opts(&self, o: &str) -> Node {
        let mut n = Node { side: [0, 0], pos: None, frame: 0, labels: vec![], fill: false, hi: false, at: None }; let mut circle = false; let mut draw = false;
        for kv in commas(o) { let (k, v) = kv.split_once('=').map_or((kv.trim(), None), |(k, v)| (k.trim(), Some(bare(v)))); if let Some(s) = side(k) { n.side = [if s[0] != 0 { s[0] } else { n.side[0] }, if s[1] != 0 { s[1] } else { n.side[1] }]; continue; }
            match k { "midway" => n.pos = Some(0.5), "near start" => n.pos = Some(0.25), "near end" => n.pos = Some(0.75), "very near start" | "at start" => n.pos = Some(0.05), "very near end" | "at end" => n.pos = Some(1.0), "pos" => n.pos = v.and_then(|v| self.num(v)), "circle" => circle = true, "circ" => { circle = true; n.fill = true; } "ocirc" => { circle = true; draw = true; } "draw" => draw = v != Some("none"), "fill" => { n.fill = v != Some("white") && v != Some("none"); if v == Some("white") { n.frame = 3; } }
                "anchor" => n.side = match v.unwrap_or("") { "north" => [0, -1], "south" => [0, 1], "west" => [1, 0], "east" => [-1, 0], "north west" => [1, -1], "north east" => [-1, -1], "south west" => [1, 1], "south east" => [-1, 1], a => a.parse::<f32>().map_or([0, 0], |a| from_angle(a + 180.0)) }, "shift" => n.at = v.and_then(|v| self.vec(v)),
                "label" => if let Some(v) = v { let v = v.trim(); let v = if v.starts_with('[') { v.split_once(']').map_or(v, |q| q.1) } else { v }; let (d, t) = match split(v, ':') { q if q.len() > 1 => (q[0].trim().to_string(), v[q[0].len() + 1..].to_string()), _ => ("above".into(), v.to_string()) }; let d = side(&self.fill(&d)).or_else(|| self.num(&d).map(from_angle)).unwrap_or([0, 1]); n.labels.push((d, bare(&t).to_string())); }, _ if colored(k) || matches!(k, "color" | "text") && v.is_some_and(colored) => n.hi = true, _ => {} } }
        if draw { n.frame = if circle { 2 } else { 1 }; } n
    }

    // ---- đưa nét ra ----
    fn emit(&mut self, l: &[P2], s: &Sty) {
        if l.len() < 2 { return; } if let Some(r) = &mut self.probe { for p in l { r[0] = r[0].min(p[1]); r[1] = r[1].max(p[1]); } return; }
        for l in self.clipped(l) { let n = l.len(); let tot: f32 = l.windows(2).map(|w| len(sub(w[1], w[0]))).sum(); let k = 0.2f32.min(tot * 0.4); let mut heads = vec![]; for (on, tip) in [(s.head[0], 0), (s.head[1], n - 1)] { if on && tot > 1e-3 { let t = l[tip]; let mut b = t; for i in 1..n { b = if tip == 0 { l[i] } else { l[n - 1 - i] }; if len(sub(b, t)) > k * 0.8 { break; } } let a = ang(sub(b, t)); heads.push(vec![add(t, pol(a - 24.0, k)), t, add(t, pol(a + 24.0, k))]); } }
            self.o.lines.push(Stroke { l, dash: s.dash, hi: s.hi }); for l in heads { self.o.lines.push(Stroke { l, dash: 0, hi: s.hi }); } }
    }
    fn clipped(&self, l: &[P2]) -> Vec<Vec<P2>> {
        let Some([a, b]) = self.clip else { return vec![l.to_vec()] }; let mut o: Vec<Vec<P2>> = vec![]; let mut open = false;
        for w in l.windows(2) { let d = sub(w[1], w[0]); let (mut t0, mut t1) = (0.0f32, 1.0f32); let mut ok = true; for k in 0..2 { if d[k].abs() < 1e-9 { ok &= w[0][k] >= a[k] - 1e-4 && w[0][k] <= b[k] + 1e-4; } else { let (u, v) = ((a[k] - w[0][k]) / d[k], (b[k] - w[0][k]) / d[k]); t0 = t0.max(u.min(v)); t1 = t1.min(u.max(v)); } } if !ok || t0 > t1 { open = false; continue; }
            if !open || t0 > 0.0 { o.push(vec![mix(w[0], w[1], t0)]); } o.last_mut().unwrap().push(mix(w[0], w[1], t1)); open = t1 >= 1.0; } o.retain(|l| l.len() > 1); o
    }
    fn hatch(&mut self, polys: &[Vec<P2>], hi: bool) {
        let all: Vec<P2> = polys.iter().flatten().copied().collect(); if all.len() < 3 { return; } let f = |p: P2| p[1] - p[0]; let (lo, hi2) = all.iter().fold((f32::MAX, f32::MIN), |a, p| (a.0.min(f(*p)), a.1.max(f(*p)))); let step = ((hi2 - lo) / 60.0).max(0.34); let mut c = lo + step * 0.5;
        while c < hi2 { let mut x: Vec<f32> = vec![]; for p in polys { for i in 0..p.len() { let (a, b) = (p[i], p[(i + 1) % p.len()]); let (u, v) = (f(a) - c, f(b) - c); if (u > 0.0) != (v > 0.0) { x.push(mix(a, b, u / (u - v))[0]); } } } x.sort_by(f32::total_cmp); for w in x.chunks_exact(2) { if w[1] - w[0] > 0.04 { for l in self.clipped(&[[w[0], w[0] + c], [w[1], w[1] + c]]) { self.o.lines.push(Stroke { l, dash: 0, hi }); } } } c += step; }
    }
    fn say(&mut self, at: P2, side: [i8; 2], t: &str, frame: u8, hi: bool) { if self.probe.is_some() { return; } let t = self.fill(t); if t.trim().is_empty() { return; } let t = self.t.inl(t.trim()); if !t.is_empty() { self.o.labels.push(Label { at, side, t, frame, hi }); } }
    fn put_dot(&mut self, p: P2, full: bool) { if self.probe.is_none() && self.clip.is_none_or(|c| p[0] > c[0][0] - 0.1 && p[0] < c[1][0] + 0.1 && p[1] > c[0][1] - 0.1 && p[1] < c[1][1] + 0.1) && !self.o.dots.contains(&(p, full)) { self.o.dots.push((p, full)); } }
    fn put_node(&mut self, n: &Node, at: P2, t: &str) { let at = add(at, n.at.unwrap_or([0.0; 2])); let empty = bare(t).is_empty(); if empty && (n.fill || n.frame == 2) { self.put_dot(at, n.fill); } let hi = n.hi || self.s.hi; self.say(at, n.side, t, n.frame, hi); for (d, t) in &n.labels { self.say(at, *d, t, 0, hi); } }

    // ---- chạy lệnh ----
    fn exec(&mut self) {
        while self.p.i < self.p.s.len() {
            self.fuel += 1; if self.fuel > 60_000 || self.o.lines.len() > 20_000 { self.odd(""); return; } self.p.ws(); let Some(c) = self.p.peek() else { return }; if c != '\\' { self.p.i += 1; continue; } self.p.i += 1; let n = self.p.name();
            match n.as_str() {
                "draw" | "path" | "fill" | "filldraw" | "shade" | "shadedraw" | "pattern" | "clip" | "node" | "coordinate" | "pic" | "useasboundingbox" => { let r = self.stmt(); self.path(&n, &r); }
                "foreach" => self.foreach(),
                "def" => { self.p.ws(); if self.p.peek() == Some('\\') { self.p.i += 1; } let k = self.p.name(); let v = self.p.arg(); let v = self.fill(&v); self.v.insert(k, v); }
                "pgfmathsetmacro" | "pgfmathtruncatemacro" | "pgfmathsetlengthmacro" => { let k = self.p.arg(); let e = self.p.arg(); let k = k.trim().trim_start_matches('\\').to_string(); match self.num(&e) { Some(v) => { let v = if n.contains("trunc") { v.trunc() } else { v }; self.v.insert(k, format!("{v}")); } None => self.odd(&n) } }
                "begin" => { let e = self.p.arg(); let r = self.p.body(&e); match e.as_str() { "scope" => { let (m, s, c, d) = (self.m, self.s, self.clip, self.dom); self.inner(&r, true); self.m = m; self.s = s; self.clip = c; self.dom = d; } "axis" => self.axis(&r), _ => self.odd(&e) } }
                "end" => { self.p.arg(); } "tikzset" | "usetikzlibrary" | "pgfplotsset" | "tkzSetUpPoint" | "tkzSetUpLine" | "tkzSetUpLabel" | "tikzstyle" | "tkzInit" | "tkzClip" => { while self.p.opt().is_some() || self.p.try_arg().is_some() {} }
                "footnotesize" | "small" | "scriptsize" | "tiny" | "normalsize" | "large" | "centering" | "bfseries" | "boldmath" | "" => {}
                _ if n.starts_with("tkz") => self.tkz(&n), _ => if !self.p.expand(&n) { self.odd(&n); while self.p.opt().is_some() || self.p.try_arg().is_some() {} }
            }
        }
    }
    fn inner(&mut self, r: &str, opts: bool) { let q = self.t.sub(r); let q = Tex { mac: self.p.mac.clone(), ..q }; let old = std::mem::replace(&mut self.p, q); if opts { if let Some(o) = self.p.opt() { self.opts(&o); } } self.exec(); self.p = old; }
    /// Phần còn lại của lệnh, tới dấu chấm phẩy ngoài ngoặc nhọn.
    fn stmt(&mut self) -> String { let a = self.p.i; let mut d = 0; while let Some(c) = self.p.peek() { match c { '{' => d += 1, '}' => d -= 1, ';' if d <= 0 => { let r = self.p.s[a..self.p.i].iter().collect(); self.p.i += 1; return r; } '\\' => self.p.i += 1, _ => {} } self.p.i += 1; } self.p.i = self.p.i.min(self.p.s.len()); self.p.s[a..self.p.i].iter().collect() }
    fn foreach(&mut self) {
        let mut names = vec![]; let mut count = None; loop { self.p.ws(); match self.p.peek() { Some('\\') => { self.p.i += 1; names.push(self.p.name()); } Some('/') | Some(',') => self.p.i += 1, Some('[') => { let o = self.p.opt().unwrap_or_default(); for kv in commas(&o) { if let Some(("count", v)) = kv.split_once('=').map(|(a, b)| (a.trim(), b)) { count = Some(v.split_whitespace().next().unwrap_or("").trim_start_matches('\\').to_string()); } } } _ => break } }
        self.p.ws(); if self.p.at("in") { self.p.i += 2; } self.p.ws(); let l = if self.p.peek() == Some('\\') { self.p.i += 1; let n = self.p.name(); self.v.get(&n).cloned().unwrap_or_default() } else { self.p.arg() }; let l = self.fill(&l); let raw: Vec<String> = commas(&l).into_iter().map(|s| s.trim().to_string()).collect(); let mut v: Vec<String> = vec![];
        for (i, s) in raw.iter().enumerate() { if s != "..." { v.push(s.clone()); continue; } let (Some(a), Some(e)) = (v.last().and_then(|a| self.num(a)), raw.get(i + 1).and_then(|e| self.num(e))) else { self.odd("foreach"); continue }; let st = if v.len() > 1 { v.get(v.len() - 2).and_then(|b| self.num(b)).map_or(1.0, |b| a - b) } else if e < a { -1.0 } else { 1.0 }; let mut k = 1.0; while st != 0.0 && (a + st * k - e) * st.signum() < -1e-4 * st.abs().max(1.0) && v.len() < 3000 { v.push(format!("{}", ((a + st * k) * 1e4).round() / 1e4)); k += 1.0; } }
        self.p.ws(); let body = if self.p.peek() == Some('{') { self.p.arg() } else { let a = self.p.i; let mut q = String::new(); // một lệnh, có thể là \foreach lồng nhau
            while self.p.at("\\foreach") { self.p.i += 8; while self.p.peek().is_some_and(|c| c != '{') { self.p.i += 1; } self.p.arg(); self.p.ws(); if self.p.peek() == Some('{') { self.p.arg(); q = self.p.s[a..self.p.i].iter().collect(); break; } } if q.is_empty() { self.stmt(); q = self.p.s[a..self.p.i].iter().collect(); } q };
        let keep = self.v.clone(); for (i, s) in v.iter().enumerate() { if self.fuel > 60_000 { break; } let q = split(s, '/'); for (k, n) in names.iter().enumerate() { let x = q.get(k).or(q.last()).map(|s| bare(s).to_string()).unwrap_or_default(); self.v.insert(n.clone(), x); } if let Some(c) = &count { self.v.insert(c.clone(), format!("{}", i + 1)); } self.inner(&body, false); } self.v = keep;
    }
    fn path(&mut self, cmd: &str, r: &str) {
        let (m0, s0, d0, n0, v0) = (self.m, self.s, self.dom, self.n, self.var.clone()); let mut q = self.t.sub(r); let mut names = String::new(); let mut isect = String::new();
        self.s.draw = matches!(cmd, "draw" | "filldraw" | "shadedraw"); self.s.head = if cmd == "draw" { self.s.head } else { [false; 2] }; if matches!(cmd, "fill" | "filldraw" | "shade" | "shadedraw") { self.s.solid = true; } if cmd == "pattern" { self.s.hatch = true; }
        let node_like = matches!(cmd, "node" | "coordinate" | "pic"); let mut near: Option<(P2, P2)> = None; let mut subs: Vec<Vec<P2>> = vec![vec![]]; let mut round: Vec<(P2, f32)> = vec![]; let mut cur = self.m.o; let mut wait: Vec<(Node, String)> = vec![]; let mut colorful = matches!(cmd, "fill");
        if !node_like { while let Some(o) = q.opt() { for kv in commas(&o) { if let Some((k, v)) = kv.split_once('=') { if k.trim().starts_with("name path") { names = self.fill(bare(v)); } if k.trim() == "name intersections" { isect = self.fill(bare(v)); } } } self.opts(&o); if cmd == "fill" || cmd == "filldraw" { for kv in commas(&o) { let k = kv.trim(); if k == "white" { self.s.solid = false; self.s.hatch = false; self.s.white = true; colorful = false; } else if (colored(k) || k.contains("gray") || k.contains('!')) && !k.contains('=') { self.s.hatch = true; } } } } }
        if colorful && !self.s.white { self.s.hatch = true; }
        if !isect.is_empty() { self.isect(&isect); }
        if node_like { q.s.splice(..0, format!("{cmd} ").chars()); q.i = 0; }
        let mut join: u8 = 0; // 1 nối thẳng, 2 |-, 3 -|, 4 cong theo góc, 5 cung bend
        let (mut bend, mut outin) = (0.0f32, None::<(f32, f32)>); let mut ctrl: Vec<P2> = vec![]; let mut from = cur; let mut part: Option<Vec<(String, String)>> = None;
        macro_rules! bad { ($s:expr) => {{ self.odd($s); break; }}; }
        while q.i < q.s.len() {
            q.ws(); let Some(c) = q.peek() else { break };
            if c == '(' || c == '+' {
                let mut rel = 0; while q.peek() == Some('+') { rel += 1; q.i += 1; } q.ws(); if q.peek() != Some('(') { bad!("path"); } let g = q.group('(', ')'); let p = if rel > 0 { self.vec(&g).map(|v| add(cur, v)) } else { self.coord(&g) }; let Some(p) = p else { bad!("path") };
                from = cur; if let Some(kv) = part.take() { if self.probe.is_none() { let mut c = super::mach::draw(cur, p, &kv); if c.odd { self.o.odd = true; } self.o.lines.append(&mut c.lines); for (a, f) in c.dots { self.put_dot(a, f); } for (a, s, t) in c.text { self.say(a, s, &t, 0, false); } } subs.push(vec![p]); }
                else if join == 0 { subs.push(vec![p]); } else { let l = subs.last_mut().unwrap(); if l.is_empty() { l.push(cur); } match join { 2 => { l.push([cur[0], p[1]]); l.push(p); } 3 => { l.push([p[0], cur[1]]); l.push(p); } 6 => { let (a, b) = (ctrl[0], ctrl.get(1).copied().unwrap_or(ctrl[0])); bez(cur, a, b, p, l); }
                    4 | 5 => { let u = sub(p, cur); let k = len(u) * 0.3915; let a = ang(u); let (o, i) = outin.unwrap_or((a + bend, a + 180.0 - bend)); bez(cur, add(cur, pol(o, k)), add(p, pol(i, k)), p, l); } _ => l.push(p) } }
                near = None; if rel > 0 && join == 0 && len(sub(p, cur)) < 0.75 && self.s.wavy == 0 { near = Some((cur, sub(p, cur))); } join = 0; if rel == 1 { let keep = cur; for (n, t) in wait.drain(..) { let at = mix(keep, p, n.pos.unwrap_or(0.5)); self.put_node(&n, at, &t); } cur = p; } else { for (n, t) in std::mem::take(&mut wait) { let at = self.along(subs.last().unwrap(), from, p, n.pos.unwrap_or(0.5)); self.put_node(&n, at, &t); } cur = p; } continue;
            }
            if c == '[' { let o = q.opt().unwrap_or_default(); self.opts(&o); continue; }
            if c == '$' || c == '}' || c == '{' || c == ',' { q.i += 1; continue; }
            if q.at("--") { q.i += 2; join = 1; q.ws(); if q.at("cycle") { q.i += 5; let l = subs.last_mut().unwrap(); if let Some(a) = l.first().copied() { from = cur; l.push(a); cur = a; for (n, t) in std::mem::take(&mut wait) { let at = mix(from, a, n.pos.unwrap_or(0.5)); self.put_node(&n, at, &t); } } join = 0; } else if q.at("plot") { join = 7; } continue; }
            if q.at("|-") { q.i += 2; join = 2; continue; } if q.at("-|") { q.i += 2; join = 3; continue; }
            if q.at("..") { q.i += 2; q.ws(); if q.at("controls") { q.i += 8; ctrl.clear(); loop { q.ws(); let mut rel = false; while q.peek() == Some('+') { rel = true; q.i += 1; } if q.peek() != Some('(') { break; } let g = q.group('(', ')'); let Some(p) = (if rel { self.vec(&g).map(|v| add(cur, v)) } else { self.coord(&g) }) else { break }; ctrl.push(p); q.ws(); if q.at("and") { q.i += 3; } else { break; } } if ctrl.is_empty() { bad!("path"); } q.ws(); if q.at("..") { q.i += 2; } q.ws(); if q.at("cycle") { q.i += 5; let l = subs.last_mut().unwrap(); if let Some(a) = l.first().copied() { let (u, v) = (ctrl[0], ctrl.get(1).copied().unwrap_or(ctrl[0])); bez(cur, u, v, a, l); cur = a; } join = 0; } else { join = 6; } } continue; }
            if !c.is_ascii_alphabetic() { if c == '\\' { q.i += 1; let n = q.name(); if n == "foreach" { bad!("foreach"); } if let Some(v) = self.v.get(&n).cloned() { q.s.splice(..q.i, v.chars()); q.i = 0; } else if !q.expand(&n) { self.odd(&n); } continue; } q.i += 1; continue; }
            let w = q.name(); match w.as_str() {
                "cycle" => { let l = subs.last_mut().unwrap(); if let Some(a) = l.first().copied() { l.push(a); cur = a; } join = 0; }
                "circle" | "ellipse" => { let (mut a, mut b) = (0.0, 0.0); let o = q.opt(); q.ws(); if q.peek() == Some('(') { let g = q.group('(', ')').replace(" and ", "&"); let v = split(&g, '&'); a = self.num(&v[0]).unwrap_or(0.0); b = v.get(1).map_or(Some(a), |b| self.num(b)).unwrap_or(a); } else if let Some(o) = &o { for kv in commas(o) { if let Some((k, v)) = kv.split_once('=') { let v = self.num(bare(v)).unwrap_or(0.0); match k.trim() { "radius" => { a = v; b = v; } "x radius" => a = v, "y radius" => b = v, _ => {} } } } } if a <= 0.0 { bad!("circle"); }
                    if a <= 0.13 { round.push((cur, a)); } else { subs.push((0..=72).map(|i| { let p = pol(i as f32 * 5.0, 1.0); add(cur, self.m.v([p[0] * a, p[1] * b])) }).collect()); subs.push(vec![cur]); } }
                "arc" => { let (mut s, mut e, mut a, mut b) = (0.0, 0.0, 1.0, None); let mut delta = None; let o = q.opt(); q.ws(); if q.peek() == Some('(') { let g = q.group('(', ')').replace(" and ", "&"); let v = split(&g, ':'); if v.len() < 3 { bad!("arc"); } s = self.num(&v[0]).unwrap_or(0.0); e = self.num(&v[1]).unwrap_or(0.0); let r = split(&v[2], '&'); a = self.num(&r[0]).unwrap_or(1.0); b = r.get(1).and_then(|r| self.num(r)); } else if let Some(o) = &o { for kv in commas(o) { if let Some((k, v)) = kv.split_once('=') { let v = self.num(bare(v)).unwrap_or(0.0); match k.trim() { "start angle" => s = v, "end angle" => e = v, "delta angle" => delta = Some(v), "radius" | "x radius" => a = v, "y radius" => b = Some(v), _ => {} } } } } if let Some(d) = delta { e = s + d; } let b = b.unwrap_or(a);
                    let k = ((e - s).abs() / 5.0).ceil().clamp(2.0, 400.0) as usize; let f = |t: f32| { let p = pol(t, 1.0); self.m.v([p[0] * a, p[1] * b]) }; let c = sub(cur, f(s)); let l = subs.last_mut().unwrap(); if l.last() != Some(&cur) { l.clear(); l.push(cur); } for i in 1..=k { l.push(add(c, f(s + (e - s) * i as f32 / k as f32))); } from = cur; cur = *l.last().unwrap(); }
                "rectangle" => { q.ws(); let mut rel = false; while q.peek() == Some('+') { rel = true; q.i += 1; } if q.peek() != Some('(') { bad!("rectangle"); } let g = q.group('(', ')'); let Some(p) = (if rel { self.vec(&g).map(|v| add(cur, v)) } else { self.coord(&g) }) else { bad!("rectangle") }; let (x, y) = (self.m.x, self.m.y); let k = x[0] * y[1] - x[1] * y[0]; let d = sub(p, cur); let u = if k.abs() > 1e-9 { mul(x, (d[0] * y[1] - d[1] * y[0]) / k) } else { [d[0], 0.0] }; subs.push(vec![cur, add(cur, u), p, sub(p, u), cur]); cur = p; subs.push(vec![p]); }
                "grid" => { let mut st = [1.0f32; 2]; if let Some(o) = q.opt() { for kv in commas(&o) { if let Some((k, v)) = kv.split_once('=') { let v = self.num(bare(v)).unwrap_or(1.0).abs().max(0.05); match k.trim() { "step" => st = [v; 2], "xstep" => st[0] = v, "ystep" => st[1] = v, _ => {} } } } } q.ws(); if q.peek() != Some('(') { bad!("grid"); } let g = q.group('(', ')'); let Some(p) = self.coord(&g) else { bad!("grid") }; let sx = [len(self.m.x) * st[0], len(self.m.y) * st[1]]; let (a, b) = ([cur[0].min(p[0]), cur[1].min(p[1])], [cur[0].max(p[0]), cur[1].max(p[1])]); let s = Sty { dash: 2, hi: false, ..Default::default() }; for k in 0..2 { let o = self.m.o[k]; let mut i = ((a[k] - o) / sx[k] - 1e-3).ceil(); while o + i * sx[k] <= b[k] + 1e-3 && self.o.lines.len() < 4000 { let v = o + i * sx[k]; self.emit(&if k == 0 { [[v, a[1]], [v, b[1]]] } else { [[a[0], v], [b[0], v]] }, &s); i += 1.0; } } cur = p; }
                "node" | "coordinate" => { let mut o = String::new(); let mut name = String::new(); let mut at = None; loop { q.ws(); match q.peek() { Some('[') => { o.push_str(&q.opt().unwrap_or_default()); o.push(','); } Some('(') => { let g = q.group('(', ')'); name = self.fill(&g).trim().into(); } _ if q.at("at") => { q.i += 2; q.ws(); if q.peek() != Some('(') { break; } let g = q.group('(', ')'); at = self.coord(&g); if at.is_none() { self.odd(&w); } } _ => break } }
                    if ["ground"].iter().any(|k| o.split(',').any(|o| o.trim() == *k)) { let c = at.unwrap_or(cur); for (w, y) in [(0.28, 0.25), (0.18, 0.34), (0.08, 0.43)] { self.o.lines.push(Stroke { l: vec![[c[0] - w, c[1] - y], [c[0] + w, c[1] - y]], dash: 0, hi: false }); } self.o.lines.push(Stroke { l: vec![c, [c[0], c[1] - 0.25]], dash: 0, hi: false }); }
                    let t = if w == "node" { q.arg() } else { String::new() }; let mut n = self.node_opts(&self.fill_opts(&o)); if matches!(self.s.wavy, 2 | 3) { n.at = Some([n.side[0] as f32 * 0.25, n.side[1] as f32 * 0.25]); } let along = n.pos.is_some() || join > 0; if let Some(p) = at { cur = p; } if !name.is_empty() { let p = if at.is_none() && n.pos.is_some() { self.along(subs.last().unwrap(), from, cur, n.pos.unwrap()) } else { cur }; self.c.insert(name, p); } if join > 0 && at.is_none() { wait.push((n, t)); } else { let p = if along && at.is_none() { self.along(subs.last().unwrap(), from, cur, n.pos.unwrap_or(1.0)) } else { cur };
                        // nhãn đặt cách điểm một quãng ngắn: chữ trên bảng to hơn trên giấy nên neo theo hướng cho khỏi đè điểm
                        match near { Some((c, v)) if n.side == [0, 0] && at.is_none() && n.pos.is_none() && matches!(n.frame, 0 | 3) => { n.side = from_angle(ang(v)); self.put_node(&n, c, &t); } _ => self.put_node(&n, p, &t) } } }
                "to" | "edge" => { join = 1; bend = 0.0; outin = None; if let Some(o) = q.opt() { let kv: Vec<(String, String)> = commas(&o).iter().map(|kv| { let (k, v) = kv.split_once('=').unwrap_or((kv, "")); (k.trim().to_string(), bare(v).to_string()) }).collect(); if kv.iter().any(|k| super::mach::kind(&k.0).is_some()) { part = Some(kv); continue; } let (mut a, mut b) = (None, None); for kv in commas(&o) { let (k, v) = kv.split_once('=').map_or((kv.trim(), None), |(k, v)| (k.trim(), self.num(bare(v)))); match k { "bend left" => { bend = v.unwrap_or(30.0); join = 5; } "bend right" => { bend = -v.unwrap_or(30.0); join = 5; } "out" => a = v, "in" => b = v, _ => {} } } if let (Some(a), Some(b)) = (a, b) { outin = Some((a, b)); join = 4; } self.opts(&o); } }
                "plot" => { while let Some(o) = q.opt() { self.opts(&o); if o.contains("smooth cycle") { self.s.smooth = true; } } q.ws(); let mut l: Vec<Vec<P2>> = vec![vec![]]; if q.at("coordinates") { q.i += 11; let r = q.arg(); let mut k = self.t.sub(&r); while k.i < k.s.len() { if k.peek() == Some('(') { let g = k.group('(', ')'); if let Some(p) = self.coord(&g) { l[0].push(p); } } else { k.i += 1; } } if self.s.smooth { l[0] = cat(&l[0], false); } } else if q.peek() == Some('(') { let g = q.group('(', ')'); l = self.graph(&g); } else { bad!("plot"); }
                    let k = subs.len(); for (i, mut l) in l.into_iter().enumerate() { if l.is_empty() { continue; } if i == 0 && join == 7 && !subs[k - 1].is_empty() { subs[k - 1].append(&mut l); } else { subs.push(l); } } if let Some(p) = subs.last().and_then(|l| l.last()) { cur = *p; } from = cur; join = 0; }
                "pic" => { let mut o = String::new(); let mut t = String::new(); loop { q.ws(); match q.peek() { Some('[') => { o.push_str(&q.opt().unwrap_or_default()); o.push(','); } Some('{') => { t = q.arg(); break; } Some(c) if c == '"' || c == ',' => q.i += 1, _ => break } } self.angle(&o, &t); }
                "sin" | "cos" | "parabola" => bad!(&w), "and" | "at" => {} "foreach" => bad!("foreach"), _ => { self.odd(""); }
            }
        }
        let closed = |l: &Vec<P2>| l.len() > 3 && len(sub(l[0], l[l.len() - 1])) < 1e-3; subs.retain(|l| l.len() > 1); let st = self.s;
        if cmd == "clip" { if let Some(l) = subs.iter().find(|l| closed(l)) { let (a, b) = l.iter().fold(([f32::MAX; 2], [f32::MIN; 2]), |a, p| ([a.0[0].min(p[0]), a.0[1].min(p[1])], [a.1[0].max(p[0]), a.1[1].max(p[1])])); self.clip = Some(match self.clip { Some([c, d]) => [[a[0].max(c[0]), a[1].max(c[1])], [b[0].min(d[0]), b[1].min(d[1])]], None => [a, b] }); } }
        else if cmd != "useasboundingbox" {
            for (p, _) in &round { self.put_dot(*p, !st.white && (st.solid || cmd == "draw" || st.hatch)); }
            if st.hatch && !st.white && self.probe.is_none() { self.hatch(&subs, st.hi); }
            if st.draw { for l in &subs { match st.wavy { 2..=3 => self.brace(l[0], l[l.len() - 1], st.wavy == 3, &st), 4 => self.spring(l[0], l[l.len() - 1], &st), _ => self.emit(l, &st) } } }
        }
        if !names.is_empty() { self.named.insert(names.trim().to_string(), subs.clone()); }
        if let Some(l) = subs.last() { self.last = l.clone(); } self.m = m0; self.s = s0; self.dom = d0; self.n = n0; self.var = v0;
    }
    fn fill_opts(&self, o: &str) -> String { if o.contains('\\') { self.fill(o) } else { o.into() } }
    /// Điểm nằm ở tỉ lệ `k` trên đoạn vừa vẽ.
    fn along(&self, l: &[P2], a: P2, b: P2, k: f32) -> P2 { let i = l.iter().rposition(|p| *p == a); let Some(i) = i else { return mix(a, b, k) }; let l = &l[i..]; if l.len() < 3 { return mix(a, b, k); } let tot: f32 = l.windows(2).map(|w| len(sub(w[1], w[0]))).sum(); let mut r = tot * k; for w in l.windows(2) { let d = len(sub(w[1], w[0])); if r <= d { return mix(w[0], w[1], r / d.max(1e-6)); } r -= d; } b }
    fn graph(&mut self, g: &str) -> Vec<Vec<P2>> {
        let v = split(g, ','); if v.len() < 2 { self.odd("plot"); return vec![]; } let n = self.n.max(if self.n < 50 { 60 } else { self.n }); let keep = self.v.get(&self.var).cloned(); let mut o: Vec<Vec<P2>> = vec![vec![]]; let mut ok = false;
        for i in 0..=n { let x = self.dom[0] + (self.dom[1] - self.dom[0]) * i as f32 / n as f32; self.v.insert(self.var.clone(), format!("({x})")); match (self.num(&v[0]), self.num(&v[1])) { (Some(a), Some(b)) if b.abs() < 1e4 && a.abs() < 1e4 => { let p = self.m.at([a, b]); ok = true; if o.last().unwrap().last().is_some_and(|q| (q[1] - p[1]).abs() > 40.0) { o.push(vec![]); } o.last_mut().unwrap().push(p); } _ => if !o.last().unwrap().is_empty() { o.push(vec![]); } } }
        match keep { Some(k) => { self.v.insert(self.var.clone(), k); } None => { self.v.remove(&self.var); } } if !ok { self.odd("plot"); } o.retain(|l| l.len() > 1); o
    }
    fn isect(&mut self, s: &str) { let (mut of, mut by) = (String::new(), vec![]); for kv in commas(s) { if let Some((k, v)) = kv.split_once('=') { match k.trim() { "of" => of = bare(v).into(), "by" => by = commas(bare(v)), _ => {} } } } let Some((a, b)) = of.split_once(" and ") else { return }; let (Some(a), Some(b)) = (self.named.get(a.trim()), self.named.get(b.trim())) else { self.odd("path"); return }; let mut o: Vec<P2> = vec![];
        for u in a.iter().flat_map(|l| l.windows(2)) { for v in b.iter().flat_map(|l| l.windows(2)) { if let Some(p) = meet(u[0], u[1], v[0], v[1]) { let on = |w: &[P2]| dot(sub(p, w[0]), sub(p, w[1])) <= 1e-6; if on(u) && on(v) && !o.iter().any(|q| len(sub(*q, p)) < 1e-2) { o.push(p); } } } }
        for (i, p) in o.iter().enumerate() { self.c.insert(format!("intersection-{}", i + 1), *p); if let Some(n) = by.get(i) { let n = n.trim(); let n = if n.starts_with('[') { n.split_once(']').map_or(n, |q| q.1) } else { n }; self.c.insert(n.trim().into(), *p); } } }
    fn brace(&mut self, a: P2, b: P2, mirror: bool, st: &Sty) { let u = sub(b, a); let l = len(u).max(1e-3); let (e, n) = (mul(u, 1.0 / l), if mirror { [u[1] / l, -u[0] / l] } else { [-u[1] / l, u[0] / l] }); let q = |x: f32, y: f32| add(a, add(mul(e, x), mul(n, y))); let r = 0.12f32.min(l / 4.0); let m = l / 2.0; let v = [q(0.0, 0.0), q(r * 0.4, r * 0.8), q(r, r), q(m - r, r), q(m - r * 0.4, r * 1.2), q(m, r * 2.0), q(m + r * 0.4, r * 1.2), q(m + r, r), q(l - r, r), q(l - r * 0.4, r * 0.8), q(l, 0.0)]; self.emit(&v, &Sty { head: [false; 2], ..*st }); }
    fn spring(&mut self, a: P2, b: P2, st: &Sty) { let u = sub(b, a); let l = len(u).max(1e-3); let n = [-u[1] / l, u[0] / l]; let k = ((l / 0.2) as usize).clamp(4, 80); let mut v = vec![a]; for i in 1..k { v.push(add(mix(a, b, i as f32 / k as f32), mul(n, if i == 1 || i == k - 1 { 0.0 } else if i % 2 == 0 { 0.14 } else { -0.14 }))); } v.push(b); self.emit(&v, st); }
    /// Đánh dấu góc: `angle = A--B--C` hoặc `right angle = A--B--C`.
    fn angle(&mut self, o: &str, t: &str) {
        let Some((k, v)) = t.split_once('=') else { self.odd("pic"); return }; let v: Vec<P2> = v.split("--").filter_map(|s| self.name(s)).collect(); if v.len() != 3 { self.odd("pic"); return; } let mut r = 0.35; let mut ecc = 1.5; let mut txt = String::new(); let s0 = self.s; self.s = Sty { hi: s0.hi, ..Default::default() };
        for kv in commas(o) { match kv.split_once('=') { Some((k, v)) if k.trim() == "angle radius" => r = self.num(v).unwrap_or(r), Some((k, v)) if k.trim() == "angle eccentricity" => ecc = self.num(v).unwrap_or(ecc), _ => if let Some(q) = kv.trim().strip_prefix('"') { txt = q.split('"').next().unwrap_or("").into(); } } } self.opts(o); let s = Sty { head: [false; 2], ..self.s };
        if k.contains("right") { self.right(v[0], v[1], v[2], r.min(0.3), &s); } else { let (a, mut b) = (ang(sub(v[0], v[1])), ang(sub(v[2], v[1]))); if b < a { b += 360.0; } self.sector(v[1], a, b, r, &s); if !txt.is_empty() { self.say(add(v[1], pol((a + b) / 2.0, r * ecc + 0.12)), [0, 0], &txt, 0, false); } } self.s = s0;
    }
    fn right(&mut self, a: P2, b: P2, c: P2, r: f32, s: &Sty) { let u = |p: P2| { let d = sub(p, b); mul(d, r / len(d).max(1e-6)) }; let (x, y) = (add(b, u(a)), add(b, u(c))); self.emit(&[x, add(x, u(c)), y], s); }
    fn sector(&mut self, c: P2, a: f32, b: f32, r: f32, s: &Sty) { let k = (((b - a) / 6.0) as usize).clamp(3, 80); let l: Vec<P2> = (0..=k).map(|i| add(c, pol(a + (b - a) * i as f32 / k as f32, r))).collect(); self.emit(&l, s); }

    // ---- pgfplots ----
    fn axis(&mut self, r: &str) {
        let mut q = self.t.sub(r); let o = q.opt().unwrap_or_default(); let body: String = q.s[q.i..].iter().collect(); let mut kv: HashMap<String, String> = HashMap::new(); for e in commas(&o) { let (k, v) = e.split_once('=').map_or((e.trim(), ""), |(k, v)| (k.trim(), bare(v))); kv.insert(k.into(), v.into()); } let g = |s: &Self, k: &str| kv.get(k).and_then(|v| s.num(v)); if let Some(d) = kv.get("domain") { let d = format!("domain={d}"); self.opts(&d); }
        let (xa, xb) = (g(self, "xmin").unwrap_or(self.dom[0]), g(self, "xmax").unwrap_or(self.dom[1])); let (m0, c0, s0, d0) = (self.m, self.clip, self.s, self.dom); let plots = body.replace("\\addplot3", "\\addplotba").replace("\\addplot+", "\\addplot"); if self.dom == [-5.0, 5.0] { self.dom = [xa, xb]; }
        let (mut ya, mut yb) = (g(self, "ymin"), g(self, "ymax")); if ya.is_none() || yb.is_none() { self.probe = Some([f32::MAX, f32::MIN]); self.m = Xf { x: [1.0, 0.0], y: [0.0, 1.0], z: [0.0; 2], o: [0.0; 2] }; self.plots(&plots); let r = self.probe.take().unwrap(); let r = if r[0] < r[1] { r } else { [-5.0, 5.0] }; ya = ya.or(Some(r[0].max(-20.0).min(0.0) - 0.5)); yb = yb.or(Some(r[1].min(20.0) + 0.5)); }
        let (ya, yb) = (ya.unwrap(), yb.unwrap().max(ya.unwrap() + 0.1)); let xb = xb.max(xa + 0.1); let (w, mut h) = (g(self, "width").unwrap_or(7.0).clamp(3.0, 14.0), g(self, "height").unwrap_or(5.6).clamp(3.0, 12.0)); if kv.contains_key("axis equal") || kv.contains_key("axis equal image") { h = (w * (yb - ya) / (xb - xa)).clamp(3.0, 12.0); } let (kx, ky) = (w / (xb - xa), h / (yb - ya));
        self.m = m0; self.m.o = m0.at([-xa * kx, -ya * ky]); self.m.x = mul(m0.x, kx); self.m.y = mul(m0.y, ky); let at = self.m; let hide = kv.contains_key("hide axis") || kv.get("axis lines").is_some_and(|v| v == "none"); let mid = kv.iter().any(|(k, v)| k.starts_with("axis") && k.contains("line") && matches!(v.as_str(), "middle" | "center")); let s = Sty { head: [false, mid], ..Default::default() };
        let (ox, oy) = if mid { (0f32.clamp(xa, xb), 0f32.clamp(ya, yb)) } else { (xa, ya) }; if !hide { self.emit(&[at.at([xa, oy]), at.at([xb, oy])], &s); self.emit(&[at.at([ox, ya]), at.at([ox, yb])], &s); if !mid { self.emit(&[at.at([xa, yb]), at.at([xb, yb]), at.at([xb, ya])], &s); }
            let list = |s: &Self, k: &str, a: f32, b: f32| -> Vec<f32> { if kv.get(k).is_some_and(|v| v.contains("data") || v == "\\empty" || v.is_empty()) { return vec![]; } if let Some(v) = kv.get(k) { let c = commas(v); let mut o: Vec<f32> = c.iter().filter_map(|x| s.num(x)).collect(); if c.iter().any(|x| x.trim() == "...") && o.len() > 2 { let e = o.pop().unwrap(); let d = o[o.len() - 1] - o[o.len() - 2]; while d > 0.0 && o[o.len() - 1] + d <= e + 1e-3 && o.len() < 60 { o.push(o[o.len() - 1] + d); } } return o; } let st = [0.5, 1.0, 2.0, 5.0, 10.0, 20.0, 50.0, 100.0].into_iter().find(|t| (b - a) / t <= 9.0).unwrap_or(200.0); let mut o = vec![]; let mut x = (a / st).ceil() * st; while x < b - st * 0.2 && o.len() < 40 { o.push(x); x += st; } o };
            for k in 0..2 { let (n, a, b) = if k == 0 { ("xtick", xa, xb) } else { ("ytick", ya, yb) }; let lb: Vec<String> = kv.get(&format!("{n}labels")).map(|v| commas(v)).unwrap_or_default(); for (i, x) in list(self, n, a, b).into_iter().enumerate() { if x < a || x > b || (mid && x == if k == 0 { ox } else { oy }) { continue; } let p = if k == 0 { at.at([x, oy]) } else { at.at([ox, x]) }; let d = if k == 0 { [0.0, 0.07] } else { [0.07, 0.0] }; self.emit(&[sub(p, d), add(p, d)], &Sty::default()); let t = match lb.get(i) { Some(t) => t.clone(), None => format!("${}$", format!("{}", (x * 100.0).round() / 100.0).replace('.', "{,}")) }; self.say(p, if k == 0 { [0, -1] } else { [-1, 0] }, &t, 0, false); } }
            if mid { self.say(at.at([ox, oy]), [-1, -1], "$O$", 0, false); } for (k, p, d) in [("xlabel", at.at([xb, oy]), [0, -1]), ("ylabel", at.at([ox, yb]), [-1, 0])] { let t = kv.get(k).cloned().unwrap_or_else(|| if mid { format!("${}$", &k[..1]) } else { String::new() }); self.say(p, d, &t, 0, false); } }
        let (a, b) = (at.at([xa, ya]), at.at([xb, yb])); self.clip = Some([a, b]); self.dom = if d0 == [-5.0, 5.0] { [xa, xb] } else { d0 }; self.plots(&plots); self.m = m0; self.clip = c0; self.s = s0; self.dom = d0;
    }
    fn plots(&mut self, r: &str) {
        let mut rest = String::new(); let mut q = self.t.sub(r); while q.i < q.s.len() { if !q.at("\\addplot") { let c = q.s[q.i]; rest.push(c); q.i += 1; continue; } q.i += 8; if q.at("ba") { self.odd("addplot3"); q.until(";"); continue; } q.ws(); let o = q.opt().unwrap_or_default(); q.ws(); let mut s = o.clone(); if !o.contains("samples") { s.push_str(if s.is_empty() { "samples=120" } else { ",samples=120" }); } let what = if q.at("coordinates") { q.i += 11; let c = q.arg(); format!("plot coordinates {{{c}}}") } else if q.peek() == Some('{') { let e = q.arg(); format!("plot (x,{{{e}}})") } else if q.peek() == Some('(') { let g = q.group('(', ')'); format!("plot ({g})") } else { self.odd("addplot"); q.until(";"); continue }; let mut tail = String::new(); while let Some(c) = q.peek() { q.i += 1; if c == ';' { break; } if c == '{' { q.i -= 1; let a = q.arg(); tail.push_str(&format!("{{{a}}}")); } else { tail.push(c); } }
            if o.contains("only marks") { let mut k = self.t.sub(&what); while k.i < k.s.len() { if k.peek() == Some('(') { let g = k.group('(', ')'); if let Some(p) = self.coord(&g) { self.put_dot(p, true); } } else { k.i += 1; } } continue; } if tail.contains("closedcycle") { tail = tail.replace("\\closedcycle", ""); } self.path("draw", &format!("[{s}] {what} {tail}")); }
        if self.probe.is_none() { self.inner(&rest.replace("\\legend", "\\tikzset").replace("\\addlegendentry", "\\tikzset"), false); }
    }

    // ---- tkz-euclide ----
    fn tkz(&mut self, n: &str) {
        let o = self.p.opt().unwrap_or_default(); let mut a: Vec<String> = vec![]; loop { let k = self.p.i; self.p.ws(); match self.p.peek() { Some('(') => { let g = self.p.group('(', ')'); a.push(self.fill(&g)); } Some('{') => { let g = self.p.arg(); a.push(self.fill(&g)); } _ => { self.p.i = k; break; } } } let s0 = self.s; self.s.draw = true; self.opts(&o); let s = self.s;
        let arg = |i: usize| a.get(i).cloned().unwrap_or_default(); let pts = |q: &Self, s: &str| -> Vec<P2> { s.split([',', ' ']).filter(|x| !x.trim().is_empty()).filter_map(|x| q.name(x)).collect() }; let groups = |q: &Self, s: &str| -> Vec<Vec<P2>> { s.split_whitespace().map(|g| pts(q, g)).collect() }; let mut res: Vec<P2> = vec![]; let mut ok = true;
        match n {
            "tkzDefPoint" => { let p = if arg(0).contains([',', ':']) { self.coord(&arg(0)) } else { self.name(&arg(0)) }; match p { Some(p) => { self.c.insert(arg(1).trim().into(), p); for t in self.node_opts(&o).labels { self.say(p, t.0, &t.1, 0, false); } } None => ok = false } }
            "tkzDefPoints" => for e in commas(&arg(0)) { let v = split(&e, '/'); if v.len() < 3 { ok = false; continue; } match self.coord(&format!("{},{}", v[0], v[1])) { Some(p) => { self.c.insert(v[2].trim().into(), p); } None => ok = false } },
            "tkzDefMidPoint" => { let v = pts(self, &arg(0)); if v.len() == 2 { res.push(mix(v[0], v[1], 0.5)); } else { ok = false; } }
            "tkzGetPoint" | "tkzGetFirstPoint" => { let p = self.last.first().copied(); if let Some(p) = p { self.c.insert(arg(0).trim().into(), p); } self.s = s0; return; } "tkzGetSecondPoint" => { if let Some(p) = self.last.get(1).copied() { self.c.insert(arg(0).trim().into(), p); } self.s = s0; return; } "tkzGetPoints" => { for k in 0..2 { if let Some(p) = self.last.get(k).copied() { self.c.insert(arg(k).trim().into(), p); } } self.s = s0; return; }
            "tkzInterLL" => { let (u, v) = (pts(self, &arg(0)), pts(self, &arg(1))); if u.len() == 2 && v.len() == 2 { res.extend(meet(u[0], u[1], v[0], v[1])); } else { ok = false; } }
            "tkzInterLC" => { let (u, v) = (pts(self, &arg(0)), pts(self, &arg(1))); if u.len() == 2 && v.len() == 2 { let r = len(sub(v[1], v[0])); let f = foot(v[0], u[0], u[1]); let h = (r * r - len(sub(f, v[0])).powi(2)).max(0.0).sqrt(); let e = sub(u[1], u[0]); let e = mul(e, h / len(e).max(1e-6)); res = vec![add(f, e), sub(f, e)]; } else { ok = false; } }
            "tkzDefPointBy" => { let v = pts(self, &arg(0)); let (k, t) = o.split_once('=').unwrap_or((&o, "")); let w: Vec<P2> = t.split("--").flat_map(|x| x.split("center")).filter_map(|x| self.name(x.split_whitespace().next().unwrap_or(""))).collect(); let Some(p) = v.first().copied() else { self.odd(n); self.s = s0; return }; match k.trim() { "projection" => { let w: Vec<P2> = t.trim_start().trim_start_matches("onto").split("--").filter_map(|x| self.name(x)).collect(); if w.len() == 2 { res.push(foot(p, w[0], w[1])); } } "symmetry" => if let Some(c) = w.first() { res.push(sub(mul(*c, 2.0), p)); }, "reflection" => { let w: Vec<P2> = t.trim_start().trim_start_matches("over").split("--").filter_map(|x| self.name(x)).collect(); if w.len() == 2 { res.push(sub(mul(foot(p, w[0], w[1]), 2.0), p)); } } "translation" => { let w: Vec<P2> = t.replace("from", "").split("to").filter_map(|x| self.name(x)).collect(); if w.len() == 2 { res.push(add(p, sub(w[1], w[0]))); } } _ => {} } ok = !res.is_empty(); }
            "tkzDefTriangleCenter" | "tkzCircumCenter" | "tkzInCenter" | "tkzOrthoCenter" | "tkzCentroid" => { let v = pts(self, &arg(0)); if v.len() == 3 { let (a, b, c) = (v[0], v[1], v[2]); let per = |a: P2, b: P2| { let m = mix(a, b, 0.5); let u = sub(b, a); (m, add(m, [-u[1], u[0]])) }; let (p, q) = (per(a, b), per(b, c)); let cc = meet(p.0, p.1, q.0, q.1); let k = format!("{o}{n}").to_lowercase(); if k.contains("circum") { res.extend(cc); } else if k.contains("ortho") { if let Some(o) = cc { res.push(sub(add(add(a, b), c), mul(o, 2.0))); } } else if k.contains("in") && !k.contains("centroid") { let (x, y, z) = (len(sub(b, c)), len(sub(a, c)), len(sub(a, b))); res.push(mul(add(add(mul(a, x), mul(b, y)), mul(c, z)), 1.0 / (x + y + z))); } else { res.push(mul(add(add(a, b), c), 1.0 / 3.0)); } } ok = !res.is_empty(); }
            "tkzDrawSegments" | "tkzDrawSegment" | "tkzDrawVector" | "tkzDrawVectors" => for g in groups(self, &arg(0)) { if g.len() == 2 { let s = Sty { head: if n.contains("Vec") { [false, true] } else { s.head }, ..s }; self.emit(&g, &s); } else { ok = false; } },
            "tkzDrawLine" | "tkzDrawLines" => for g in groups(self, &arg(0)) { if g.len() == 2 { self.emit(&[mix(g[0], g[1], -0.2), mix(g[0], g[1], 1.2)], &s); } else { ok = false; } },
            "tkzDrawPolygon" | "tkzFillPolygon" | "tkzDrawPolySeg" => for g in groups(self, &arg(0)) { let mut g = g; if g.len() < 2 { ok = false; continue; } if n != "tkzDrawPolySeg" { g.push(g[0]); } if n == "tkzFillPolygon" { self.hatch(&[g], s.hi); } else { self.emit(&g, &s); } },
            "tkzDrawPoints" | "tkzDrawPoint" => for p in pts(self, &arg(0)) { self.put_dot(p, !s.white); },
            "tkzLabelPoints" | "tkzLabelPoint" | "tkzAutoLabelPoints" => { let d = self.node_opts(&o).side; let d = if d == [0, 0] { [1, -1] } else { d }; for x in arg(0).split([',', ' ']).filter(|x| !x.is_empty()) { if let Some(p) = self.name(x) { let t = if n == "tkzLabelPoint" { arg(1) } else { format!("${}$", x.trim()) }; self.say(p, d, &t, 0, false); } } }
            "tkzLabelSegment" => { let v = pts(self, &arg(0)); let q = self.node_opts(&o); if v.len() == 2 { self.say(mix(v[0], v[1], q.pos.unwrap_or(0.5)), q.side, &arg(1), 0, false); } }
            "tkzMarkRightAngle" | "tkzMarkRightAngles" => for g in groups(self, &arg(0)) { if g.len() == 3 { self.right(g[0], g[1], g[2], 0.25, &Sty::default()); } },
            "tkzMarkAngle" | "tkzMarkAngles" => for g in groups(self, &arg(0)) { if g.len() == 3 { let (a, mut b) = (ang(sub(g[0], g[1])), ang(sub(g[2], g[1]))); if b < a { b += 360.0; } self.sector(g[1], a, b, 0.45, &Sty { head: [false; 2], ..s }); } },
            "tkzMarkSegment" | "tkzMarkSegments" => for g in groups(self, &arg(0)) { if g.len() == 2 { let u = sub(g[1], g[0]); let l = len(u).max(1e-6); let (e, m) = (mul(u, 1.0 / l), mix(g[0], g[1], 0.5)); let w = [-e[1] * 0.12, e[0] * 0.12]; let k = if o.contains("mark=||") || o.contains("mark = ||") { 2 } else { 1 }; for i in 0..k { let c = add(m, mul(e, (i as f32 - (k - 1) as f32 / 2.0) * 0.1)); self.emit(&[sub(c, w), add(c, w)], &Sty::default()); } } },
            "tkzDrawCircle" | "tkzDrawCircles" => for g in groups(self, &arg(0)) { let (c, r) = match (g.len(), o.contains("circum")) { (2, _) => (g[0], len(sub(g[1], g[0]))), (3, true) => { let per = |a: P2, b: P2| { let m = mix(a, b, 0.5); let u = sub(b, a); (m, add(m, [-u[1], u[0]])) }; let (p, q) = (per(g[0], g[1]), per(g[1], g[2])); match meet(p.0, p.1, q.0, q.1) { Some(c) => (c, len(sub(g[0], c))), None => { ok = false; continue; } } } _ => { ok = false; continue; } }; self.sector(c, 0.0, 360.0, r, &Sty { head: [false; 2], ..s }); },
            "tkzDrawArc" => { let (c, b) = (pts(self, &arg(0)), pts(self, &arg(1))); if c.len() == 2 && b.len() == 1 { let (x, mut y) = (ang(sub(c[1], c[0])), ang(sub(b[0], c[0]))); if y < x { y += 360.0; } self.sector(c[0], x, y, len(sub(c[1], c[0])), &s); } else { ok = false; } }
            _ => ok = false,
        }
        if !res.is_empty() { self.last = res; } if !ok { self.odd(n); } self.s = s0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn pic(s: &str) -> Pic { let d = super::super::parse(&format!("\\begin{{tikzpicture}}{s}\\end{{tikzpicture}}")); for b in d.b { let v = match b { super::super::Bl::P { ins, .. } => ins, super::super::Bl::Q(v) => v, _ => vec![] }; for i in v { if let In::Pic(p) = i { return p; } } } Pic::default() }
    fn close(a: P2, b: P2) -> bool { len(sub(a, b)) < 0.02 }
    #[test] fn named_points_and_calc() {
        let p = pic("\\coordinate (A) at (0,0); \\coordinate (B) at (4,0); \\coordinate (C) at (1,3); \\coordinate (M) at ($(A)!0.5!(B)$); \\coordinate (H) at ($(A)!(C)!(B)$); \\coordinate (D) at ($(B)+(C)-(A)$); \\draw (M)--(H)--(D)--($(A)+2*(1,1)$)--(intersection of A--C and B--D) (A)--(A |- C)--(30:2)--++(1,0);");
        let l = &p.lines[0].l; assert!(close(l[0], [2.0, 0.0]) && close(l[1], [1.0, 0.0]) && close(l[2], [5.0, 3.0]) && close(l[3], [2.0, 2.0]), "{l:?}"); assert!(p.odd); let q = pic("\\draw (0,0)--(0,0 |- 1,3)--(30:2)--++(1,0) rectangle ++(1,2);"); assert!(close(q.lines[0].l[1], [0.0, 3.0]) && close(q.lines[0].l[3], [2.732, 1.0]) && close(q.lines[1].l[2], [3.732, 3.0]), "{q:?}");
    }
    #[test] fn loops_scopes_and_curves() {
        let p = pic("[scale=2]\\foreach \\x in {1,2,...,5} \\draw (\\x,0)--(\\x,1) node[above]{$\\x$}; \\foreach \\p/\\g in {A/0,B/90} \\fill (0,0) circle (1pt) +(\\g:3mm) node{$\\p$};"); assert_eq!((p.lines.len(), p.labels.len(), p.dots.len(), p.odd), (5, 7, 1, false)); assert!(close(p.lines[4].l[1], [10.0, 2.0])); assert_eq!((p.labels[5].side, p.labels[6].side), ([1, 0], [0, 1]));
        let p = pic("\\clip (-2,-2) rectangle (2,2); \\draw[red,domain=-3:3,samples=200] plot(\\x,{(\\x)^2-1});"); assert!(p.lines[0].hi && p.lines[0].l.iter().all(|p| p[1] <= 2.001)); let l = &p.lines[0].l; assert!(l.iter().any(|p| close(*p, [0.0, -1.0])));
        let p = pic("\\draw (0,0) circle (2) (2,0) arc (0:90:2); \\draw[->] (0,0)--(1,0);"); assert!(close(*p.lines[1].l.last().unwrap(), [0.0, 2.0])); assert_eq!(p.lines.len(), 4);
    }
    #[test] fn sums() { let v = HashMap::from([("x".to_string(), "(-2)".to_string())]); let e = |s: &str| Ev { s: s.chars().collect(), i: 0, v: &v, depth: 0 }.all(); let near = |s, b: f32| { let a = e(s); assert!(a.is_some_and(|a| (a - b).abs() < 1e-3), "{s} {a:?}") }; near("\\x^2-1", 3.0); near("-\\x^2", -4.0); near("sin(90)+cos(pi r)", 0.0); near("2*(3+1)/4", 2.0); near("3mm", 0.3); near("sqrt(abs(\\x)*8)", 4.0); near("exp(ln(5))", 5.0); assert_eq!(e("1/"), None); assert_eq!(e("foo(2)"), None); }
    #[test] fn cut_anywhere_never_panics() { let s = include_str!("../../de-mau.tex"); let t: Vec<char> = s.chars().collect(); let a = s.find("\\begin{tikzpicture}").map_or(0, |i| s[..i].chars().count()); for i in (a..t.len()).step_by(3) { super::super::parse(&t[..i].iter().collect::<String>()); super::super::parse(&t[a..i].iter().rev().collect::<String>()); } }
}
