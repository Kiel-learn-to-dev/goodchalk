//! Phương pháp tọa độ trong mặt phẳng: vectơ, đường thẳng, đường tròn, ba đường conic, góc và khoảng cách.
//! Mọi thứ nằm trên hệ trục `K::Axes` có sẵn và tính theo tọa độ, nên dời hay phóng to hệ trục, kéo một điểm
//! thì đường, phương trình và số đo đều chạy theo. Không tự đặt tên cho điểm.
use crate::{chu::Line, de, dist_seg, dothi::so as so_gan, geo::*, Feel, Seg};
use std::{cell::RefCell, collections::HashMap, hash::{Hash, Hasher}, f64::consts::PI, rc::Rc};

pub type V2 = [f64; 2];
/// Một nhãn đã xếp chỗ: nút nào, chữ và hộp, chỗ thứ mấy.
type Dat = (u32, (Rc<Vec<Line>>, P, [f32; 4]), u32);
const BAD: V2 = [f64::NAN; 2];

/// Loại của `K::Loc` (ghi ở `f[1]`), tham số ở `f[0]`, các cha ở `i[1..]`, `i[0]` là hệ trục.
/// TREN: điểm chạy trên conic. CHAN: chân đường vuông góc từ 1 xuống đường 2-3. TIEP: một điểm nữa trên tiếp tuyến của conic 1 tại điểm 2.
/// TAM3: tâm đường tròn qua ba điểm. CAT: giao của conic 1 và đường 2. PHAN: một điểm trên đường phân giác của hai đường 1, 2.
/// TIEU: tiêu điểm. NGOAI: tiếp điểm kẻ từ điểm 2. VUONG: điểm 1 cộng hướng vuông góc với 2-3.
pub mod loc { pub const TREN: f32 = 0.0; pub const CHAN: f32 = 1.0; pub const TIEP: f32 = 2.0; pub const TIEU: f32 = 3.0; pub const NGOAI: f32 = 4.0; pub const VUONG: f32 = 5.0; pub const TAM3: f32 = 6.0; pub const CAT: f32 = 7.0; pub const PHAN: f32 = 8.0; }
/// Loại của `K::Oxy` (ghi ở `f[0]`).
pub mod ve { pub const CP: f32 = 0.0; pub const PT: f32 = 1.0; pub const GOC: f32 = 2.0; pub const KC: f32 = 3.0; pub const DAI: f32 = 4.0; pub const PHU: f32 = 5.0; /// đường chuẩn; vị trí tương đối của hai đường
    pub const CHUAN: f32 = 6.0; pub const VITRI: f32 = 7.0; }
/// Loại đường ở `i[3] & 0xff` của `K::Conic`. Sau chữ là các dạng trục đứng: hypebol y²/b² - x²/a² = 1, parabol x² = 2py.
pub const TRON: u32 = 0; pub const ELIP: u32 = 1; pub const HYP: u32 = 2; pub const PARA: u32 = 3; pub const HYP_D: u32 = 4; pub const PARA_D: u32 = 5;

fn sub(a: V2, b: V2) -> V2 { [a[0] - b[0], a[1] - b[1]] }
fn add(a: V2, b: V2, k: f64) -> V2 { [a[0] + b[0] * k, a[1] + b[1] * k] }
fn dot(a: V2, b: V2) -> f64 { a[0] * b[0] + a[1] * b[1] }
fn cross(a: V2, b: V2) -> f64 { a[0] * b[1] - a[1] * b[0] }
fn len(a: V2) -> f64 { a[0].hypot(a[1]) }
fn pn(a: P) -> P { let l = a[0].hypot(a[1]).max(1e-6); [a[0] / l, a[1] / l] }
fn pa(a: P, b: P, k: f32) -> P { [a[0] + b[0] * k, a[1] + b[1] * k] }
fn ps(a: P, b: P) -> P { [a[0] - b[0], a[1] - b[1]] }
/// Gỡ sai số làm tròn: số nào sát một phân số mẫu nhỏ thì lấy đúng phân số đó.
fn gon(v: f64) -> f64 { for q in [1.0, 60.0, 84.0, 1000.0] { let r = (v * q).round() / q; if (v - r).abs() < 1.5e-6 * (1.0 + v.abs()) { return r; } } v }
fn gon2(v: V2) -> V2 { [gon(v[0]), gon(v[1])] }

// ---- tên ----
/// Tên đường, vectơ: chữ (Δ ghi là 1) cùng chữ số đứng sau, gói vào một số.
pub fn goi(s: &str) -> Option<u32> { let mut c = s.chars(); let a = match c.next()? { 'Δ' => 1, a if a.is_ascii_alphabetic() => a as u32, _ => return None }; let b = match c.next() { None => 0, Some(d) if d.is_ascii_digit() || d == '\'' => d as u32, _ => return None }; c.next().is_none().then_some(a | b << 8) }
pub fn mo(n: u32) -> String { let a = match n & 0xff { 0 => return String::new(), 1 => "\\Delta".to_string(), a => (a as u8 as char).to_string() }; match (n >> 8) as u8 { 0 => a, b'\'' => a + "'", d => format!("{a}_{}", d as char) } }
/// Tên đã đặt của một nút, chưa có thì 0.
pub fn ten(n: &Node) -> u32 { match n.k { K::Half => n.i[3], K::Seg => n.i[2], K::Conic => n.i[3] >> 8, k if k.is_point() => (n.name as u32 & 0x7f) | if n.name & 0x80 != 0 { (b'\'' as u32) << 8 } else { 0 }, _ => 0 } }

// ---- giá trị ----
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Conic { pub t: u32, pub c: V2, /// a² và b²; đường tròn là R² ở cả hai; parabol là 2p ở số đầu
    pub a: f64, pub b: f64 }
impl Conic {
    fn moi(t: u32, c: V2, f: V2, q: Option<V2>) -> Option<Conic> {
        let [a, b] = match q { None => f, Some(q) => { let d = sub(q, c); match t { TRON => [dot(d, d); 2], PARA => [d[1] * d[1] / d[0], 0.0], PARA_D => [d[0] * d[0] / d[1], 0.0], _ => [d[0] * d[0], d[1] * d[1]] } } };
        let b = if t == TRON { a } else { b }; let ok = a.is_finite() && b.is_finite() && c[0].is_finite() && c[1].is_finite() && if matches!(t, PARA | PARA_D) { a.abs() > 1e-4 && a.abs() < 1e5 } else { a > 1e-4 && b > 1e-4 }; ok.then_some(Conic { t, c, a: gon(a), b: gon(b) })
    }
    fn dung(&self) -> bool { matches!(self.t, HYP_D | PARA_D) }
    /// Đổi về trục của chính nó: hypebol, parabol đứng thì đổi chỗ x và y.
    fn vao(&self, p: V2) -> V2 { let d = sub(p, self.c); if self.dung() { [d[1], d[0]] } else { d } }
    fn ra(&self, d: V2) -> V2 { let d = if self.dung() { [d[1], d[0]] } else { d }; add(self.c, d, 1.0) }
    /// Nửa trục theo trục riêng: a đi với trục thực.
    fn truc(&self) -> V2 { let (a, b) = (self.a.abs().sqrt(), self.b.abs().sqrt()); if self.t == HYP_D { [b, a] } else { [a, b] } }
    /// Điểm ứng với tham số: góc với đường tròn, elip; hypebol là (a/cos t, b·tan t); parabol là chính tung độ.
    pub fn tai(&self, t: f64) -> V2 { let [a, b] = self.truc(); self.ra(match self.t { TRON | ELIP => [a * t.cos(), b * t.sin()], HYP | HYP_D => [a / t.cos(), b * t.tan()], _ => [t * t / self.a, t] }) }
    pub fn huong(&self, t: f64) -> V2 { let [a, b] = self.truc(); let d = match self.t { TRON | ELIP => [-a * t.sin(), b * t.cos()], HYP | HYP_D => [a * t.sin(), b], _ => [2.0 * t / self.a, 1.0] }; let d = if self.dung() { [d[1], d[0]] } else { d }; let l = len(d).max(1e-9); [d[0] / l, d[1] / l] }
    pub fn tham(&self, p: V2) -> f64 { let [a, b] = self.truc(); let d = self.vao(p); match self.t { TRON | ELIP => (d[1] / b).atan2(d[0] / a), HYP | HYP_D => { let t = (d[1] / b).atan(); if d[0] < 0.0 { PI - t } else { t } } _ => d[1] } }
    /// Vế trái trừ vế phải của phương trình chính tắc; bằng 0 là nằm trên đường.
    pub fn lech(&self, p: V2) -> f64 { let d = self.vao(p); let [a, b] = self.truc(); let q = [d[0] * d[0] / (a * a), d[1] * d[1] / (b * b).max(1e-12)]; match self.t { TRON | ELIP => q[0] + q[1] - 1.0, HYP | HYP_D => q[0] - q[1] - 1.0, _ => (d[1] * d[1] - self.a * d[0]) / (self.a * self.a) } }
    pub fn tieu(&self) -> Vec<V2> { let [a, b] = self.truc(); match self.t { TRON => vec![], ELIP => { let c = (a * a - b * b).abs().sqrt(); if c < 1e-6 { vec![] } else if a > b { vec![add(self.c, [-c, 0.0], 1.0), add(self.c, [c, 0.0], 1.0)] } else { vec![add(self.c, [0.0, -c], 1.0), add(self.c, [0.0, c], 1.0)] } } HYP | HYP_D => { let c = a.hypot(b); vec![self.ra([-c, 0.0]), self.ra([c, 0.0])] } _ => vec![self.ra([self.a / 4.0, 0.0])] } }
    /// Tham số của hai tiếp điểm kẻ từ `m`.
    fn tiep(&self, m: V2) -> Option<[f64; 2]> {
        let [a, b] = self.truc(); let d = self.vao(m); let two = |x: f64, y: f64, k: f64| { let r = x.hypot(y); (r > k.abs() * (1.0 + 1e-9)).then(|| { let (o, w) = (y.atan2(x), (k / r).acos()); [o - w, o + w] }) };
        match self.t { TRON | ELIP => two(d[0] / a, d[1] / b, 1.0), HYP | HYP_D => two(1.0, d[1] / b, d[0] / a), _ => { let q = d[1] * d[1] - self.a * d[0]; (q > 1e-9).then(|| [d[1] - q.sqrt(), d[1] + q.sqrt()]) } }
    }
    /// Tham số k của những chỗ đường a + k·u cắt conic. Tiếp xúc thì chỉ có một.
    pub fn cat(&self, a: V2, u: V2) -> Vec<f64> {
        let d = self.vao(a); let e = self.vao(add(a, u, 1.0)); let v = sub(e, d); let [p, q] = self.truc(); let (p, q) = (p * p, q * q);
        let (x, y, z) = match self.t { TRON | ELIP => (v[0] * v[0] / p + v[1] * v[1] / q, 2.0 * (d[0] * v[0] / p + d[1] * v[1] / q), d[0] * d[0] / p + d[1] * d[1] / q - 1.0), HYP | HYP_D => (v[0] * v[0] / p - v[1] * v[1] / q, 2.0 * (d[0] * v[0] / p - d[1] * v[1] / q), d[0] * d[0] / p - d[1] * d[1] / q - 1.0), _ => (v[1] * v[1], 2.0 * d[1] * v[1] - self.a * v[0], d[1] * d[1] - self.a * d[0]) };
        if x.abs() < 1e-10 { return if y.abs() < 1e-10 { vec![] } else { vec![-z / y] }; } let k = y * y - 4.0 * x * z; let eps = 1e-7 * (y * y + (4.0 * x * z).abs() + 1e-9); if k.abs() < eps { vec![-y / (2.0 * x)] } else if k < 0.0 { vec![] } else { let r = k.sqrt(); let (m, n) = ((-y - r) / (2.0 * x), (-y + r) / (2.0 * x)); vec![m.min(n), m.max(n)] }
    }
    /// Tâm sai, và khoảng cách từ tâm tới đường chuẩn (parabol tính từ đỉnh).
    pub fn sai(&self) -> Option<(f64, f64)> { let [a, b] = self.truc(); match self.t { TRON => None, ELIP => { let (l, s) = (a.max(b), a.min(b)); let c = (l * l - s * s).sqrt(); (c > 1e-6).then(|| (c / l, l * l / c)) } HYP | HYP_D => { let c = a.hypot(b); Some((c / a, a * a / c)) } _ => Some((1.0, -self.a / 4.0)) } }
    /// Các nhánh của đường, theo tọa độ, vươn ra khỏi khoảng cách `far` tính từ tâm.
    pub fn nhanh(&self, far: f64) -> Vec<Vec<V2>> {
        let n = 180; let run = |lo: f64, hi: f64| -> Vec<V2> { (0..=n).map(|i| self.tai(lo + (hi - lo) * i as f64 / n as f64)).collect() };
        match self.t { TRON | ELIP => vec![run(0.0, 2.0 * PI)],
            HYP | HYP_D => { let [a, b] = self.truc(); let s = (far / a).max(1.0).acosh().min((far / b).asinh()).max(0.2); [1.0, -1.0].iter().map(|k| (0..=n).map(|i| { let u = -s + 2.0 * s * i as f64 / n as f64; self.ra([k * a * u.cosh(), b * u.sinh()]) }).collect()).collect() }
            _ => { let s = far.min((far * self.a.abs()).sqrt()); vec![run(-s, s)] } }
    }
}
fn hop(f: [f32; 4]) -> [P; 2] { [[f[0], f[1]], [f[2], f[3]]] }
/// Phần đoạn thẳng nằm trong khung.
fn cat(a: P, b: P, f: [f32; 4]) -> Option<(P, P)> { let [lo, hi] = hop(f); let (mut s, mut e) = (0.0f32, 1.0f32); for k in 0..2 { let d = b[k] - a[k]; if d.abs() < 1e-6 { if a[k] < lo[k] || a[k] > hi[k] { return None; } continue; } let (x, y) = ((lo[k] - a[k]) / d, (hi[k] - a[k]) / d); s = s.max(x.min(y)); e = e.min(x.max(y)); } (s < e).then(|| (pa(a, ps(b, a), s), pa(a, ps(b, a), e))) }
fn cat_day(v: &[P], f: [f32; 4]) -> Vec<Vec<P>> {
    let mut o: Vec<Vec<P>> = vec![]; for w in v.windows(2) { let Some((a, b)) = cat(w[0], w[1], f) else { continue }; match o.last_mut() { Some(l) if dist(*l.last().unwrap(), a) < 0.05 => l.push(b), _ => o.push(vec![a, b]) } } o
}

pub struct Oxy<'a> { pub g: &'a Geo, pub ax: u32, pub pos: &'a [P], /// chỗ mà nhãn vừa dàn đã chọn
    chon: std::cell::Cell<u32> }
impl<'a> Oxy<'a> {
    pub fn new(g: &'a Geo, ax: u32, pos: &'a [P]) -> Self { Oxy { g, ax, pos, chon: Default::default() } }
    fn n(&self, id: u32) -> &Node { &self.g.n[id as usize] }
    pub fn man(&self, v: V2) -> P { self.g.at_value(self.ax, [v[0] as f32, v[1] as f32], self.pos) }
    fn tho(&self, id: u32) -> V2 { match self.pos.get(id as usize) { Some(p) => { let v = self.g.value(self.ax, *p, self.pos); let r = |x: f32| (x as f64 * 1e3).round() / 1e3; [r(v[0]), r(v[1])] } None => BAD } }
    /// Tọa độ đúng của một điểm, tính lại từ cách dựng chứ không đọc từ hình.
    pub fn tri(&self, id: u32) -> V2 { self.tri_sau(id, 14) }
    fn tri_sau(&self, id: u32, d: u8) -> V2 {
        let n = self.n(id); if d == 0 { return self.tho(id); } let p = |k: usize| self.tri_sau(n.i[k], d - 1); let f = [n.f[0] as f64, n.f[1] as f64];
        gon2(match n.k {
            K::Grid if n.i[0] == self.ax => f, K::Mid => { let (a, b) = (p(0), p(1)); [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0] } K::Sum => add(p(0), sub(p(1), p(2)), 1.0), K::Par => add(p(0), sub(p(2), p(1)), f[0]),
            K::OnSeg => { let a = p(0); add(a, sub(p(1), a), f[0]) } K::Centroid => { let (a, b, c) = (p(0), p(1), p(2)); [(a[0] + b[0] + c[0]) / 3.0, (a[1] + b[1] + c[1]) / 3.0] }
            K::Inter => { let (a, b, c, e) = (p(0), p(1), p(2), p(3)); let (u, v) = (sub(b, a), sub(e, c)); let k = cross(u, v); if k.abs() < 1e-9 { BAD } else { add(a, u, cross(sub(c, a), v) / k) } }
            K::Loc if n.i[0] == self.ax => self.loc(n, f[0], &|k| self.tri_sau(k, d - 1)), _ if id == self.n(self.ax).i[0] => [0.0; 2], _ => return self.tho(id),
        })
    }
    fn loc(&self, n: &Node, t: f64, get: &dyn Fn(u32) -> V2) -> V2 {
        let co = || self.conic_by(n.i[1], get); let kind = n.f[1];
        if kind == loc::TREN { co().map_or(BAD, |c| c.tai(t)) }
        else if kind == loc::CHAN { let (m, a, b) = (get(n.i[1]), get(n.i[2]), get(n.i[3])); let u = sub(b, a); add(a, u, dot(sub(m, a), u) / dot(u, u).max(1e-12)) }
        else if kind == loc::TIEP { let m = get(n.i[2]); co().map_or(BAD, |c| { let u = c.huong(c.tham(m)); let k = 1.0 / u[0].abs().max(u[1].abs()); add(m, u, k) }) }
        else if kind == loc::TIEU { co().and_then(|c| c.tieu().get(t as usize).copied()).unwrap_or(BAD) }
        else if kind == loc::NGOAI { let m = get(n.i[2]); co().and_then(|c| c.tiep(m).map(|k| c.tai(k[(t as usize).min(1)]))).unwrap_or(BAD) }
        else if kind == loc::VUONG { let u = sub(get(n.i[3]), get(n.i[2])); add(get(n.i[1]), [-u[1], u[0]], 1.0) }
        else if kind == loc::TAM3 { let (a, b, c) = (get(n.i[1]), get(n.i[2]), get(n.i[3])); let (u, v) = (sub(b, a), sub(c, a)); let k = 2.0 * cross(u, v); if k.abs() < 1e-9 { return BAD; } let (p, q) = (dot(u, u), dot(v, v)); add(a, [(v[1] * p - u[1] * q) / k, (u[0] * q - v[0] * p) / k], 1.0) }
        else if kind == loc::CAT { let Some([a, b]) = self.hai(n.i[2]) else { return BAD }; let a = get(a); let u = sub(get(b), a); co().and_then(|c| c.cat(a, u).get(t as usize).copied()).map_or(BAD, |k| add(a, u, k)) }
        else if kind == loc::PHAN { let (Some([a, b]), Some([c, d])) = (self.hai(n.i[1]), self.hai(n.i[2])) else { return BAD }; let (a, c) = (get(a), get(c)); let (u, v) = (sub(get(b), a), sub(get(d), c)); let k = cross(u, v); if k.abs() < 1e-9 { return BAD; } let o = add(a, u, cross(sub(c, a), v) / k); if t == 0.0 { return o; } let (u, v) = ([u[0] / len(u), u[1] / len(u)], [v[0] / len(v), v[1] / len(v)]); let w = add(u, v, t); let m = w[0].abs().max(w[1].abs()).max(1e-9); add(o, w, 1.0 / m) }
        else { BAD }
    }
    fn conic_by(&self, id: u32, get: &dyn Fn(u32) -> V2) -> Option<Conic> { let n = self.g.n.get(id as usize).filter(|n| n.k == K::Conic)?; Conic::moi(n.i[3] & 0xff, get(n.i[1]), [gon(n.f[0] as f64), gon(n.f[1] as f64)], (n.i[2] != self.ax).then(|| get(n.i[2]))) }
    pub fn conic(&self, id: u32) -> Option<Conic> { self.conic_by(id, &|k| self.tri(k)) }
    /// Hai điểm trên một đường: đường thẳng, đoạn hoặc vectơ.
    pub fn hai(&self, id: u32) -> Option<[u32; 2]> { let n = self.n(id); match n.k { K::Half => Some([n.i[1], n.i[2]]), K::Seg => Some([n.i[0], n.i[1]]), _ => None } }
    fn huong(&self, id: u32) -> Option<V2> { let [a, b] = self.hai(id)?; let u = gon2(sub(self.tri(b), self.tri(a))); (len(u) > 1e-9).then_some(u) }
    /// Vectơ chỉ phương gọn nhất, cùng hướng với hai điểm đã cho.
    pub fn cp(&self, id: u32) -> Option<V2> { let u = self.huong(id)?; Some(toi_gian(&u).map_or(u, |v| [v[0], v[1]])) }
    /// Hệ số của ax + by + c = 0, đã rút gọn, hệ số đầu dương.
    pub fn abc(&self, id: u32) -> Option<[f64; 3]> {
        let p = self.tri(self.hai(id)?[0]); let u = self.cp(id)?; let v = [u[1], -u[0], u[0] * p[1] - u[1] * p[0]]; let mut v = toi_gian(&v).map_or_else(|| { let k = if v[0].abs() > 1e-9 { v[0] } else { v[1] }; v.map(|x| x / k) }, |w| [w[0], w[1], w[2]]);
        if v[0] < -1e-12 || v[0].abs() < 1e-12 && v[1] < 0.0 { v = v.map(|x| -x); } Some(v.map(|x| if x == 0.0 { 0.0 } else { x }))
    }
    fn vec(&self, id: u32) -> bool { let n = self.n(id); n.k == K::Seg && n.line == 2 }
    fn giao(&self, a: u32, b: u32) -> Option<V2> { let ([p, q], [r, s]) = (self.hai(a)?, self.hai(b)?); let (p, q, r, s) = (self.tri(p), self.tri(q), self.tri(r), self.tri(s)); let (u, v) = (sub(q, p), sub(s, r)); let k = cross(u, v); (k.abs() > 1e-9).then(|| add(p, u, cross(sub(r, p), v) / k)) }
    /// Góc giữa hai hướng: đỉnh, hai hướng tia, và hướng gốc để viết cos. Hai vectơ thì lấy góc giữa hai vectơ, còn lại là góc giữa hai đường thẳng.
    pub fn goc(&self, a: u32, b: u32) -> Option<(V2, V2, V2)> {
        let (u, v) = (self.huong(a)?, self.huong(b)?); if self.vec(a) && self.vec(b) { return Some((self.tri(self.hai(a)?[0]), u, v)); }
        let o = self.giao(a, b)?; Some((o, u, if dot(u, v) < 0.0 { [-v[0], -v[1]] } else { v }))
    }

    // ---- chữ ----
    fn ten_diem(&self, id: u32) -> String { mo(ten(self.n(id))) }
    fn cap(v: V2) -> String { format!("({};\\,{})", lx(v[0]), lx(v[1])) }
    /// Nội dung một nhãn, viết bằng LaTeX. `kieu` là dạng đang chọn, chạm nhãn thì đổi sang dạng kế.
    pub fn chu(&self, id: u32, kieu: u32) -> Option<String> {
        let n = self.n(id); let name = |v: String| { let t = mo(ten(n)); if t.is_empty() { v } else if n.k == K::Conic { format!("({t}):\\ {v}") } else { format!("{t}:\\ {v}") } };
        Some(match n.k {
            K::Half => { let [a, b, c] = self.abc(id)?; match kieu % 3 {
                1 => { let p = self.tri(n.i[1]); let u = self.cp(id)?; name(format!("\\begin{{cases}}x={}\\\\y={}\\end{{cases}}", tong(&[(p[0], ""), (u[0], "t")]), tong(&[(p[1], ""), (u[1], "t")]))) }
                2 if b.abs() > 1e-9 => name(format!("y={}", tong(&[(gon(-a / b), "x"), (gon(-c / b), "")]))), _ => name(format!("{}{}0", tong(&[(a, "x"), (b, "y"), (c, "")]), if [a, b, c].iter().all(|v| tron(*v)) { "=" } else { "\\approx " })) } }
            K::Seg => { let v = self.huong(id)?; if kieu % 2 == 1 { let [p, q] = self.hai(id)?; let (p, q) = (self.ten_diem(p), self.ten_diem(q)); let own = mo(ten(n)); let s = if !own.is_empty() { format!("\\vec{{{own}}}") } else if p.is_empty() || q.is_empty() { String::new() } else { format!("\\vec{{{p}{q}}}") }; let l = lx(gon(dot(v, v)).sqrt()); return Some(if s.is_empty() { l } else { format!("\\left|{s}\\right|={l}") }); }
                let [p, q] = self.hai(id)?; let (p, q) = (self.ten_diem(p), self.ten_diem(q)); let own = mo(ten(n)); let v = Self::cap(v); if !own.is_empty() { format!("\\vec{{{own}}}={v}") } else if !p.is_empty() && !q.is_empty() { format!("\\vec{{{p}{q}}}={v}") } else { v } }
            K::Conic => { let c = self.conic(id)?; if c.t != TRON && kieu % 3 > 0 { c.yeu_to(kieu % 3) } else { name(c.chu(kieu)) } }
            K::Oxy => { let s = n.f[0]; if s == ve::CP { format!("\\vec{{u}}={}", Self::cap(self.cp(n.i[1])?)) }
                else if s == ve::PT { let [a, b, _] = self.abc(n.i[1])?; format!("\\vec{{n}}={}", Self::cap([a, b])) }
                else if s == ve::GOC { let (_, u, v) = self.goc(n.i[1], n.i[2])?; let d = gon(dot(u, v)); let k = gon(dot(u, u) * dot(v, v)); let c = d / k.sqrt(); let vecs = self.vec(n.i[1]) && self.vec(n.i[2]); match kieu % if vecs { 3 } else { 2 } {
                    0 => { let a = c.clamp(-1.0, 1.0).acos().to_degrees(); if (a - a.round()).abs() < 1e-5 { format!("{}^\\circ", a.round()) } else { format!("\\approx {}^\\circ", format!("{a:.1}").replace('.', "{,}")) } }
                    1 => format!("\\cos\\varphi={}", ti_can(d, k)), _ => format!("\\vec{{a}}\\cdot\\vec{{b}}={}", lx(d)) } }
                else if s == ve::KC { let (m, h) = (self.tri(n.i[1]), self.hai_chan(n)?); let d = { let [a, b, c] = self.abc_hai(n.i[2], n.i[3])?; ti_can(gon(a * m[0] + b * m[1] + c).abs(), gon(a * a + b * b)) }; if kieu % 2 == 1 { let [a, b, c] = self.abc_hai(n.i[2], n.i[3])?; let _ = h; format!("d=\\dfrac{{\\left|{}\\right|}}{{\\sqrt{{{}}}}}={d}", thay(&[a, b], &m, c), binh(&[a, b])) } else { format!("d={d}") } }
                else if s == ve::VITRI { self.vi_tri(n.i[1], n.i[2])? }
                else if s == ve::DAI { let v = sub(self.tri(n.i[2]), self.tri(n.i[1])); lx(gon(dot(v, v)).sqrt()) } else { return None } }
            k if k.is_point() => { let t = self.ten_diem(id); format!("{t}{}", Self::cap(self.tri(id))) }
            _ => return None,
        }).filter(|s| !s.contains("NaN"))
    }
    /// Vị trí tương đối của hai đường thẳng, hoặc của đường thẳng và đường conic.
    pub fn vi_tri(&self, a: u32, b: u32) -> Option<String> {
        let ten = |i: u32| { let t = mo(ten(self.n(i))); if t.is_empty() { t } else if self.n(i).k == K::Conic { format!("({t})") } else { t } }; let (p, q) = (ten(a), ten(b)); let named = !p.is_empty() && !q.is_empty(); let cau = |t: &str, d: &str| if named { format!("{p}\\text{{ {} }}{q}{d}", t.to_lowercase()) } else { format!("\\text{{{t}}}{d}") };
        if self.n(b).k == K::Conic { let c = self.conic(b)?; let m = self.tri(self.hai(a)?[0]); let u = self.huong(a)?; let k = c.cat(m, u); let v: Vec<String> = k.iter().map(|k| Self::cap(gon2(add(m, u, *k)))).collect(); return Some(match v.len() { 0 => cau("Không cắt", ""), 1 if self.cham_mot(&c, m, u, k[0]) => cau("Tiếp xúc", &format!("\\text{{ tại }}{}", v[0])), _ => cau("Cắt", &format!("\\text{{ tại }}{}", v.join(",\\ "))) }); }
        let (u, v) = (self.cp(a)?, self.cp(b)?); if cross(u, v).abs() < 1e-9 { let [x, y, z] = self.abc(a)?; let m = self.tri(self.hai(b)?[0]); return Some(if (x * m[0] + y * m[1] + z).abs() < 1e-6 { cau("Trùng", "") } else { cau("Song song với", "").replace("\\text{Song song với}", "\\text{Song song}") }); }
        let at = format!("\\text{{ tại }}{}", Self::cap(gon2(self.giao(a, b)?))); Some(if dot(u, v).abs() < 1e-9 { cau("Vuông góc với", &at).replace("\\text{Vuông góc với}", "\\text{Vuông góc}") } else { cau("Cắt", &at) })
    }
    fn cham_mot(&self, c: &Conic, m: V2, u: V2, k: f64) -> bool { let t = c.huong(c.tham(add(m, u, k))); cross(t, [u[0] / len(u), u[1] / len(u)]).abs() < 1e-3 }
    fn abc_hai(&self, p: u32, q: u32) -> Option<[f64; 3]> { let g = self.g.n.iter().position(|n| matches!(n.k, K::Half | K::Seg) && self.hai_ok(n) == [p, q])?; self.abc(g as u32) }
    fn hai_ok(&self, n: &Node) -> [u32; 2] { if n.k == K::Half { [n.i[1], n.i[2]] } else { [n.i[0], n.i[1]] } }
    fn hai_chan(&self, n: &Node) -> Option<V2> { let (m, a, b) = (self.tri(n.i[1]), self.tri(n.i[2]), self.tri(n.i[3])); let u = sub(b, a); let l = dot(u, u); (l > 1e-12).then(|| add(a, u, dot(sub(m, a), u) / l)) }

    // ---- dựng nét ----
    pub fn khung(&self) -> [f32; 4] { let f = self.g.frame(self.ax, self.pos); [f[0] + 2.0, f[1] + 4.0, f[2] - 4.0, f[3] - 2.0] }
    fn xa(&self, c: V2) -> f64 { let f = self.khung(); [[f[0], f[1]], [f[2], f[1]], [f[0], f[3]], [f[2], f[3]]].iter().map(|p| { let v = self.g.value(self.ax, *p, self.pos); len(sub([v[0] as f64, v[1] as f64], c)) }).fold(1.0, f64::max) * 1.05 }
    pub fn duong_conic(&self, id: u32) -> Vec<Vec<P>> { let Some(c) = self.conic(id) else { return vec![] }; let f = self.khung(); c.nhanh(self.xa(c.c)).iter().flat_map(|v| cat_day(&v.iter().map(|q| self.man(*q)).collect::<Vec<_>>(), f)).collect() }
    /// Đường thẳng phụ qua hai điểm (theo tọa độ), chỉ lấy phần trong khung.
    fn thang(&self, a: V2, u: V2) -> Option<(P, P)> { let (p, q) = (self.man(a), self.man(add(a, u, 1.0))); let d = pn(ps(q, p)); let p = pa(p, d, 0.0); cat(pa(p, d, -9000.0), pa(p, d, 9000.0), self.khung()) }
    fn mui(pen: Pen, a: P, b: P, dash: u8, o: &mut Vec<Seg>) { if dist(a, b) < 1.0 { return; } Geo::path(pen, &[a, b], dash, o); let u = pn(ps(a, b)); let k = 14.0 + pen.base * 2.4; for s in [0.42f32, -0.42] { let (y, x) = s.sin_cos(); Geo::path(pen, &[b, pa(b, [u[0] * x - u[1] * y, u[0] * y + u[1] * x], k)], 0, o); } }
    fn vuong(pen: Pen, a: P, u: P, v: P, o: &mut Vec<Seg>) { let k = 15.0; let (p, q) = (pa(a, u, k), pa(a, v, k)); Geo::path(pen, &[p, pa(p, v, k)], 0, o); Geo::path(pen, &[pa(p, v, k), q], 0, o); }
    /// Gốc và ngọn của vectơ chỉ phương, pháp tuyến khi vẽ: chọn chỗ đặt sao cho mũi tên nằm trong khung.
    fn mui_ten(&self, n: &Node) -> Option<(P, P, P)> {
        let [a, b] = self.hai(n.i[1])?; let (a, b) = (self.tri(a), self.tri(b)); let u = self.cp(n.i[1])?; let [x, y, _] = self.abc(n.i[1])?; let d = if n.f[0] == ve::CP { u } else { [x, y] }; let f = self.khung(); let ok = |p: P| p[0] > f[0] && p[0] < f[2] && p[1] > f[1] && p[1] < f[3];
        let mut c = if n.f[0] == ve::CP { vec![a, b] } else { vec![b, a] }; for k in 1..12 { for s in [1.0, -1.0] { c.push(add(a, u, s * k as f64)); } } for k in 0..12 { for s in [0.5, -0.5] { c.push(add(a, u, s * (2 * k + 1) as f64)); } }
        let at = c.iter().copied().find(|c| ok(self.man(*c)) && ok(self.man(add(*c, d, 1.0)))).unwrap_or(c[0]); Some((self.man(at), self.man(add(at, d, 1.0)), pn(ps(self.man(add(at, u, 1.0)), self.man(at)))))
    }
    pub fn dung(&self, id: u32, o: &mut Vec<Seg>) {
        let n = self.n(id); let thin = Pen { base: (n.pen.base * 0.7).clamp(1.0, 3.0), ..n.pen };
        match n.k {
            K::Conic => for v in self.duong_conic(id) { Geo::path(n.pen, &v, Geo::style(n.line), o); },
            K::Oxy => { let s = n.f[0];
                if s == ve::CP || s == ve::PT { if let Some((a, b, u)) = self.mui_ten(n) { Self::mui(n.pen, a, b, 0, o); if s == ve::PT { Self::vuong(thin, a, u, pn(ps(b, a)), o); } } }
                else if s == ve::GOC { let Some((c, u, v)) = self.goc(n.i[1], n.i[2]) else { return }; let c0 = self.man(c); let (p, q) = (ps(self.man(add(c, u, 1.0)), c0), ps(self.man(add(c, v, 1.0)), c0)); let (a0, mut d) = (p[1].atan2(p[0]), q[1].atan2(q[0])); d -= a0; let pi = std::f32::consts::PI; if d > pi { d -= 2.0 * pi; } if d < -pi { d += 2.0 * pi; }
                    // hai vectơ khác gốc: dời vectơ thứ hai về cùng gốc bằng nét đứt
                    if self.vec(n.i[1]) && self.vec(n.i[2]) { let k = self.hai(n.i[2]).unwrap(); if dist(self.pos[k[0] as usize], c0) > 1.0 { Self::mui(thin, c0, pa(c0, q, 1.0), 1, o); } }
                    if (d.abs() - pi / 2.0).abs() < 1e-3 { Self::vuong(thin, c0, pn(p), pn(q), o); return; } let r = self.ban_kinh(n); let v: Vec<P> = (0..=18).map(|i| { let t = a0 + d * i as f32 / 18.0; [c0[0] + r * t.cos(), c0[1] + r * t.sin()] }).collect(); if d.abs() > 1e-3 { Geo::path(thin, &v, 0, o); } }
                else if s == ve::KC { let Some(h) = self.hai_chan(n) else { return }; let (m, h) = (self.pos[n.i[1] as usize], self.man(h)); if dist(m, h) < 1.0 { return; } Geo::path(thin, &[m, h], 1, o); let (a, b) = (self.pos[n.i[2] as usize], self.pos[n.i[3] as usize]); let e = if dist(a, h) > dist(b, h) { a } else { b }; if dist(m, h) > 24.0 { Self::vuong(thin, h, pn(ps(m, h)), pn(ps(e, h)), o); }
                    // chân nằm ngoài đoạn thì kéo dài thêm bằng nét đứt
                    if !self.g.n.iter().any(|q| q.k == K::Half && q.vis && [q.i[1], q.i[2]] == [n.i[2], n.i[3]]) { let l = dist(a, b); if dist(a, h) + dist(h, b) > l + 1.0 { Geo::path(thin, &[if dist(a, h) < dist(b, h) { a } else { b }, h], 1, o); } } }
                else if s == ve::DAI { Geo::path(thin, &[self.pos[n.i[1] as usize], self.pos[n.i[2] as usize]], 1, o); }
                else if s == ve::PHU { let Some(c) = self.conic(n.i[1]) else { return }; let [a, b] = c.truc(); let mut line = |p: V2, q: V2| if let Some((x, y)) = cat(self.man(c.ra(p)), self.man(c.ra(q)), self.khung()) { Geo::path(thin, &[x, y], 1, o); };
                    match c.t { HYP | HYP_D => { let e = [[-a, -b], [a, -b], [a, b], [-a, b]]; for k in 0..4 { line(e[k], e[(k + 1) % 4]); } for s in [1.0, -1.0] { if let Some((x, y)) = self.thang(c.c, sub(c.ra([a, s * b]), c.c)) { Geo::path(thin, &[x, y], 1, o); } } }
                        ELIP => { let e = [[-a, -b], [a, -b], [a, b], [-a, b]]; for k in 0..4 { line(e[k], e[(k + 1) % 4]); } }
                        _ => {} } }
                else if s == ve::CHUAN { let Some(c) = self.conic(n.i[1]) else { return }; let Some((_, d)) = c.sai() else { return }; let far = self.xa(c.c); let up = c.t == ELIP && c.b > c.a; let mut line = |p: V2, q: V2| if let Some((x, y)) = cat(self.man(c.ra(p)), self.man(c.ra(q)), self.khung()) { Geo::path(thin, &[x, y], 1, o); }; let two = [d, -d]; for d in if matches!(c.t, PARA | PARA_D) { &two[..1] } else { &two[..] } { if up { line([-far, *d], [far, *d]); } else { line([*d, -far], [*d, far]); } } } }
            K::Nhan => { if let Some((l, at, _)) = self.nhan(id) { let w = Pen { base: (n.pen.base * 0.62).clamp(1.1, 2.3), ..n.pen }; for l in l.iter() { let v: Vec<P> = l.iter().map(|p| [p[0] + at[0], p[1] + at[1]]).collect(); de::ink(&v, w.base, Feel { direction: false, ..w.feel }, o); } } }
            _ => {}
        }
    }
    fn ban_kinh(&self, n: &Node) -> f32 { let k = |id: u32| if self.vec(id) { self.hai(id).map_or(100.0, |[a, b]| dist(self.pos[a as usize], self.pos[b as usize])) } else { 100.0 }; 38.0f32.min(k(n.i[1]) * 0.45).min(k(n.i[2]) * 0.45).max(12.0) }

    // ---- chỗ đặt nhãn ----
    /// Các chỗ có thể đặt: điểm neo và hướng đẩy chữ ra xa.
    fn cho(&self, id: u32) -> Vec<(P, P)> {
        let n = self.n(id); let hai_ben = |a: P, b: P, t: &[f32]| -> Vec<(P, P)> { let u = pn(ps(b, a)); let m = if u[0] < 0.0 || u[0].abs() < 0.05 && u[1] > 0.0 { [-u[1], u[0]] } else { [u[1], -u[0]] }; let mut o = vec![]; for t in t { for s in [1.0, -1.0] { o.push((pa(a, ps(b, a), *t), [m[0] * s, m[1] * s])); } } o };
        match n.k {
            K::Half => { let [a, _] = self.hai(id).unwrap(); let Some(u) = self.huong(id) else { return vec![] }; let Some((p, q)) = self.thang(self.tri(a), u) else { return vec![] }; let (p, q) = if p[1] > q[1] || (p[1] - q[1]).abs() < 1.0 && p[0] < q[0] { (p, q) } else { (q, p) }; hai_ben(p, q, &[0.8, 0.9, 0.7, 0.15, 0.25, 0.6, 0.4]) }
            K::Seg => { let (a, b) = (self.pos[n.i[0] as usize], self.pos[n.i[1] as usize]); let mut v = hai_ben(a, b, &[0.55, 0.75, 0.35, 0.88, 0.2]); if n.line == 2 { v.push((b, pn(ps(b, a)))); for k in [0.9f32, -0.9] { let (s, e) = k.sin_cos(); let u = pn(ps(b, a)); v.push((b, [u[0] * e - u[1] * s, u[0] * s + u[1] * e])); } } v }
            K::Conic => { let Some(c) = self.conic(id) else { return vec![] }; let f = self.khung(); let v = self.duong_conic(id); let tam = self.man(c.c); let mut o = vec![];
                if matches!(c.t, TRON | ELIP) { for d in [50.0f64, 130.0, -50.0, -130.0, 90.0, -90.0] { let p = self.man(c.tai(d.to_radians())); if p[0] > f[0] && p[0] < f[2] && p[1] > f[1] && p[1] < f[3] { o.push((p, pn(ps(p, tam)))); } } }
                else { for v in v.iter() { let k = v.len(); for i in [k * 9 / 10, k / 10, k * 3 / 4, k / 4] { let i = i.clamp(1, k - 2); let u = pn(ps(v[i + 1], v[i - 1])); for s in [1.0, -1.0] { o.push((v[i], [u[1] * s, -u[0] * s])); } } } } o }
            K::Oxy => { let s = n.f[0]; if s == ve::CP || s == ve::PT { self.mui_ten(n).map_or(vec![], |(a, b, _)| { let mut v = hai_ben(a, b, &[0.6, 0.85, 0.4]); v.push((b, pn(ps(b, a)))); v }) }
                else if s == ve::GOC { let Some((c, u, v)) = self.goc(n.i[1], n.i[2]) else { return vec![] }; let o = self.man(c); let (p, q) = (pn(ps(self.man(add(c, u, 1.0)), o)), pn(ps(self.man(add(c, v, 1.0)), o))); let m = [p[0] + q[0], p[1] + q[1]]; let m = if m[0].hypot(m[1]) < 0.05 { [p[1], -p[0]] } else { pn(m) }; let r = self.ban_kinh(n); { let mut c = vec![]; for k in [0.0f32, 30.0, 70.0, 110.0] { for t in [0.0f32, 0.3, -0.3, 0.55, -0.55] { let (s, e) = t.sin_cos(); let m = [m[0] * e - m[1] * s, m[0] * s + m[1] * e]; c.push((pa(o, m, r + k), m)); } } c } }
                else if s == ve::VITRI { let c = if self.n(n.i[2]).k == K::Conic { self.conic(n.i[2]).map(|c| self.man(c.c)) } else { self.giao(n.i[1], n.i[2]).map(|c| self.man(c)) }; let f = self.khung(); let g = [(f[0] + f[2]) / 2.0, f[3] - 24.0]; let mut v = vec![(g, [0.0, 1.0]), ([f[0], g[1]], [-1.0, 0.0]), ([f[2], g[1]], [1.0, 0.0])]; if let Some(c) = c { for d in [[0.8, -0.6], [-0.8, -0.6], [0.8, 0.6], [-0.8, 0.6]] { v.push((c, d)); } } v }
                else { let b = if s == ve::KC { self.hai_chan(n).map(|h| self.man(h)) } else { Some(self.pos[n.i[2] as usize]) }; b.map_or(vec![], |b| hai_ben(self.pos[n.i[1] as usize], b, &[0.5, 0.7, 0.3, 0.85, 0.15])) } }
            _ => { let p = self.pos[id as usize]; [[0.8, -0.6], [-0.8, -0.6], [0.8, 0.6], [-0.8, 0.6], [1.0, 0.0], [-1.0, 0.0], [0.0, -1.0], [0.0, 1.0]].iter().map(|d| (p, *d)).collect() }
        }
    }
    /// Hộp chữ quanh nhãn: các đường bút theo gốc riêng, gốc trên bảng, hộp trái trên phải dưới.
    pub fn nhan(&self, id: u32) -> Option<(Rc<Vec<Line>>, P, [f32; 4])> { let t = self.nhan_het(); let q = t.iter().find(|q| q.0 == id)?; self.chon.set(q.2); Some(q.1.clone()) }
    /// Xếp chỗ cho mọi nhãn một lượt. Kết quả giữ lại, dùng cho tới khi hình đổi.
    fn nhan_het(&self) -> Rc<Vec<Dat>> {
        thread_local!(static T: RefCell<(u64, Rc<Vec<Dat>>)> = RefCell::new((0, Rc::default()))); let mut h = std::hash::DefaultHasher::new(); self.ax.hash(&mut h); for (n, p) in self.g.n.iter().zip(self.pos) { (n.k as u8, n.i, n.f.map(f32::to_bits), n.line, n.name, n.vis, n.pen.base.to_bits(), p.map(f32::to_bits)).hash(&mut h); }
        let h = h.finish() | 1; if let Some(q) = T.with(|t| { let t = t.borrow(); (t.0 == h).then(|| t.1.clone()) }) { return q; } let q = Rc::new(self.xep_nhan()); T.with(|t| *t.borrow_mut() = (h, q.clone())); q
    }
    fn xep_nhan(&self) -> Vec<Dat> {
        let mut old: Vec<[f32; 4]> = vec![]; let mut ra = vec![]; let can = self.vat_can();
        for j in 0..self.g.n.len() as u32 { let n = self.n(j); if !n.vis || n.k != K::Nhan || n.i[0] != self.ax { continue; }
            let one = self.chu(n.i[1], n.i[2]).and_then(|s| { let (l, [w, a, d]) = chu_nho(&s); let mut best: Option<(f32, [f32; 4], u32)> = None; let cho = self.cho(n.i[1]); let so_cho = cho.len();
                // hết chỗ trống sát hình thì mới lùi chữ ra xa dần
                for (muc, (lui, phat)) in [(0.0f32, 0.0f32), (24.0, 14.0), (52.0, 26.0), (86.0, 44.0)].into_iter().enumerate() { if muc > 0 && n.i[3] == 0 && best.is_some_and(|b| b.0 < 25.0 + phat) { break; } for (k, (p, m)) in cho.iter().copied().enumerate() { let e = lui + (m[0].abs() * w + m[1].abs() * (a + d)) / 2.0 + 11.0 + n.pen.base; let c = pa(p, m, e); let f = self.khung(); let c = [c[0].clamp(f[0] + w / 2.0, (f[2] - w / 2.0).max(f[0] + w / 2.0)), c[1].clamp(f[1] + (a + d) / 2.0, (f[3] - (a + d) / 2.0).max(f[1] + (a + d) / 2.0))];
                    let r = [c[0] - w / 2.0, c[1] - (a + d) / 2.0, c[0] + w / 2.0, c[1] + (a + d) / 2.0]; let i = (muc * so_cho + k) as u32; let v = if n.i[3] == i + 1 { -1.0 } else { self.vuong_viu(r, &old, &can) + phat + k as f32 * 3.0 }; if best.is_none_or(|b| v < b.0) { best = Some((v, r, i)); } } }
                // vẫn vướng thì dò từng ô quanh hình, lấy ô trống gần nhất
                if if n.i[3] == 0 { best.is_some_and(|b| b.0 >= 40.0) } else { n.i[3] > 1000 } { let f = self.khung(); let c0 = cho[0].0; for a1 in -15..=15i32 { for a2 in -11..=11i32 {
                    let c = [c0[0] + a1 as f32 * 34.0, c0[1] + a2 as f32 * 26.0]; let r = [c[0] - w / 2.0, c[1] - (a + d) / 2.0, c[0] + w / 2.0, c[1] + (a + d) / 2.0]; let i = 1000 + ((a1 + 15) * 23 + a2 + 11) as u32; let ngoai = r[0] < f[0] || r[1] < f[1] || r[2] > f[2] || r[3] > f[3]; let xa = 24.0 + 0.08 * dist(c, c0) + if ngoai { 16.0 } else { 0.0 };
                    if n.i[3] == i + 1 { best = Some((-1.0, r, i)); } else if n.i[3] == 0 && best.is_none_or(|b| xa < b.0) && r[0] >= (f[0] - 190.0).max(20.0) && r[1] >= f[1] - 60.0 && r[2] <= (f[2] + 190.0).min(crate::PAGE_W - 20.0) && r[3] <= f[3] + 60.0 { let v = self.vuong_viu(r, &old, &can) + xa; if best.is_none_or(|b| v < b.0) { best = Some((v, r, i)); } } } } }
                best.map(|(_, r, k)| { let r = [r[0] + n.f[0], r[1] + n.f[1], r[2] + n.f[0], r[3] + n.f[1]]; ((l, [r[0], r[1] + a], r), k) }) });
            if let Some((q, k)) = one { old.push(q.2); ra.push((j, q, k)); } }
        ra
    }
    /// Mọi nét hình mà chữ nên tránh, thành các đoạn thẳng.
    fn vat_can(&self) -> Vec<(P, P)> {
        let mut o = vec![]; let q = |i: u32| self.pos[i as usize]; for (k0, n) in self.g.n.iter().enumerate() { if !n.vis { continue; } match n.k { K::Seg => o.push((q(n.i[0]), q(n.i[1]))), K::Half if n.i[0] == self.ax => { let (a, u) = (q(n.i[1]), pn(ps(q(n.i[2]), q(n.i[1])))); o.push((pa(a, u, -9000.0), pa(a, u, 9000.0))); } K::Conic if n.i[0] == self.ax => for v in self.duong_conic(k0 as u32) { for w in v.chunks(6) { o.push((w[0], w[w.len() - 1])); } },
            K::Oxy if n.i[0] == self.ax && (n.f[0] == ve::CP || n.f[0] == ve::PT) => if let Some((a, b, _)) = self.mui_ten(n) { o.push((a, b)); }, K::Oxy if n.i[0] == self.ax && (n.f[0] == ve::CHUAN || n.f[0] == ve::PHU || n.f[0] == ve::GOC) => { let mut v = vec![]; self.dung(k0 as u32, &mut v); for w in v.chunks(8) { o.push((w[0].a, w[w.len() - 1].b)); } } K::Oxy if n.i[0] == self.ax && n.f[0] == ve::KC => if let Some(h) = self.hai_chan(n) { o.push((q(n.i[1]), self.man(h))); }, K::Oxy if n.i[0] == self.ax && n.f[0] == ve::DAI => o.push((q(n.i[1]), q(n.i[2]))), k if k.is_point() && k != K::Off => { let p = self.pos[k0]; o.push((pa(p, [6.0, 6.0], -1.0), pa(p, [6.0, 6.0], 1.0))); } _ => {} } } o.retain(|e| e.0[0].is_finite() && e.1[0].is_finite()); o
    }
    /// Nhãn đang đè lên thứ khác bao nhiêu, 0 là thoáng.
    pub fn de_len(&self, id: u32) -> f32 { let mut old = vec![]; let mut r = None; for j in 0..=id { let n = self.n(j); if n.k == K::Nhan && n.vis && n.i[0] == self.ax { if let Some(q) = self.nhan(j) { if j == id { r = Some(q.2); } else { old.push(q.2); } } } } r.map_or(0.0, |r| self.vuong_viu(r, &old, &self.vat_can())) }
    /// Điểm phạt của một hộp chữ: đè nhãn khác nặng nhất, rồi tới đè nét hình, đè trục số.
    fn vuong_viu(&self, r: [f32; 4], old: &[[f32; 4]], can: &[(P, P)]) -> f32 {
        let mut s = 0.0; for o in old { if r[0] < o[2] + 6.0 && r[2] > o[0] - 6.0 && r[1] < o[3] + 3.0 && r[3] > o[1] - 3.0 { s += 300.0; } }
        let o = self.pos[self.ax as usize]; if r[1] < o[1] + 34.0 && r[3] > o[1] { s += 70.0; } if r[0] < o[0] && r[2] > o[0] - 32.0 { s += 70.0; } for (a, b) in can { if let Some((a, b)) = cat(*a, *b, r) { s += 25.0 + dist(a, b) * 0.6; } } s
    }
}
/// Chữ công thức dàn sẵn, giữ lại để lúc kéo hình khỏi dàn lại.
fn chu_nho(s: &str) -> (Rc<Vec<Line>>, [f32; 3]) {
    type Kho = HashMap<String, (Rc<Vec<Line>>, [f32; 3])>; thread_local!(static T: RefCell<Kho> = RefCell::new(HashMap::new()));
    T.with(|t| { let mut t = t.borrow_mut(); if let Some(q) = t.get(s) { return q.clone(); } if t.len() > 400 { t.clear(); } let (l, z) = de::cong_thuc(&format!("$\\displaystyle {s}$"), 29.0); let q = (Rc::new(l), z); t.insert(s.into(), q.clone()); q })
}

// ---- viết số và phương trình ----
/// Nhân lên thành các số nguyên nhỏ nhất, giữ dấu. Có số vô tỉ thì chịu.
pub fn toi_gian(v: &[f64]) -> Option<Vec<f64>> {
    let q = (1..=240u32).find(|q| v.iter().all(|x| { let y = x * *q as f64; (y - y.round()).abs() < 1e-7 * *q as f64 * (1.0 + x.abs()) && y.abs() < 1e5 }))?; let w: Vec<i64> = v.iter().map(|x| (x * q as f64).round() as i64).collect(); fn uoc(a: i64, b: i64) -> i64 { if b == 0 { a.abs() } else { uoc(b, a % b) } } let g = w.iter().fold(0, |a, b| uoc(a, *b)); if g == 0 { return None; } Some(w.iter().map(|x| (x / g) as f64).collect())
}
/// Số viết gọn. Dạng a + b√c có nhiều cách ghép nên phải khớp rất sát mới nhận, không thì ghi số thập phân.
fn so(v: f64) -> String {
    let s = so_gan(v); let Some(k) = s.rfind(['+', '-']).filter(|k| *k > 0) else { return s }; if !s.contains('√') { return s; }
    let ps = |t: &str| -> f64 { let (a, b) = t.split_once('/').unwrap_or((t, "1")); let a = a.replace(',', "."); let n = match a.split_once('√') { Some((k, r)) => (if k.is_empty() { 1.0 } else { k.parse().unwrap_or(f64::NAN) }) * r.parse::<f64>().unwrap_or(f64::NAN).sqrt(), None => a.parse().unwrap_or(f64::NAN) }; n / b.parse::<f64>().unwrap_or(f64::NAN) };
    let (a, b) = (ps(&s[..k]), ps(&s[k + 1..])); let w = if s.as_bytes()[k] == b'-' { a - b } else { a + b }; if (w - v).abs() < 1e-10 * (1.0 + v.abs()) { return if a < 0.0 && w > 0.0 && s.as_bytes()[k] == b'+' { format!("{}-{}", &s[k + 1..], &s[1..k]) } else { s }; }
    format!("{}", (v * 100.0).round() / 100.0).replace('.', ",")
}
/// Một số viết bằng LaTeX.
pub fn lx(v: f64) -> String {
    if !v.is_finite() { return "NaN".into(); } let s = so(v); let (neg, t) = match s.strip_prefix('-') { Some(t) => ("-", t), None => ("", &s[..]) }; if t.contains(['+', '-', 'π', 'e']) { return if t.contains(['π', 'e']) { format!("{}", (v * 100.0).round() / 100.0).replace('.', "{,}") } else { can(&s) }; }
    match t.split_once('/') { Some((a, b)) => format!("{neg}\\dfrac{{{}}}{{{b}}}", can(a)), None => format!("{neg}{}", can(t)) }
}
/// Số này viết ra được đúng, không phải làm tròn.
fn tron(v: f64) -> bool { !so(v).contains(',') || (v * 100.0 - (v * 100.0).round()).abs() < 1e-6 }
fn can(s: &str) -> String { let mut o = String::new(); let mut c = s.chars().peekable(); while let Some(k) = c.next() { if k == '√' { o += "\\sqrt{"; while let Some(d) = c.next_if(|d| d.is_ascii_digit()) { o.push(d); } o.push('}'); } else if k == ',' { o += "{,}"; } else { o.push(k); } } o }
/// p/√q trục căn: 3/√5 thành 3√5/5.
fn ti_can(p: f64, q: f64) -> String { if q.fract() == 0.0 && p.fract() == 0.0 && q < 4e4 && q > 0.0 { let (mut k, mut r) = (1.0, q); let mut d = 2.0; while d * d <= r { while r % (d * d) == 0.0 { r /= d * d; k *= d; } d += 1.0; } if r > 1.0 { let m = k * r; let v = toi_gian(&[p, m]); if let Some(v) = v { let a = v[0].abs(); let s = if p < 0.0 { "-" } else { "" }; let top = if a == 1.0 { format!("\\sqrt{{{r}}}") } else { format!("{a}\\sqrt{{{r}}}") }; return if a == 0.0 { "0".into() } else if v[1] == 1.0 { format!("{s}{top}") } else { format!("{s}\\dfrac{{{top}}}{{{}}}", v[1]) }; } } } lx(p / q.sqrt()) }
/// Tổng các số hạng: bỏ hệ số 1, bỏ số hạng 0.
pub fn tong(v: &[(f64, &str)]) -> String {
    let mut o = String::new(); for (k, x) in v { if k.abs() < 1e-9 { continue; } let a = lx(k.abs()); let a = if a == "1" && !x.is_empty() { String::new() } else if a[1..].contains(['+', '-']) && (!x.is_empty() || *k < 0.0) { format!("({a})") } else { a }; o += if *k < 0.0 { "-" } else if o.is_empty() { "" } else { "+" }; o += &a; o += x; } if o.is_empty() { "0".into() } else { o }
}
fn ngoac(v: f64) -> String { if v < 0.0 { format!("({})", lx(v)) } else { lx(v) } }
/// Phần thay số: 3·1 - 4·2 + 5.
fn thay(a: &[f64], m: &[f64], c: f64) -> String { let mut o = String::new(); for (k, x) in a.iter().zip(m) { if *k == 0.0 { continue; } if *k < 0.0 { o += "-"; } else if !o.is_empty() { o += "+"; } o += &format!("{}\\cdot {}", lx(k.abs()), ngoac(*x)); } if c != 0.0 { o += if c < 0.0 { "-" } else { "+" }; o += &lx(c.abs()); } o }
fn binh(a: &[f64]) -> String { a.iter().filter(|k| **k != 0.0).map(|k| format!("{}^2", ngoac(*k))).collect::<Vec<_>>().join("+") }
impl Conic {
    /// Các yếu tố: dạng 1 là a, b, c (hay p) và tiêu cự, dạng 2 là tâm sai và đường chuẩn.
    fn yeu_to(&self, k: u32) -> String {
        let r = |v: f64| lx(gon(v).max(0.0).sqrt()); let (l, s) = if self.t == ELIP { (self.a.max(self.b), self.a.min(self.b)) } else { let [a, b] = self.truc(); (gon(a * a), gon(b * b)) }; let c2 = if self.t == ELIP { l - s } else { l + s }; let up = self.dung() || self.t == ELIP && self.b > self.a; let x = if up { "y" } else { "x" }; let c0 = if up { self.c[1] } else { self.c[0] };
        if matches!(self.t, PARA | PARA_D) { let p = self.a / 2.0; return if k == 1 { format!("p={},\\ F{}", lx(p.abs()), Oxy::cap(gon2(self.tieu()[0]))) } else { format!("e=1,\\ \\Delta:\\ {x}={}", lx(gon(c0 - p / 2.0))) }; }
        if k == 1 { format!("a={},\\ b={},\\ c={}", r(l), r(s), r(c2)) } else { let e = ti_can(gon(c2), gon(c2 * l)); let d = ti_can(gon(l), gon(c2)); let pm = if c0.abs() < 1e-9 { format!("\\pm {d}") } else { format!("{}\\pm {d}", lx(c0)) }; format!("e={e},\\ {x}={pm}") }
    }
    /// Phương trình: dạng chính tắc, hoặc dạng khai triển của đường tròn.
    pub fn chu(&self, kieu: u32) -> String {
        let sh = |x: &str, c: f64| if c.abs() < 1e-9 { format!("{x}^2") } else { format!("({})^2", tong(&[(1.0, x), (-c, "")])) }; let (x, y) = (sh("x", self.c[0]), sh("y", self.c[1])); let one = |x: &str, c: f64| if c.abs() < 1e-9 { x.to_string() } else { format!("({})", tong(&[(1.0, x), (-c, "")])) };
        let fr = |t: &str, a: f64| if (a - 1.0).abs() < 1e-9 { t.to_string() } else if let Some(v) = toi_gian(&[a, 1.0]).filter(|v| v[1] != 1.0 && v[1] < 200.0) { format!("\\dfrac{{{}{t}}}{{{}}}", if v[1] == 1.0 { String::new() } else { format!("{}", v[1]) }, v[0]).replace("}{1}", "}{1}") } else { format!("\\dfrac{{{t}}}{{{}}}", lx(a)) };
        match self.t { TRON if kieu % 2 == 1 => format!("x^2+y^2{}=0", { let s = tong(&[(-2.0 * self.c[0], "x"), (-2.0 * self.c[1], "y"), (gon(dot(self.c, self.c) - self.a), "")]); if s == "0" { String::new() } else if s.starts_with('-') { s } else { format!("+{s}") } }), TRON => format!("{x}+{y}={}", lx(self.a)),
            ELIP => format!("{}+{}=1", fr(&x, self.a), fr(&y, self.b)), HYP => format!("{}-{}=1", fr(&x, self.a), fr(&y, self.b)), HYP_D => format!("{}-{}=1", fr(&y, self.b), fr(&x, self.a)),
            PARA => format!("{y}={}", tong(&[(self.a, &one("x", self.c[0]))])), _ => format!("{x}={}", tong(&[(self.a, &one("y", self.c[1]))])) }
    }
}

// ---- móc vào hình sống ----
/// Tọa độ trên bảng của một điểm `K::Loc`, tính lúc mới có các điểm đứng trước nó.
pub fn eval_loc(g: &Geo, n: &Node, t: f32, pos: &[P]) -> P { let ax = n.i[0]; if g.n.get(ax as usize).is_none_or(|a| a.k != K::Axes) { return [f32::NAN; 2]; } let o = Oxy::new(g, ax, pos); let v = o.loc(n, t as f64, &|k| o.tri(k)); if v[0].is_finite() && v[1].is_finite() { o.man(v) } else { [f32::NAN; 2] } }
pub fn build(g: &Geo, id: u32, pos: &[P], out: &mut Vec<Seg>) { let ax = g.n[id as usize].i[0]; if g.n.get(ax as usize).is_some_and(|a| a.k == K::Axes) { Oxy::new(g, ax, pos).dung(id, out); } }
/// Kéo một điểm `K::Loc`: chỉ điểm chạy trên conic mới có tham số để đổi.
pub fn keo_loc(g: &Geo, id: u32, to: P, pos: &[P]) -> Option<f32> { let n = &g.n[id as usize]; if n.f[1] != loc::TREN { return None; } let o = Oxy::new(g, n.i[0], pos); let v = g.value(n.i[0], to, pos); Some(o.conic(n.i[1])?.tham([v[0] as f64, v[1] as f64]) as f32) }
/// Nút còn chỗ dựa hay không, để xóa theo khi hình gốc mất.
pub fn mat(g: &Geo, n: &Node) -> bool { Geo::deps(n).iter().any(|&i| { let m = &g.n[i as usize]; !m.vis && !m.k.is_point() }) || n.k == K::Nhan && !g.n[n.i[1] as usize].vis }
/// Hệ trục mà một nút của phần này nằm trên.
pub fn truc(n: &Node) -> Option<u32> { matches!(n.k, K::Loc | K::Conic | K::Oxy | K::Nhan).then_some(n.i[0]) }

// ---- công cụ bút ----
/// Đặt một điểm. `hien`: có chấm trên bảng; không thì chỉ là mốc ngầm, vẫn kéo được.
pub fn moc(g: &mut Geo, s: Snap, pen: Pen, hien: bool) -> u32 { let cu: Vec<bool> = g.n.iter().map(|n| n.vis).collect(); let i = g.point(s, pen, false); if !hien { g.n[i as usize].vis = cu.get(i as usize).copied().unwrap_or(false); } i }
fn loc_moi(g: &mut Geo, ax: u32, kind: f32, t: f32, d: [u32; 3], pen: Pen, hien: bool) -> u32 { moc(g, Snap::New(K::Loc, [ax, d[0], d[1], d[2]], [t, kind]), pen, hien) }
pub fn ghi(g: &mut Geo, ax: u32, id: u32, kieu: u32, pen: Pen) { if let Some(n) = g.n.iter_mut().find(|n| n.k == K::Nhan && n.i[1] == id) { if !n.vis { n.vis = true; n.i[2] = kieu; n.f = [0.0; 2]; n.pen = pen; } return; } g.push(K::Nhan, [ax, id, kieu, 0], [0.0; 2], pen); }
pub fn net(g: &mut Geo, ax: u32, kind: f32, d: [u32; 3], pen: Pen, chu: bool) -> u32 { let i = g.push(K::Oxy, [ax, d[0], d[1], d[2]], [kind, 0.0], pen); if chu { ghi(g, ax, i, 0, pen); } i }
pub fn vecto(g: &mut Geo, ax: u32, a: u32, b: u32, pen: Pen, chu: bool) -> u32 { let i = g.seg(a, b, 2, pen); if chu { ghi(g, ax, i, 0, pen); } i }
pub fn duong(g: &mut Geo, ax: u32, a: u32, b: u32, line: u8, pen: Pen) -> u32 { let i = g.push(K::Half, [ax, a, b, 0], [0.0; 2], pen); g.n[i as usize].line = line; ghi(g, ax, i, 0, pen); i }
/// `qua` là `None` thì kích thước lấy theo `f`.
pub fn cong(g: &mut Geo, ax: u32, t: u32, tam: u32, qua: Option<u32>, f: V2, line: u8, pen: Pen) -> Option<u32> {
    let i = g.push(K::Conic, [ax, tam, qua.unwrap_or(ax), t], [f[0] as f32, f[1] as f32], pen); g.n[i as usize].line = line; { let p = g.eval(); Oxy::new(g, ax, &p).conic(i)?; } ghi(g, ax, i, 0, pen); if matches!(t, HYP | HYP_D) { net(g, ax, ve::PHU, [i, ax, ax], pen, false); } Some(i)
}
pub fn tiep_tai(g: &mut Geo, ax: u32, c: u32, m: u32, pen: Pen) -> u32 { let x = loc_moi(g, ax, loc::TIEP, 0.0, [c, m, ax], pen, false); duong(g, ax, m, x, 0, pen) }
pub fn tiep_tu(g: &mut Geo, ax: u32, c: u32, m: u32, pen: Pen) -> bool { let ok = { let p = g.eval(); let o = Oxy::new(g, ax, &p); o.conic(c).is_some_and(|q| q.tiep(o.tri(m)).is_some()) }; if ok { for k in [0.0, 1.0] { let t = loc_moi(g, ax, loc::NGOAI, k, [c, m, ax], pen, true); duong(g, ax, m, t, 0, pen); } } ok }
/// Tiêu điểm, trả về các điểm đã đặt.
pub fn tieu(g: &mut Geo, ax: u32, c: u32, pen: Pen, chu: bool) -> Vec<u32> { let n = { let p = g.eval(); Oxy::new(g, ax, &p).conic(c).map_or(0, |c| c.tieu().len()) }; (0..n).map(|k| { let f = loc_moi(g, ax, loc::TIEU, k as f32, [c, ax, ax], pen, true); if chu { ghi(g, ax, f, 0, pen); } f }).collect() }
/// Đường qua `m`, song song hay vuông góc với đường qua hai điểm.
pub fn qua(g: &mut Geo, ax: u32, m: u32, h: [u32; 2], vuong: bool, pen: Pen) -> u32 { let x = if vuong { loc_moi(g, ax, loc::VUONG, 0.0, [m, h[0], h[1]], pen, false) } else { moc(g, Snap::New(K::Par, [m, h[0], h[1], 0], [1.0, 0.0]), pen, false) }; duong(g, ax, m, x, 0, pen) }
pub fn phan_giac(g: &mut Geo, ax: u32, a: u32, b: u32, pen: Pen) { let o = loc_moi(g, ax, loc::PHAN, 0.0, [a, b, ax], pen, false); for k in [1.0, -1.0] { let x = loc_moi(g, ax, loc::PHAN, k, [a, b, ax], pen, false); duong(g, ax, o, x, 1, pen); } }
pub fn tron3(g: &mut Geo, ax: u32, v: [u32; 3], line: u8, pen: Pen) -> Option<u32> { let o = loc_moi(g, ax, loc::TAM3, 0.0, v, pen, true); cong(g, ax, TRON, o, Some(v[0]), [0.0; 2], line, pen) }
pub fn trung_truc(g: &mut Geo, ax: u32, a: u32, b: u32, pen: Pen) -> u32 { let m = moc(g, Snap::New(K::Mid, [a, b, 0, 0], [0.0; 2]), pen, true); qua(g, ax, m, [a, b], true, pen) }
/// Tổng hay hiệu của hai vectơ. Khác gốc thì dời vectơ thứ hai về bằng nét đứt.
pub fn tong_vec(g: &mut Geo, ax: u32, u: u32, v: u32, hieu: bool, pen: Pen) -> u32 {
    let ([a, b], [c, d]) = ({ let n = &g.n[u as usize]; [n.i[0], n.i[1]] }, { let n = &g.n[v as usize]; [n.i[0], n.i[1]] }); let thin = Pen { base: (pen.base * 0.7).max(1.0), ..pen };
    let pos = g.eval(); let same = |x: u32, y: u32| x == y || dist(pos[x as usize], pos[y as usize]) < 0.5; let (ac, bc) = (same(a, c), same(b, c)); let sum = |g: &mut Geo, x: u32, y: u32, z: u32| moc(g, Snap::New(K::Sum, [x, y, z, 0], [0.0; 2]), pen, false);
    if hieu { let e = if ac { d } else { let e = sum(g, a, d, c); g.seg(a, e, 3, thin); e }; return vecto(g, ax, e, b, pen, true); }
    if bc { return vecto(g, ax, a, d, pen, true); } let e = sum(g, b, d, c); g.seg(b, e, 1, thin); if ac { g.seg(d, e, 1, thin); } else { let f = sum(g, a, d, c); g.seg(a, f, 1, thin); g.seg(f, e, 1, thin); } vecto(g, ax, a, e, pen, true)
}
/// Khoảng cách giữa hai vật: điểm, đường thẳng hay đoạn.
pub fn khoang(g: &mut Geo, ax: u32, a: u32, b: u32, pen: Pen) -> Result<(), &'static str> {
    let pos = g.eval(); let (ha, hb, song) = { let o = Oxy::new(g, ax, &pos); (o.hai(a), o.hai(b), match (o.cp(a), o.cp(b)) { (Some(u), Some(v)) if o.hai(a).is_some() && o.hai(b).is_some() => cross(u, v).abs() < 1e-9, _ => true }) };
    let (m, h) = match (ha, hb) { (None, None) => { if a == b { return Err("Cần hai điểm khác nhau"); } net(g, ax, ve::DAI, [a, b, ax], pen, true); return Ok(()); } (None, Some(h)) => (a, h), (Some(h), None) => (b, h), (Some(p), Some(h)) => if song { (p[0], h) } else { return Err("Hai đường này cắt nhau. Khoảng cách chỉ xét khi chúng song song"); } }; if h.contains(&m) { return Err("Điểm nằm ngay trên đường"); }
    net(g, ax, ve::KC, [m, h[0], h[1]], pen, true); Ok(())
}
impl T { pub fn oxy(self) -> bool { self as u8 >= T::OVec as u8 } }

/// Đường hay vectơ gần chỗ chạm nhất. `loai` lọc theo kiểu nút.
pub fn vat(g: &Geo, pos: &[P], p: P, rad: f32, loai: &[K]) -> Option<u32> {
    let ax = g.axes_at(pos, p)?; let o = Oxy::new(g, ax, pos); let f = o.khung(); let q = |i: u32| pos[i as usize];
    (0..g.n.len() as u32).filter(|&i| { let n = &g.n[i as usize]; n.vis && loai.contains(&n.k) }).filter_map(|i| { let n = &g.n[i as usize]; let d = match n.k { K::Seg => dist_seg(p, q(n.i[0]), q(n.i[1])) - 4.0, K::Half if n.i[0] == ax => { let u = pn(ps(q(n.i[2]), q(n.i[1]))); cat(pa(q(n.i[1]), u, -9000.0), pa(q(n.i[1]), u, 9000.0), f).map_or(1e9, |(a, b)| dist_seg(p, a, b)) } K::Conic if n.i[0] == ax => o.duong_conic(i).iter().flat_map(|v| v.windows(2)).map(|w| dist_seg(p, w[0], w[1])).fold(1e9, f32::min), _ => return None }; (d < rad).then_some((d, i)) }).min_by(|a, b| a.0.total_cmp(&b.0)).map(|q| q.1)
}
/// Nhãn dưới chỗ chạm.
pub fn nhan_tai(g: &Geo, pos: &[P], p: P) -> Option<u32> {
    let trong = |r: [f32; 4]| p[0] > r[0] - 8.0 && p[0] < r[2] + 8.0 && p[1] > r[1] - 8.0 && p[1] < r[3] + 8.0;
    (0..g.n.len() as u32).filter(|&a| g.n[a as usize].k == K::Axes && g.n[a as usize].vis).filter_map(|a| Oxy::new(g, a, pos).nhan_het().iter().rev().find(|q| trong(q.1.2)).map(|q| q.0)).last()
}
/// Các điểm kéo được trên hệ trục, kể cả mốc ngầm của vectơ, đường.
pub fn tay_cam(g: &Geo, ax: u32) -> Vec<u32> {
    let mut m = vec![false; g.n.len()]; for n in g.n.iter().filter(|n| n.vis) { if matches!(n.k, K::Seg | K::Half | K::Conic) { for &d in Geo::deps(n) { m[d as usize] = true; } } }
    (0..g.n.len() as u32).filter(|&i| { let n = &g.n[i as usize]; (n.vis || m[i as usize]) && i != g.n[ax as usize].i[0] && (n.k == K::Grid && n.i[0] == ax || n.k == K::Loc && n.i[0] == ax && n.f[1] == loc::TREN || n.k == K::Free && n.vis) }).collect()
}
/// Chỗ bút bắt vào: điểm có sẵn, giao điểm, điểm trên conic, rồi tới tọa độ tròn gần nhất.
pub fn bat(g: &Geo, pos: &[P], p: P, rad: f32) -> Option<Snap> {
    let ax = g.axes_at(pos, p)?; let o = Oxy::new(g, ax, pos); let phu = |n: &Node| n.k == K::Off || !n.vis && n.k == K::Loc && [loc::TIEP, loc::VUONG, loc::PHAN].contains(&n.f[1]) || !n.vis && n.k == K::Par;
    if let Some(i) = (0..g.n.len()).filter(|&i| g.n[i].k.is_point() && !phu(&g.n[i]) && (g.n[i].vis || g.axes_of(i as u32) == ax || i as u32 == g.n[ax as usize].i[0])).map(|i| (dist(pos[i], p), i)).filter(|d| d.0 < rad * 0.8).min_by(|a, b| a.0.total_cmp(&b.0)) { return Some(Snap::At(i.1 as u32)); }
    let v = g.tick(ax, p, pos); let tick = Snap::New(K::Grid, [ax, 0, 0, 0], v); let td = dist(g.at_value(ax, v, pos), p); let v = [v[0] as f64, v[1] as f64];
    let near = |s: Snap| { let d = dist(g.snap_pos(pos, s), p); (d < rad * 0.8).then_some((d, s)) };
    let l = vat(g, pos, p, rad, &[K::Half, K::Seg]); let c = vat(g, pos, p, rad, &[K::Conic]);
    if let Some(c) = c { if let Some(l) = l { if let Some(q) = [0.0, 1.0].iter().filter_map(|k| near(Snap::New(K::Loc, [ax, c, l, ax], [*k, loc::CAT]))).min_by(|a, b| a.0.total_cmp(&b.0)) { return Some(q.1); } }
        let q = o.conic(c)?; if q.lech(v).abs() < 1e-5 && td < rad { return Some(tick); } let w = g.value(ax, p, pos); return Some(Snap::New(K::Loc, [ax, c, ax, ax], [q.tham([w[0] as f64, w[1] as f64]) as f32, loc::TREN])); }
    if let Some(l) = l { let h = o.hai(l)?; for i in 0..g.n.len() as u32 { let n = &g.n[i as usize]; if i == l || !n.vis || !matches!(n.k, K::Half | K::Seg) { continue; } let k = o.hai(i)?; if let Some(q) = near(Snap::New(K::Inter, [h[0], h[1], k[0], k[1]], [0.0; 2])) { if o.giao(l, i).is_some_and(|w| len(sub(w, v)) > 1e-6) { return Some(q.1); } } } }
    Some(tick)
}
/// Dựng khi kéo từ `a` tới `b`.
pub fn keo(g: &mut Geo, t: T, a: Snap, b: Snap, line: u8, pen: Pen) {
    if [a, b].iter().any(|s| matches!(s, Snap::New(K::Free, ..))) { return; } let cu = g.clone(); let pos = g.eval(); let Some(ax) = g.axes_at(&pos, g.snap_pos(&pos, a)) else { return }; let tam = matches!(t, T::OTron); let a = moc(g, a, pen, tam); let b = moc(g, b, pen, false); let line = if line == 2 { 0 } else { line };
    // ba đường conic vẽ bằng bút: tọa độ điểm kéo tới lấy tròn vạch cho phương trình đẹp; muốn số khác thì gõ
    if matches!(t, T::OElip | T::OHyp | T::OPara) && b as usize >= cu.n.len() && g.n[b as usize].k == K::Grid { let s = g.steps(ax); let o = g.eval(); let o = g.value(ax, o[a as usize], &o); let f = &mut g.n[b as usize].f; for i in 0..2 { let d = f[i] - o[i]; f[i] = o[i] + (d / s[i]).round().abs().max(1.0) * s[i] * if d < 0.0 { -1.0 } else { 1.0 }; } }
    let ok = a != b && { let p = g.eval(); dist(p[a as usize], p[b as usize]) > 1.0 } && match t { T::OVec => { vecto(g, ax, a, b, pen, true); true } T::ODg => { duong(g, ax, a, b, line, pen); true } _ => cong(g, ax, match t { T::OTron => TRON, T::OElip => ELIP, T::OHyp => HYP, _ => PARA }, a, Some(b), [0.0; 2], line, pen).is_some() };
    if !ok { *g = cu; }
}
/// Một lần chạm. `got` giữ các vật đã chọn. `Ok(true)` là hình đã đổi, `Ok(false)` là còn chờ chạm tiếp.
pub fn cham(g: &mut Geo, t: T, p: P, rad: f32, line: u8, pen: Pen, got: &mut Vec<u32>) -> Result<bool, &'static str> {
    let pos = g.eval(); if t == T::OPtr { if let Some(l) = nhan_tai(g, &pos, p) { let n = &mut g.n[l as usize]; n.i[2] = (n.i[2] + 1) % 6; return Ok(true); } } let Some(ax) = g.axes_at(&pos, p) else { return Err("Bấm vào trong khung hệ trục") }; let s = bat(g, &pos, p, rad).ok_or("Bấm vào trong khung hệ trục")?; let thang = || vat(g, &pos, p, rad * 1.2, &[K::Half, K::Seg]); let line = if line == 2 { 0 } else { line };
    let co = vat(g, &pos, p, rad * 1.2, &[K::Conic]); let no_co = "Chọn đường tròn, elip, hypebol hay parabol";
    match t {
        T::ODiem => { let i = moc(g, s, pen, true); ghi(g, ax, i, 0, pen); Ok(true) }
        T::OCp | T::OPt => { let h = vat(g, &pos, p, rad * 1.5, &[K::Half]).ok_or("Chọn một đường thẳng")?; net(g, ax, if t == T::OCp { ve::CP } else { ve::PT }, [h, ax, ax], pen, true); Ok(true) }
        T::OTong | T::OHieu | T::OGoc | T::OViTri | T::OPhan => {
            let vecs = matches!(t, T::OTong | T::OHieu); let i = if vecs { vat(g, &pos, p, rad * 1.5, &[K::Seg]).filter(|&i| g.n[i as usize].line == 2).ok_or("Chọn một vectơ")? } else if t == T::OViTri && co.is_some() && thang().is_none_or(|l| got.contains(&l)) { co.unwrap() } else { thang().ok_or("Chọn một đường thẳng hoặc vectơ")? };
            if got.contains(&i) { return Err("Chọn vật thứ hai, khác vật vừa chọn"); } got.push(i); if got.len() < 2 { return Ok(false); } let (a, b) = (got[0], got[1]); got.clear();
            match t { T::OTong | T::OHieu => { tong_vec(g, ax, a, b, t == T::OHieu, pen); }
                T::OGoc => { if Oxy::new(g, ax, &pos).goc(a, b).is_none() { return Err("Hai đường này song song, góc bằng 0°"); } net(g, ax, ve::GOC, [a, b, ax], pen, true); }
                T::OPhan => { if Oxy::new(g, ax, &pos).giao(a, b).is_none() { return Err("Hai đường này song song"); } phan_giac(g, ax, a, b, pen); }
                _ => { let (a, b) = if g.n[a as usize].k == K::Conic { (b, a) } else { (a, b) }; if g.n[a as usize].k == K::Conic { return Err("Chọn một đường thẳng và một đường cong, hoặc hai đường thẳng"); } vi_tri(g, ax, a, b, pen); } } Ok(true)
        }
        T::OKc => { let i = match s { Snap::At(i) if g.n[i as usize].vis || thang().is_none() => i, _ => match thang() { Some(l) => l, None => moc(g, s, pen, true) } }; got.push(i); if got.len() < 2 { return Ok(true); } let (a, b) = (got[0], got[1]); got.clear(); khoang(g, ax, a, b, pen).map(|_| true) }
        T::OSong | T::OVg | T::OTruc => { if got.is_empty() { got.push(moc(g, s, pen, true)); return Ok(true); } if t == T::OTruc { let b = moc(g, s, pen, true); let a = got.pop().unwrap(); if a == b { return Err("Cần hai điểm khác nhau"); } trung_truc(g, ax, a, b, pen); return Ok(true); } let l = thang().ok_or("Chọn đường thẳng")?; let h = Oxy::new(g, ax, &pos).hai(l).unwrap(); let m = got.pop().unwrap(); qua(g, ax, m, h, t == T::OVg, pen); Ok(true) }
        T::OTron3 => { let i = moc(g, s, pen, true); if !got.contains(&i) { got.push(i); } if got.len() < 3 { return Ok(true); } let v = [got[0], got[1], got[2]]; got.clear(); tron3(g, ax, v, line, pen).map(|_| true).ok_or("Ba điểm này thẳng hàng") }
        T::OTt => {
            if let Some(m) = got.first().copied() { let c = co.ok_or(no_co)?; got.clear(); return if tiep_tu(g, ax, c, m, pen) { Ok(true) } else { Err("Điểm nằm bên trong nên không có tiếp tuyến") }; }
            match co { Some(c) => { let m = moc(g, s, pen, true); let on = { let q = g.eval(); let o = Oxy::new(g, ax, &q); o.conic(c).is_some_and(|k| k.lech(o.tri(m)).abs() < 1e-4) }; if on { tiep_tai(g, ax, c, m, pen); } else { got.push(m); } Ok(true) } None => { got.push(moc(g, s, pen, true)); Ok(true) } }
        }
        T::OTieu => { let c = co.ok_or(no_co)?; if tieu(g, ax, c, pen, true).is_empty() { return Err("Đường tròn chỉ có tâm, không có hai tiêu điểm"); } Ok(true) }
        T::OChuan => { let c = co.ok_or(no_co)?; if (g.n[c as usize].i[3] & 0xff) == TRON { return Err("Đường tròn không có đường chuẩn"); } net(g, ax, ve::CHUAN, [c, ax, ax], pen, false); Ok(true) }
        T::OBan => { let c = co.ok_or(no_co)?; let f = tieu(g, ax, c, pen, false); if f.is_empty() { return Err("Đường tròn không có bán kính qua tiêu"); } let w = g.value(ax, p, &pos); let k = { let o = Oxy::new(g, ax, &pos); o.conic(c).unwrap().tham([w[0] as f64, w[1] as f64]) as f32 }; let m = match s { Snap::At(m) if !f.contains(&m) => m, _ => loc_moi(g, ax, loc::TREN, k, [c, ax, ax], pen, true) }; for q in f { let e = g.seg(m, q, 0, pen); ghi(g, ax, e, 1, pen); } Ok(true) }
        T::OPtr => { let l = nhan_tai(g, &pos, p).or_else(|| { let v = vat(g, &pos, p, rad * 1.2, &[K::Half, K::Seg, K::Conic])?; g.n.iter().position(|n| n.k == K::Nhan && n.vis && n.i[1] == v).map(|i| i as u32) }); match l { Some(l) => { g.n[l as usize].i[2] = (g.n[l as usize].i[2] + 1) % 6; Ok(true) } None => { let v = vat(g, &pos, p, rad * 1.2, &[K::Half, K::Seg, K::Conic]).ok_or("Chọn một đường, một vectơ hay một nhãn")?; ghi(g, ax, v, 0, pen); Ok(true) } } }
        _ => Err("Kéo để dựng"),
    }
}
/// Ghi vị trí tương đối và đánh dấu các giao điểm.
pub fn vi_tri(g: &mut Geo, ax: u32, a: u32, b: u32, pen: Pen) {
    let pos = g.eval(); let o = Oxy::new(g, ax, &pos); let n = if g.n[b as usize].k == K::Conic { let m = o.tri(o.hai(a).unwrap()[0]); o.conic(b).zip(o.huong(a)).map_or(0, |(c, u)| c.cat(m, u).len()) } else { 0 }; let (h, k, cat) = (o.hai(a), o.hai(b), n == 0 && g.n[b as usize].k != K::Conic && o.giao(a, b).is_some());
    for t in 0..n { loc_moi(g, ax, loc::CAT, t as f32, [b, a, ax], pen, true); } if let (true, Some(h), Some(k)) = (cat, h, k) { moc(g, Snap::New(K::Inter, [h[0], h[1], k[0], k[1]], [0.0; 2]), pen, true); } net(g, ax, ve::VITRI, [a, b, ax], pen, true);
}
/// Chỗ đánh dấu một vật đang được chọn.
pub fn giua(g: &Geo, id: u32, pos: &[P]) -> P { let n = &g.n[id as usize]; match n.k { K::Seg => { let (a, b) = (pos[n.i[0] as usize], pos[n.i[1] as usize]); [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0] } K::Half => { let (a, b) = (pos[n.i[1] as usize], pos[n.i[2] as usize]); [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0] } K::Conic => Oxy::new(g, n.i[0], pos).duong_conic(id).first().map_or(pos[n.i[1] as usize], |v| v[v.len() / 8]), _ => pos[id as usize] } }
/// Vật dưới bút khi kéo sửa hình: nhãn, điểm, rồi đầu mút của đường.
pub fn cam(g: &Geo, pos: &[P], p: P, rad: f32) -> Option<u32> {
    let Some(ax) = g.axes_at(pos, p) else { return nhan_tai(g, pos, p) }; let tay = tay_cam(g, ax); let gan = |v: &[u32], r: f32| v.iter().map(|&i| (dist(pos[i as usize], p), i)).filter(|d| d.0 < r).min_by(|a, b| a.0.total_cmp(&b.0)).map(|d| d.1); if let Some(i) = gan(&tay, rad) { return Some(i); } if let Some(i) = nhan_tai(g, pos, p) { return Some(i); }
    let v = vat(g, pos, p, rad, &[K::Half, K::Seg, K::Conic])?; let n = &g.n[v as usize]; let d: Vec<u32> = match n.k { K::Conic => if n.i[3] & 0xff == TRON { vec![n.i[2], n.i[1]] } else { vec![n.i[1]] }, _ => Geo::deps(n).to_vec() }; d.iter().find(|i| n.k == K::Conic && tay.contains(i)).copied().or_else(|| gan(&d.into_iter().filter(|i| tay.contains(i)).collect::<Vec<_>>(), 1e9))
}
/// Giữ nhãn ở đúng phía đang đứng, để từ đây chỉ đi theo tay kéo.
pub fn ghim(g: &Geo, id: u32, pos: &[P]) -> u32 { let n = &g.n[id as usize]; if n.i[3] != 0 { return n.i[3]; } let o = Oxy::new(g, n.i[0], pos); if o.nhan(id).is_some() { o.chon.get() + 1 } else { 0 } }
