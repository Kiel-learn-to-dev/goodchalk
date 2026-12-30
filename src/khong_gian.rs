//! Hình không gian. Các đỉnh giữ tọa độ thật trong không gian, bảng chỉ là hình chiếu, nên xoay thì mọi điểm dựng thêm chạy theo.
//! Đoạn nào bị khối che thì tự thành nét đứt.
use crate::geo::*;
use crate::Seg;

pub type V = [f32; 3];
pub fn vsub(a: V, b: V) -> V { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
pub fn vadd(a: V, b: V, k: f32) -> V { [a[0] + b[0] * k, a[1] + b[1] * k, a[2] + b[2] * k] }
pub fn vdot(a: V, b: V) -> f32 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
fn vcross(a: V, b: V) -> V { [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]] }
pub fn vlen(a: V) -> f32 { vdot(a, a).sqrt() }
fn vnorm(a: V) -> V { let l = vlen(a).max(1e-6); [a[0] / l, a[1] / l, a[2] / l] }

/// Góc nhìn: quay quanh trục đứng, rồi ngẩng lên.
#[derive(Clone, Copy)]
pub struct Eye { pub yaw: f32, pub up: f32 }
impl Eye {
    pub fn flat(self, v: V) -> P { let (s, c) = self.yaw.sin_cos(); let (u, w) = self.up.sin_cos(); [v[0] * c - v[1] * s, -(v[2] * w + (v[0] * s + v[1] * c) * u)] }
    /// Hướng từ hình tới mắt.
    pub fn toward(self) -> V { let (s, c) = self.yaw.sin_cos(); let (u, w) = self.up.sin_cos(); [-s * w, -c * w, u] }
}
/// Khối lồi: giao của các nửa không gian, hoặc hình cầu.
#[derive(Default)]
pub struct Hull { p: Vec<(V, f32)>, ball: f32 }
const EPS: f32 = 0.8;
impl Hull {
    fn of(v: &[V]) -> Hull {
        let mut p: Vec<(V, f32)> = vec![];
        for i in 0..v.len() { for j in i + 1..v.len() { for k in j + 1..v.len() {
            let n = vcross(vsub(v[j], v[i]), vsub(v[k], v[i])); if vlen(n) < 1.0 { continue; } let n = vnorm(n); let d = vdot(n, v[i]);
            let (mut lo, mut hi) = (0.0f32, 0.0f32); for q in v { let e = vdot(n, *q) - d; lo = lo.min(e); hi = hi.max(e); }
            for (n, d, ok) in [(n, d, hi < 0.5 && lo < -0.5), ([-n[0], -n[1], -n[2]], -d, lo > -0.5 && hi > 0.5)] { if ok && !p.iter().any(|q| vdot(q.0, n) > 0.9999 && (q.1 - d).abs() < 1.0) { p.push((n, d)); } }
        } } }
        Hull { p, ball: 0.0 }
    }
    fn round(kind: u32, r: f32, h: f32) -> Hull {
        if kind == 2 { return Hull { p: vec![], ball: r }; } let mut p = vec![([0.0, 0.0, -1.0], h / 2.0)]; if kind == 0 { p.push(([0.0, 0.0, 1.0], h / 2.0)); }
        for i in 0..96 { let (s, c) = (i as f32 / 96.0 * std::f32::consts::TAU).sin_cos(); if kind == 0 { p.push(([c, s, 0.0], r)); } else { let n = vnorm([h * c, h * s, r]); p.push((n, n[2] * h / 2.0)); } } Hull { p, ball: 0.0 }
    }
    pub fn empty(&self) -> bool { self.p.len() < 4 && self.ball == 0.0 }
    /// Điểm có bị chính khối che khỏi mắt không.
    pub fn hides(&self, x: V, eye: V) -> bool {
        if self.empty() { return false; } if self.ball > 0.0 { let r = self.ball - EPS; let b = vdot(x, eye); let c = vdot(x, x) - r * r; let d = b * b - c; return d > 0.0 && -b + d.sqrt() > 0.0 && (2.0 * d.sqrt()).min(-b + d.sqrt()) > 2.0; }
        let (mut lo, mut hi) = (0.0f32, 1e6f32); for (n, d) in &self.p { let a = d - EPS - vdot(*n, x); let b = vdot(*n, eye); if b.abs() < 1e-4 { if a < 0.0 { return false; } } else if b > 0.0 { hi = hi.min(a / b); } else { lo = lo.max(a / b); } if hi - lo < 2.0 { return false; } } true
    }
    /// Phần bị che của đoạn. Khối lồi nên phần này luôn là một khúc liền.
    pub fn covered(&self, a: V, b: V, eye: V) -> Option<(f32, f32)> {
        let at = |t: f32| self.hides(vadd(a, vsub(b, a), t), eye); let n = 48; let s: Vec<bool> = (0..=n).map(|i| at(((i as f32) / n as f32).clamp(0.004, 0.996))).collect();
        let i = s.iter().position(|h| *h)?; let j = s.iter().rposition(|h| *h)?; let cut = |mut x: f32, mut y: f32| { for _ in 0..12 { let m = (x + y) / 2.0; if at(m) { x = m; } else { y = m; } } (x + y) / 2.0 }; let f = |i: usize| i as f32 / n as f32;
        let l = vlen(vsub(b, a)).max(1.0); let (mut x, mut y) = (if i == 0 { 0.0 } else { cut(f(i), f(i - 1)) }, if j == n { 1.0 } else { cut(f(j), f(j + 1)) });
        // sát đầu mút thì coi như tới hẳn đầu mút, khỏi lòi một mẩu nét liền
        if x * l < 12.0 { x = 0.0; } if (1.0 - y) * l < 12.0 { y = 1.0; } if (y - x) * l < 8.0 { None } else { Some((x, y)) }
    }
    /// Đa giác mặt phẳng qua `o` pháp tuyến `n` cắt khối.
    pub fn section(&self, o: V, n: V) -> Vec<V> {
        let n = vnorm(n); let u = vnorm(if n[2].abs() < 0.9 { vcross(n, [0.0, 0.0, 1.0]) } else { vcross(n, [1.0, 0.0, 0.0]) }); let w = vcross(n, u);
        let ring = |c: V, r: f32, k: usize| -> Vec<V> { (0..k).map(|i| { let (s, q) = (i as f32 / k as f32 * std::f32::consts::TAU).sin_cos(); vadd(vadd(c, u, r * q), w, r * s) }).collect() };
        if self.ball > 0.0 { let d = vdot(o, n); let r2 = self.ball * self.ball - d * d; return if r2 < 1.0 { vec![] } else { ring([n[0] * d, n[1] * d, n[2] * d], r2.sqrt(), 96) }; } if self.empty() { return vec![]; }
        let mut v = ring(o, 8000.0, 4); for (m, d) in &self.p { let e = |p: V| d - vdot(*m, p); let mut q: Vec<V> = vec![]; for i in 0..v.len() { let (a, b) = (v[i], v[(i + 1) % v.len()]); let (x, y) = (e(a), e(b)); if x >= 0.0 { q.push(a); } if (x > 0.0 && y < 0.0) || (x < 0.0 && y > 0.0) { q.push(vadd(a, vsub(b, a), x / (x - y))); } } v = q; }
        let mut o: Vec<V> = vec![]; for p in v { if o.last().is_none_or(|l| vlen(vsub(*l, p)) > 0.6) { o.push(p); } } while o.len() > 1 && vlen(vsub(o[0], *o.last().unwrap())) < 0.6 { o.pop(); } if o.len() < 3 { o.clear(); } o
    }
}

/// Mọi thứ tính từ `eval` cho phần không gian.
pub struct Space { pub at: Vec<V>, pub base: Vec<u32> }
/// Điểm trong không gian của một nút, tính từ các nút cha cùng khối.
pub(crate) fn point3(n: &Node, f: P, at: &[V], base: &[u32], g: &[Node]) -> Option<(V, u32)> {
    if let Some(q) = crate::oxyz::point(n, f, at, base, g) { return Some(q); }
    match n.k {
        K::P3 => return Some(([f[0], f[1], f32::from_bits(n.i[1])], n.i[0])),
        K::Rim => { let r = g.get(n.i[0] as usize)?; if r.k != K::Round { return None; } let (s, c) = f[0].sin_cos(); let z = match r.i[1] { 2 => 0.0, 1 => -r.f[1] / 2.0, _ => r.f[1] / 2.0 * f[1] }; return Some(([r.f[0] * c, r.f[0] * s, z], r.i[0])); }
        _ => {}
    }
    let d = if n.k == K::CutPt { &n.i[1..3] } else { Geo::deps(n) }; let b = *base.get(*d.first()? as usize)?; if b == NONE || d.iter().any(|i| base[*i as usize] != b) { return None; }
    let p = |k: usize| at[n.i[k] as usize]; let mix = |w: [f32; 3]| { let s = w[0] + w[1] + w[2]; if s.abs() < 1e-6 { return [f32::NAN; 3]; } let mut o = [0.0; 3]; for k in 0..3 { o = vadd(o, p(k), w[k] / s); } o };
    let l2 = |i: usize, j: usize| { let v = vsub(p(i), p(j)); vdot(v, v) }; let bad = [f32::NAN; 3];
    let v = match n.k {
        K::Mid => vadd(p(0), vsub(p(1), p(0)), 0.5), K::OnSeg => vadd(p(0), vsub(p(1), p(0)), f[0]), K::Sum => vadd(p(0), vsub(p(1), p(2)), 1.0), K::Par => vadd(p(0), vsub(p(2), p(1)), f[0]), K::Centroid => mix([1.0; 3]),
        K::Foot => { let u = vsub(p(2), p(1)); vadd(p(1), u, vdot(vsub(p(0), p(1)), u) / vdot(u, u).max(1e-6)) }
        K::Incenter => mix([l2(1, 2).sqrt(), l2(0, 2).sqrt(), l2(0, 1).sqrt()]), K::BisFoot => { let (b, c) = (l2(0, 1).sqrt(), l2(0, 2).sqrt()); vadd(p(1), vsub(p(2), p(1)), b / (b + c).max(1e-6)) }
        K::Circum | K::Ortho => { let (a, b, c) = (l2(1, 2), l2(0, 2), l2(0, 1)); let o = mix([a * (b + c - a), b * (a + c - b), c * (a + b - c)]); if n.k == K::Circum { o } else { let s = vadd(vadd(p(0), p(1), 1.0), p(2), 1.0); vadd(s, o, -2.0) } }
        // hai đường chéo nhau thì trên hình có vẻ cắt nhưng thật ra không
        K::Inter => { let (u, w, r) = (vsub(p(1), p(0)), vsub(p(3), p(2)), vsub(p(2), p(0))); let n = vcross(u, w); let q = vdot(n, n); if q < 1e-4 * vdot(u, u) * vdot(w, w) || (vdot(r, n) / q.sqrt()).abs() > 1.5 { bad } else { vadd(p(0), u, vdot(vcross(r, w), n) / q) } }
        K::Drop => { let n = vcross(vsub(p(2), p(1)), vsub(p(3), p(1))); if vlen(n) < 1.0 { bad } else { let n = vnorm(n); vadd(p(0), n, -vdot(vsub(p(0), p(1)), n)) } }
        K::CutPt => { let c = &g[n.i[0] as usize]; let q = |k: usize| at[c.i[k] as usize]; let m = vcross(vsub(q(2), q(1)), vsub(q(3), q(1))); if vlen(m) < 1.0 { bad } else { let m = vnorm(m); let (x, y) = (vdot(vsub(p(1), q(1)), m), vdot(vsub(p(2), q(1)), m)); let t = x / (x - y); if (x - y).abs() > 0.5 && t > 0.004 && t < 0.996 { vadd(p(1), vsub(p(2), p(1)), t) } else { bad } } }
        _ => return None,
    };
    Some((v, b))
}
/// Khối mà một nút không phải điểm thuộc về.
pub fn owner(n: &Node, base: &[u32]) -> u32 { match n.k { K::Round | K::Cut => n.i[0], K::Seg | K::Right | K::Angle | K::Tick => { let b = base[n.i[0] as usize]; if Geo::deps(n).iter().all(|i| base[*i as usize] == b) { b } else { NONE } } k if k.oxyz() => crate::oxyz::base_of(n, base, NONE), _ => NONE } }

impl Geo {
    pub fn has_space(&self) -> bool { self.n.iter().any(|n| n.k == K::Base) }
    pub fn eye(&self, b: u32) -> Eye { let f = self.n[b as usize].f; Eye { yaw: f[0], up: f[1] } }
    pub fn hull(&self, b: u32, s: &Space) -> Hull {
        if let Some(r) = self.n.iter().find(|n| n.k == K::Round && n.i[0] == b) { return Hull::round(r.i[1], r.f[0], r.f[1]); }
        let v: Vec<V> = (0..self.n.len()).filter(|&i| self.n[i].line == TOP && self.n[i].k.is_point() && s.base[i] == b).map(|i| s.at[i]).collect(); Hull::of(&v)
    }
    /// Vẽ một đường gấp khúc trong không gian: phần thấy nét liền, phần khuất nét đứt.
    fn path3(&self, pen: Pen, pts: &[V], b: u32, hull: &Hull, o: P, out: &mut Vec<Seg>) {
        if let Some(ax) = self.he_cua(b) { crate::oxyz::He::new(self, ax).net(pen, pts, NONE, out); return; }
        let e = self.eye(b); let to = e.toward(); let at = |v: V| { let q = e.flat(v); [q[0] + o[0], q[1] + o[1]] }; let mut runs: Vec<(bool, Vec<P>)> = vec![];
        let mut put = |a: V, b: V, h: bool| { let (a, b) = (at(a), at(b)); match runs.last_mut() { Some(r) if r.0 == h => r.1.push(b), _ => runs.push((h, vec![a, b])) } };
        for w in pts.windows(2) { let (x, y) = (w[0], w[1]); let u = vsub(y, x); if vlen(u) < 24.0 { put(x, y, hull.hides(vadd(x, u, 0.5), to)); continue; }
            match hull.covered(x, y, to) { None => put(x, y, false), Some((s, t)) => { if s > 0.0 { put(x, vadd(x, u, s), false); } put(vadd(x, u, s), vadd(x, u, t), true); if t < 1.0 { put(vadd(x, u, t), y, false); } } } }
        if runs.len() > 2 && runs[0].0 == runs[runs.len() - 1].0 && dist(runs[0].1[0], *runs.last().unwrap().1.last().unwrap()) < 0.1 { let mut l = runs.pop().unwrap(); l.1.extend_from_slice(&runs[0].1[1..]); runs[0] = l; }
        for (h, v) in runs { Self::path(pen, &v, h as u8, out); }
    }
    /// Dựng nét của một nút thuộc hình không gian. Trả về false nếu nút này vẽ như hình phẳng.
    pub(crate) fn build3(&self, id: u32, pos: &[P], out: &mut Vec<Seg>) -> bool {
        let n = &self.n[id as usize]; if n.k == K::Base { return true; } if !matches!(n.k, K::Seg | K::Right | K::Angle | K::Round | K::Cut) || !self.has_space() { return false; }
        let s = self.space(); let b = owner(n, &s.base); if b == NONE { return false; } let o = pos[b as usize]; let e = self.eye(b); let p = |k: usize| s.at[n.i[k] as usize]; let thin = Pen { base: (n.pen.base * 0.8).max(1.0), ..n.pen };
        let put = |v: V| { let q = e.flat(v); [q[0] + o[0], q[1] + o[1]] };
        match n.k {
            K::Seg => { if n.line != 0 && n.line != 2 { return false; } let (x, y) = (p(0), p(1)); if vlen(vsub(x, y)) < 0.5 { return true; } if n.f[0] != 0.0 { for (h, q) in crate::oxyz::He::khoi_thuong(self, b).khuc(&[x, y], NONE, n.f[0] as u32) { Self::path(n.pen, &[q[0], q[q.len() - 1]], h as u8, out); } return true; } if n.line == 2 { let (a, c) = (put(x), put(y)); let l = dist(a, c).max(1.0); let k = 14.0 + n.pen.base * 2.4; let u = [(a[0] - c[0]) / l, (a[1] - c[1]) / l]; for s in [0.42f32, -0.42] { let (y, x) = s.sin_cos(); Self::path(n.pen, &[c, [c[0] + (u[0] * x - u[1] * y) * k, c[1] + (u[0] * y + u[1] * x) * k]], 0, out); } }
                self.path3(n.pen, &[x, y], b, &self.hull(b, &s), o, out); }
            K::Right => { let (u, v) = (vsub(p(0), p(1)), vsub(p(2), p(1))); let k = 22.0f32.min(vlen(u) * 0.35).min(vlen(v) * 0.35); let (u, v) = (vnorm(u), vnorm(v)); let (a, c) = (vadd(p(1), u, k), vadd(p(1), v, k)); let m = vadd(a, v, k); Self::path(thin, &[put(a), put(m)], 0, out); Self::path(thin, &[put(m), put(c)], 0, out); }
            K::Angle => { let (u, v) = (vsub(p(0), p(1)), vsub(p(2), p(1))); let r0 = 38.0f32.min(vlen(u) * 0.4).min(vlen(v) * 0.4); let (u, v) = (vnorm(u), vnorm(v)); let t = vdot(u, v).clamp(-1.0, 1.0).acos(); let w = vnorm(vadd(v, u, -vdot(u, v)));
                for c in 0..n.f[0] as i32 { let r = r0 + c as f32 * (4.0 + thin.base * 2.2); let q: Vec<P> = (0..=16).map(|i| { let (s, k) = (t * i as f32 / 16.0).sin_cos(); put(vadd(vadd(p(1), u, r * k), w, r * s)) }).collect(); Self::path(thin, &q, 0, out); } }
            K::Round => {
                let (r, h) = (n.f[0], n.f[1]); let hull = self.hull(b, &s); let ring = |z: f32| -> Vec<V> { (0..=120).map(|i| { let (s, c) = (i as f32 / 120.0 * std::f32::consts::TAU).sin_cos(); [r * c, r * s, z] }).collect() }; let to = e.toward(); let a0 = to[1].atan2(to[0]);
                let side = |a: f32, z: f32| [r * a.cos(), r * a.sin(), z];
                match n.i[1] {
                    0 => { self.path3(n.pen, &ring(-h / 2.0), b, &hull, o, out); self.path3(n.pen, &ring(h / 2.0), b, &hull, o, out); if to[0].hypot(to[1]) > 0.02 { for k in [1.0, -1.0] { let a = a0 + k * std::f32::consts::FRAC_PI_2; self.path3(n.pen, &[side(a, -h / 2.0), side(a, h / 2.0)], b, &hull, o, out); } } }
                    1 => { self.path3(n.pen, &ring(-h / 2.0), b, &hull, o, out); let c = -(r * to[2]) / (h * to[0].hypot(to[1])).max(1e-3); if c.abs() < 1.0 { for k in [1.0, -1.0] { self.path3(n.pen, &[[0.0, 0.0, h / 2.0], side(a0 + k * c.acos(), -h / 2.0)], b, &hull, o, out); } } }
                    _ => { let v: Vec<P> = (0..=160).map(|i| { let (s, c) = (i as f32 / 160.0 * std::f32::consts::TAU).sin_cos(); [o[0] + r * c, o[1] + r * s] }).collect(); Self::path(n.pen, &v, 0, out); self.path3(n.pen, &ring(0.0), b, &hull, o, out); }
                }
            }
            _ => {
                let hull = self.hull(b, &s); let m = vcross(vsub(p(2), p(1)), vsub(p(3), p(1))); if !(vlen(m) > 1.0) { return true; } let v = hull.section(p(1), m); if v.len() < 3 { return true; }
                let mut c = v.clone(); c.push(v[0]); self.path3(n.pen, &c, b, &hull, o, out);
                // gạch mảnh cho nổi mặt cắt
                let q: Vec<P> = v.iter().map(|v| put(*v)).collect(); let w = Pen { base: (n.pen.base * 0.36).clamp(0.8, 1.8), feel: crate::Feel { direction: false, ..n.pen.feel }, ..n.pen }; hatch(&q, [0.80, -0.60], 24.0, w, out);
            }
        }
        true
    }
    /// Đa giác thiết diện trên bảng.
    pub(crate) fn mat_cat(&self, id: u32, pos: &[P]) -> Option<Vec<P>> {
        let n = &self.n[id as usize]; if n.k != K::Cut { return None; } let s = self.space(); let p = |k: usize| s.at[n.i[k] as usize]; let b = n.i[0]; let m = vcross(vsub(p(2), p(1)), vsub(p(3), p(1))); if !(vlen(m) > 1.0) { return None; } let v = self.hull(b, &s).section(p(1), m); let (e, o) = (self.eye(b), pos[b as usize]);
        (v.len() > 2).then(|| v.iter().map(|v| { let q = e.flat(*v); [q[0] + o[0], q[1] + o[1]] }).collect())
    }
    /// Đổi nét liền và nét đứt. Đoạn của khối đi qua cả phần thấy lẫn phần khuất thì chỉ đổi khúc ngay dưới bút, chạm lại thì trả về như app tính.
    pub fn flip(&mut self, id: u32, want: u8, p: P) {
        let n = self.n[id as usize].clone(); let s = if self.has_space() { Some(self.space()) } else { None }; let b = s.as_ref().map_or(NONE, |s| owner(&n, &s.base));
        if b == NONE { let line = if n.line != want { want } else if want == 0 { 1 } else { 0 }; self.n[id as usize].line = line; return; } if n.line != 0 && n.line != 2 { self.n[id as usize].line = 0; return; }
        let s = s.unwrap(); let (x, y) = (s.at[n.i[0] as usize], s.at[n.i[1] as usize]); let v = crate::oxyz::He::khoi_thuong(self, self.he_cua(b).unwrap_or(b)).khuc(&[x, y], NONE, 0);
        if v.len() < 2 && n.line == 0 { self.n[id as usize].line = if v.first().is_some_and(|q| q.0) { SOLID } else { 1 }; return; }
        let d = |q: &Vec<P>| crate::dist_seg(p, q[0], q[q.len() - 1]); let Some(k) = (0..v.len().min(20)).min_by(|a, b| d(&v[*a].1).total_cmp(&d(&v[*b].1))) else { return }; self.n[id as usize].f[0] = (n.f[0] as u32 ^ (1 << k)) as f32;
    }
    /// Khối gần chỗ chạm nhất.
    pub fn solid_at(&self, pos: &[P], p: P) -> Option<u32> {
        if !self.has_space() { return None; } let s = self.space(); let mut v: Vec<(f32, u32)> = vec![];
        for b in 0..self.n.len() { if self.n[b].k != K::Base { continue; } let mut r = 0.0f32; let mut live = false; for (i, n) in self.n.iter().enumerate() { if !n.vis { continue; } if n.k == K::Round && n.i[0] == b as u32 { r = r.max(n.f[0].max(n.f[1] / 2.0)); live = true; } if n.k == K::Seg && owner(n, &s.base) == b as u32 { live = true; } if n.k == K::Ax3 && n.i[0] == b as u32 { live = true; r = r.max(n.f[0] * 3.0); } if n.k.is_point() && s.base[i] == b as u32 && pos[i][0].is_finite() { r = r.max(dist(pos[i], pos[b])); } } if live { v.push((dist(pos[b], p) - r, b as u32)); } }
        v.into_iter().min_by(|a, b| a.0.total_cmp(&b.0)).map(|v| v.1)
    }
    /// Điểm trên vành tròn của khối tròn xoay, ngay dưới bút.
    pub(crate) fn rim_at(&self, pos: &[P], p: P, rad: f32) -> Option<Snap> {
        let mut best: Option<(f32, Snap)> = None;
        for (i, n) in self.n.iter().enumerate().filter(|(_, n)| n.k == K::Round && n.vis) { let e = self.eye(n.i[0]); let o = pos[n.i[0] as usize]; let zs: &[(f32, f32)] = match n.i[1] { 0 => &[(-1.0, -0.5), (1.0, 0.5)], 1 => &[(-1.0, -0.5)], _ => &[(0.0, 0.0)] };
            for (z, k) in zs { for a in 0..240 { let a = a as f32 / 240.0 * std::f32::consts::TAU; let q = e.flat([n.f[0] * a.cos(), n.f[0] * a.sin(), n.f[1] * k]); let d = dist([q[0] + o[0], q[1] + o[1]], p); if d < rad && best.is_none_or(|b| d < b.0) { best = Some((d, Snap::New(K::Rim, [i as u32, 0, 0, 0], [a, *z]))); } } } }
        best.map(|b| b.1)
    }
    /// Khối có hình bao ngay dưới chỗ bấm; bấm hẳn ra ngoài thì không có.
    pub fn khoi_tai(&self, pos: &[P], p: P) -> Option<u32> { let k = self.solid_at(pos, p)?; let s = self.space(); let r = (0..self.n.len()).filter(|&i| s.base[i] == k && self.n[i].vis && self.n[i].k.is_point() && pos[i][0].is_finite()).map(|i| dist(pos[i], pos[k as usize])).fold(0.0, f32::max); let r = self.n.iter().filter(|n| n.k == K::Round && n.i[0] == k).map(|n| n.f[0].max(n.f[1] / 2.0)).fold(r, f32::max); (dist(pos[k as usize], p) <= r).then_some(k) }
    /// Vành tròn hoặc đường bao mặt cầu ngay dưới bút, để kéo đổi bán kính.
    pub fn vanh_tai(&self, pos: &[P], p: P, rad: f32) -> Option<u32> { if let Some(Snap::New(K::Rim, i, _)) = self.rim_at(pos, p, rad) { return Some(i[0]); } (0..self.n.len()).find(|&i| { let n = &self.n[i]; n.k == K::Round && n.vis && n.i[1] == 2 && (dist(p, pos[n.i[0] as usize]) - n.f[0]).abs() < rad }).map(|i| i as u32) }
    fn keo_p3(&mut self, id: u32, d: P) {
        let cu = self.n[id as usize].clone(); if !self.drag3(id, d) { return; } let mut f = self.n[id as usize].f; let ban = |n: &Node| n.k == K::P3 && n.i[0] == cu.i[0] && n.i[2] == 0;
        // cạnh bên đang vuông góc với đáy thì giữ vuông góc
        if cu.i[3] == 0 { for (i, n) in self.n.iter_mut().enumerate() { if i != id as usize && ban(n) && dist(n.f, cu.f) < 0.5 { n.f = f; } } }
        else if let Some(q) = self.n.iter().find(|n| ban(n) && n.i[3] == 0 && n.line == TOP && dist(n.f, f) < 12.0) { f = q.f; self.n[id as usize].f = f; }
    }
    /// Kéo một đỉnh, tâm đáy hoặc vành của khối để đổi cỡ. Trả về None nếu nút này không thuộc khối nào.
    pub(crate) fn keo_khoi(&mut self, id: u32, to: P, d: P, pos: &[P]) -> Option<Vec<u32>> {
        let n = self.n[id as usize].clone(); if !matches!(n.k, K::P3 | K::Sum | K::Round) || !self.has_space() { return None; } let b = if n.k == K::Sum { let s = self.space(); s.base[id as usize] } else { n.i[0] };
        if b == NONE || self.n.get(b as usize)?.k != K::Base || self.oxyz_of(b).is_some() { return None; } let c = pos[b as usize]; let from = [to[0] - d[0], to[1] - d[1]]; let (u, w) = self.eye(b).up.sin_cos(); let w = w.max(0.2); let tron = self.n.iter().position(|q| q.k == K::Round && q.i[0] == b);
        if n.k == K::Round {
            let vong: &[f32] = match n.i[1] { 0 => &[-0.5, 0.5], 1 => &[-0.5], _ => &[0.0] }; let ro = |p: P, z: f32| { let q = [p[0] - c[0], p[1] - c[1] + z * n.f[1] * w]; if n.i[1] == 2 { q[0].hypot(q[1]) } else if u.abs() < 0.1 { q[0].abs() } else { q[0].hypot(q[1] / u) } };
            let z = vong.iter().copied().min_by(|a, b| (ro(from, *a) - n.f[0]).abs().total_cmp(&(ro(from, *b) - n.f[0]).abs()))?; self.n[id as usize].f[0] = (n.f[0] + ro(to, z) - ro(from, z)).max(20.0); return Some(vec![b]);
        }
        if let Some(r) = tron { if n.k == K::P3 && n.i[2] != 0 {
            if self.n[r].i[1] == 2 { return None; } let z = f32::from_bits(n.i[1]); let h = self.n[r].f[1]; let dau = if z < 0.0 { -1.0 } else { 1.0 }; let moi = (h - dau * d[1] / w).max(40.0); self.n[r].f[1] = moi;
            for q in &mut self.n { if q.k == K::P3 && q.i[0] == b && q.i[2] != 0 { q.i[1] = (f32::from_bits(q.i[1]) * moi / h).to_bits(); } } let o = self.n[b as usize].i[0]; self.n[o as usize].f[1] -= dau * (moi - h) / 2.0 * w; return Some(vec![o]);
        } }
        let dinh = |q: &Node| q.k == K::P3 && q.i[0] == b && q.line == TOP;
        if n.line == TOP && self.n.iter().any(|q| dinh(q) && q.i[2] != 0) { // lập phương, tứ diện đều: phóng cả khối cho đúng hình
            let k = (dist(to, c) / dist(from, c).max(1.0)).clamp(0.1, 10.0); for q in &mut self.n { if q.k == K::P3 && q.i[0] == b { q.f = [q.f[0] * k, q.f[1] * k]; q.i[1] = (f32::from_bits(q.i[1]) * k).to_bits(); } } return Some(vec![b]);
        }
        if n.k == K::P3 { if n.i[2] != 0 { return None; } self.keo_p3(id, d); return Some(vec![b]); }
        if n.line != TOP { return None; } let (x, y) = (n.i[0], n.i[1]); let (nx, ny) = (&self.n[x as usize], &self.n[y as usize]); if ny.k != K::P3 { return None; }
        if ny.i[3] != 0 { self.keo_p3(y, d); } else if nx.k == K::P3 { let h = [d[0] / 2.0, d[1] / 2.0]; self.keo_p3(x, h); self.keo_p3(y, h); } else { return None; } Some(vec![b])
    }
    /// Mặt của khối ngay dưới chỗ bấm, không kể mặt chứa điểm `tru`. Nhiều mặt chồng nhau thì lấy mặt quay về phía mắt.
    pub(crate) fn mat_tai(&self, pos: &[P], p: P, tru: u32) -> Option<[u32; 3]> {
        if !self.has_space() { return None; } let s = self.space(); let b = s.base[tru as usize]; if b == NONE { return None; } let to = self.eye(b).toward(); let v: Vec<usize> = (0..self.n.len()).filter(|&i| self.n[i].vis && self.n[i].line == TOP && self.n[i].k.is_point() && s.base[i] == b && s.at[i][0].is_finite()).collect(); if v.len() > 24 { return None; }
        let g = |a: P, b: P| (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0]); let mut best: Option<(f32, [u32; 3])> = None;
        for i in 0..v.len() { for j in i + 1..v.len() { for k in j + 1..v.len() {
            let t = [v[i], v[j], v[k]]; let q = t.map(|i| pos[i]); let e = [g(q[0], q[1]), g(q[1], q[2]), g(q[2], q[0])]; if !(e.iter().all(|x| *x >= 0.0) || e.iter().all(|x| *x <= 0.0)) { continue; }
            let a = t.map(|i| s.at[i]); let m = vcross(vsub(a[1], a[0]), vsub(a[2], a[0])); if vlen(m) < 1.0 { continue; } let m = vnorm(m); let h = |x: V| vdot(vsub(x, a[0]), m); if h(s.at[tru as usize]).abs() < 1.0 { continue; }
            let (lo, hi) = v.iter().fold((0.0f32, 0.0f32), |r, &i| (r.0.min(h(s.at[i])), r.1.max(h(s.at[i])))); if lo < -0.5 && hi > 0.5 { continue; } let f = vdot(m, to) * if hi > 0.5 { -1.0 } else { 1.0 }; if best.is_none_or(|b| f > b.0 + 1e-4) { best = Some((f, t.map(|i| i as u32))); }
        } } }
        best.map(|b| b.1)
    }
    /// Kéo một đỉnh của khối theo mặt đáy hoặc theo chiều cao.
    pub(crate) fn drag3(&mut self, id: u32, d: P) -> bool {
        let n = self.n[id as usize].clone(); if n.i[2] != 0 { return false; } let e = self.eye(n.i[0]); let (s, c) = e.yaw.sin_cos(); let (u, w) = e.up.sin_cos(); let m = &mut self.n[id as usize];
        let (x, y) = if n.i[3] == 0 { (d[0], if u.abs() > 0.12 { -d[1] / u } else { 0.0 }) } else { m.i[1] = (f32::from_bits(n.i[1]) - d[1] / if w.abs() < 0.2 { 0.2 } else { w }).to_bits(); (if n.i[3] == 2 { 0.0 } else { d[0] }, 0.0) };
        m.f = [n.f[0] + x * c + y * s, n.f[1] - x * s + y * c]; true
    }
}
/// Dấu đỉnh của khối, và nét ép liền.
pub const TOP: u8 = 9;
pub const SOLID: u8 = 5;
const PRIME: u8 = 0x80;

/// Dựng một khối vừa trong khung kéo từ `a` tới `b`.
pub fn solid(g: &mut Geo, t: T, a: P, b: P, pen: Pen) -> u32 { let n = g.n.len(); let s = solid_named(g, t, a, b, pen); if !auto_name() { for q in &mut g.n[n..] { q.name = 0; } } s }
fn solid_named(g: &mut Geo, t: T, a: P, b: P, pen: Pen) -> u32 {
    let (w, h) = ((a[0] - b[0]).abs(), (a[1] - b[1]).abs()); let mid = [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0];
    let four = matches!(t, T::Pyr4 | T::Pyr4P | T::Box | T::Cube); let e = Eye { yaw: if four { -0.36 } else { 0.0 }, up: 0.32 };
    let o = g.push(K::Free, [0; 4], mid, pen); g.n[o as usize].vis = false; let s = g.push(K::Base, [o, 0, 0, 0], [e.yaw, e.up], pen);
    if matches!(t, T::Cone | T::Cyl | T::Ball) {
        let (k, r, h) = match t { T::Ball => (2, w.min(h) / 2.0, 0.0), _ => { let r = w / 2.0; let e2 = if t == T::Cyl { 2.0 } else { 1.0 }; (if t == T::Cyl { 0 } else { 1 }, r, ((h - e2 * r * e.up.sin()) / e.up.cos()).max(r * 0.4)) } };
        let q = g.push(K::Round, [s, k, 0, 0], [r, h], pen); if t == T::Cone { let low = r * e.up.sin() / 2.0; g.n[o as usize].f[1] -= low; }
        for (z, nm) in match t { T::Ball => vec![(0.0, b'O')], T::Cyl => vec![(-0.5, b'O'), (0.5, b'O' | PRIME)], _ => vec![(-0.5, b'O'), (0.5, b'S')] } { let c = g.push(K::P3, [s, (z * h).to_bits(), 1, 0], [0.0; 2], pen); g.n[c as usize].name = nm; } return q;
    }
    // đáy trên mặt phẳng ngang, cỡ 1, rồi co cho vừa khung
    let base: Vec<P> = if four { vec![[-1.0, 1.0], [-1.0, -1.0], [1.0, -1.0], [1.0, 1.0]] } else { [172.0f32, 292.0, 52.0].iter().map(|a| { let (s, c) = a.to_radians().sin_cos(); [c, s] }).collect() };
    let top: Vec<P> = match t { T::Pyr3P | T::Pyr4P => vec![base[0]], T::Prism | T::Box | T::Cube => base.clone(), _ => vec![[0.0, 0.0]] };
    let f = |v: &[P], z: f32, r: f32, zh: f32| -> Vec<P> { v.iter().map(|p| e.flat([p[0] * r, p[1] * r, z * zh])).collect() }; let size = |r: f32, zh: f32| { let mut q = f(&base, -0.5, r, zh); q.extend(f(&top, 0.5, r, zh)); let x = q.iter().fold([1e9f32, 1e9, -1e9, -1e9], |m, p| [m[0].min(p[0]), m[1].min(p[1]), m[2].max(p[0]), m[3].max(p[1])]); x };
    let u = size(1.0, 0.0); let mut r = w / (u[2] - u[0]); let mut zh = ((h - r * (u[3] - u[1])) / e.up.cos()).max(r * 0.5);
    if matches!(t, T::Cube | T::Tetra) { let k = if t == T::Cube { 2.0 } else { 2f32.sqrt() }; let q = size(1.0, k); r = (w / (q[2] - q[0])).min(h / (q[3] - q[1])); zh = r * k; } else { for _ in 0..12 { let q = size(r, zh); zh = (zh + (h - (q[3] - q[1])) / e.up.cos()).max(r * 0.5); } } let q = size(r, zh); g.n[o as usize].f = [mid[0] - (q[0] + q[2]) / 2.0, mid[1] - (q[1] + q[3]) / 2.0];
    let hard = matches!(t, T::Cube | T::Tetra) as u32; let vert = |g: &mut Geo, p: P, z: f32, how: u32, nm: u8| { let i = g.push(K::P3, [s, (z * zh).to_bits(), hard, how], [p[0] * r, p[1] * r], pen); g.n[i as usize].line = TOP; g.n[i as usize].name = nm; i };
    let nm = |i: usize| b'A' + i as u8 + (t == T::Tetra) as u8; // mỗi bài một hình, nên khối nào cũng mang tên chuẩn S.ABCD
    let mut v: Vec<u32> = vec![]; for i in 0..base.len() { let k = if i == 3 { let k = 0; let _ = k; NONE } else { vert(g, base[i], -0.5, 0, nm(i)) }; v.push(k); }
    if four { // C dựng từ A, B, D để đáy luôn là hình bình hành
        let d = vert(g, base[3], -0.5, 0, nm(3)); v[3] = d; let c = v[2]; g.n[c as usize].vis = false; g.n[c as usize].line = 0; let n = g.n[c as usize].name; g.n[c as usize].name = 0; let c = g.push(K::Sum, [v[1], d, v[0], 0], [0.0; 2], pen); g.n[c as usize].line = TOP; g.n[c as usize].name = n; v[2] = c; }
    let ring = |g: &mut Geo, v: &[u32]| for i in 0..v.len() { g.seg(v[i], v[(i + 1) % v.len()], 0, pen); };
    ring(g, &v);
    if top.len() == 1 { let a = vert(g, top[0], 0.5, if matches!(t, T::Pyr3P | T::Pyr4P) { 2 } else { 1 }, if t == T::Tetra { b'A' } else { b'S' }); for q in &v { g.seg(a, *q, 0, pen); } }
    else { let pr = |g: &Geo, i: usize| g.n[v[i] as usize].name | PRIME; let n = pr(g, 0); let a = vert(g, top[0], 0.5, 1, 0); g.n[a as usize].name = n; let mut u = vec![a]; for i in 1..v.len() { let q = g.push(K::Sum, [v[i], a, v[0], 0], [0.0; 2], pen); g.n[q as usize].line = TOP; g.n[q as usize].name = pr(g, i); u.push(q); } ring(g, &u); for i in 0..v.len() { g.seg(v[i], u[i], 0, pen); } }
    s
}
/// Thêm mặt phẳng qua ba điểm của khối, vẽ cả phần chìa ra ngoài. Chỗ nào che nhau thì nét tự đổi.
pub fn them_mat(g: &mut Geo, p: [u32; 3], pen: Pen) -> bool {
    let s = g.space(); let b = s.base[p[0] as usize]; if b == NONE || p.iter().any(|i| s.base[*i as usize] != b) { return false; } let q = p.map(|i| s.at[i as usize]); if !(vlen(vcross(vsub(q[1], q[0]), vsub(q[2], q[0]))) > 30.0) { return false; }
    let a = g.oxyz_of(b).unwrap_or(b); g.push(K::Pl3p, [p[0], p[1], p[2], a], [0.0; 2], pen); true
}
/// Kéo một đoạn từ điểm của khối ra chỗ trống: cho đầu kia một chỗ thật trong không gian để phần khuất tính đúng và đoạn xoay theo khối.
/// Ưu tiên kéo dài một đường đang có, rồi phương thẳng đứng, rồi song song với một cạnh, cuối cùng là nằm trong mặt ngang qua điểm đầu.
pub(crate) fn nang(g: &mut Geo, a: Snap, b: Snap, pen: Pen) -> (Snap, Snap) {
    if !g.has_space() { return (a, b); } let free = |s: Snap| matches!(s, Snap::New(K::Free, ..)); let (from, to, back) = match (free(a), free(b)) { (false, true) => (a, b, false), (true, false) => (b, a, true), _ => return (a, b) }; let Snap::New(_, _, to) = to else { return (a, b) };
    let mut t = g.clone(); let i = t.point(from, pen, false); let s = t.space(); let o = s.base[i as usize]; if o == NONE { return (a, b); } let pos = t.eval(); let c = pos[i as usize]; let d = [to[0] - c[0], to[1] - c[1]]; let l = d[0].hypot(d[1]); if !(l > 4.0) { return (a, b); }
    let mut best: Option<(f32, Snap)> = None; let at = s.at[i as usize]; let e = t.eye(o);
    for n in t.n.iter().filter(|n| n.k == K::Seg && n.vis && s.base[n.i[0] as usize] == o && s.base[n.i[1] as usize] == o) {
        let (x, y) = (n.i[0] as usize, n.i[1] as usize); let u = [pos[y][0] - pos[x][0], pos[y][1] - pos[x][1]]; let m = u[0].hypot(u[1]); if !(m > 12.0) { continue; } let lech = ((u[0] * d[1] - u[1] * d[0]) / (m * l)).abs();
        let w = vsub(s.at[y], s.at[x]); let r = vsub(at, s.at[x]); let tren = vlen(vcross(w, r)) < 1.0 * vlen(w); let (most, cost) = if tren { (0.07, lech) } else { (0.028, 0.2 + lech) };
        if lech < most && best.as_ref().is_none_or(|b| cost < b.0) { let k = (d[0] * u[0] + d[1] * u[1]) / (m * m); best = Some((cost, Snap::New(K::Par, [i, n.i[0], n.i[1], 0], [k, 0.0]))); }
    }
    if e.up.cos() > 0.2 && d[0].abs() < 0.05 * l && best.as_ref().is_none_or(|b| b.0 > 0.15) { best = Some((0.1, Snap::New(K::P3, [o, (at[2] - d[1] / e.up.cos()).to_bits(), 0, 2], [at[0], at[1]]))); }
    let r = match best { Some(b) => b.1, None => { let (sn, cs) = e.yaw.sin_cos(); let u = e.up.sin();
        // nhìn gần như ngang thì mặt ngang chỉ còn một vạch, lúc đó giữ nguyên độ sâu
        let v = if u > 0.16 { let y = -d[1] / u; [at[0] + d[0] * cs + y * sn, at[1] - d[0] * sn + y * cs, at[2]] } else { [at[0] + d[0] * cs, at[1] - d[0] * sn, at[2] - d[1] / e.up.cos()] }; Snap::New(K::P3, [o, v[2].to_bits(), 0, 0], [v[0], v[1]]) } };
    *g = t; let f = Snap::At(i); if back { (r, f) } else { (f, r) }
}
/// Mặt phẳng qua ba điểm cắt khối. Đánh dấu và đặt tên các đỉnh của thiết diện.
pub fn cut(g: &mut Geo, p: [u32; 3], pen: Pen) -> bool {
    let s = g.space(); let b = s.base[p[0] as usize]; if b == NONE || p.iter().any(|i| s.base[*i as usize] != b) { return false; } let q = p.map(|i| s.at[i as usize]); let m = vcross(vsub(q[1], q[0]), vsub(q[2], q[0])); if !(vlen(m) > 30.0) { return false; }
    let c = g.push(K::Cut, [b, p[0], p[1], p[2]], [0.0; 2], pen); let edges: Vec<[u32; 2]> = g.n.iter().filter(|n| n.k == K::Seg && n.vis && g.n[n.i[0] as usize].line == TOP && g.n[n.i[1] as usize].line == TOP && s.base[n.i[0] as usize] == b && s.base[n.i[1] as usize] == b).map(|n| [n.i[0], n.i[1]]).collect();
    for e in edges { let (x, y) = (s.at[e[0] as usize], s.at[e[1] as usize]); let u = vnorm(vsub(y, x)); if q.iter().any(|q| { let d = vsub(*q, x); vlen(vadd(d, u, -vdot(d, u))) < 1.0 }) { continue; } let i = g.push(K::CutPt, [c, e[0], e[1], 0], [0.0; 2], pen); if g.space().at[i as usize][0].is_finite() { g.name(i, 0); } }
    true
}

#[cfg(test)]
mod tests {
    use super::*; use crate::Feel; const PEN: Pen = Pen { color: 1, base: 2.0, feel: Feel { contrast: 0.0, direction: false, kind: 0 } };
    fn by(g: &Geo, c: u8) -> u32 { g.n.iter().position(|n| n.vis && n.name == c).unwrap() as u32 }
    fn hid(g: &Geo, a: u8, b: u8) -> f32 { let s = g.space(); let (x, y) = (by(g, a), by(g, b)); let o = s.base[x as usize]; g.hull(o, &s).covered(s.at[x as usize], s.at[y as usize], g.eye(o).toward()).map_or(0.0, |c| c.1 - c.0) }
    #[test] fn pyramid_hides_exactly_the_back_edges() {
        let mut g = Geo::default(); solid(&mut g, T::Pyr4, [0.0, 0.0], [500.0, 500.0], PEN);
        for (e, want) in [("AB", 1.0), ("AD", 1.0), ("SA", 1.0), ("SB", 0.0), ("SC", 0.0), ("SD", 0.0), ("BC", 0.0), ("CD", 0.0), ("AC", 1.0), ("BD", 1.0)] { let e = e.as_bytes(); assert_eq!(hid(&g, e[0], e[1]), want, "{}{}", e[0] as char, e[1] as char); }
        let p = g.eval(); let (lo, hi) = (0..p.len()).filter(|i| g.n[*i].vis && g.n[*i].k.is_point()).fold((1e9f32, -1e9f32), |m, i| (m.0.min(p[i][0]), m.1.max(p[i][0]))); assert!(lo.abs() < 1.0 && (hi - 500.0).abs() < 1.0, "{lo} {hi}");
        // xoay nửa vòng: cạnh khuất thành thấy
        let b = g.n.iter().position(|n| n.k == K::Base).unwrap(); g.n[b].f[0] += std::f32::consts::PI; assert_eq!(hid(&g, b'S', b'A'), 0.0); assert_eq!(hid(&g, b'S', b'C'), 1.0); assert_eq!(hid(&g, b'C', b'D'), 1.0);
    }
    #[test] fn cube_section_through_midpoints_is_a_regular_hexagon() {
        let mut g = Geo::default(); solid(&mut g, T::Cube, [0.0, 0.0], [500.0, 500.0], PEN); let v = |c: &str| by(&g, c.as_bytes()[0] | if c.len() > 1 { 0x80 } else { 0 });
        let (a, b, c, d, a1, c1) = (v("A"), v("B"), v("C"), v("D"), v("A'"), v("C'")); let _ = (a, d); let m = |g: &mut Geo, x, y| { let i = g.push(K::Mid, [x, y, 0, 0], [0.0; 2], PEN); g.name(i, 0); i };
        let p = [m(&mut g, a, a1), m(&mut g, a, b), m(&mut g, b, c)]; assert!(cut(&mut g, p, PEN)); let s = g.space(); let h = g.hull(s.base[a as usize], &s); assert_eq!(h.p.len(), 6); let q = p.map(|i| s.at[i as usize]); let poly = h.section(q[0], vcross(vsub(q[1], q[0]), vsub(q[2], q[0]))); assert_eq!(poly.len(), 6);
        let l: Vec<f32> = (0..6).map(|i| vlen(vsub(poly[i], poly[(i + 1) % 6]))).collect(); assert!(l.iter().all(|x| (x - l[0]).abs() < 0.5), "{l:?}"); let n = g.n.iter().enumerate().filter(|(i, n)| n.k == K::CutPt && s.at[*i][0].is_finite()).count(); assert_eq!(n, 3); let _ = c1;
    }
    #[test] fn skew_lines_do_not_meet_and_feet_are_true() {
        let mut g = Geo::default(); solid(&mut g, T::Pyr4P, [0.0, 0.0], [500.0, 500.0], PEN); let (s, a, b, c, d) = (by(&g, b'S'), by(&g, b'A'), by(&g, b'B'), by(&g, b'C'), by(&g, b'D'));
        let x = g.push(K::Inter, [s, b, a, c], [0.0; 2], PEN); let y = g.push(K::Inter, [a, c, b, d], [0.0; 2], PEN); let h = g.push(K::Foot, [a, s, b, 0], [0.0; 2], PEN); let k = g.push(K::Drop, [a, s, b, c], [0.0; 2], PEN); let q = g.space(); let at = |i: u32| q.at[i as usize];
        assert!(!g.eval()[x as usize][0].is_finite()); assert!(vlen(vsub(at(y), vadd(at(a), vsub(at(c), at(a)), 0.5))) < 0.1); assert!(vdot(vsub(at(h), at(a)), vsub(at(s), at(b))).abs() < 5.0);
        // SA ⊥ đáy và đáy vuông: hình chiếu của A lên (SBC) chính là chân đường cao trên SB
        assert!(vlen(vsub(at(h), at(k))) < 0.5);
    }
    #[test] fn moving_a_point_moves_the_section() {
        let mut g = Geo::default(); solid(&mut g, T::Pyr4, [0.0, 0.0], [500.0, 500.0], PEN); let (s, a, b, d) = (by(&g, b'S'), by(&g, b'A'), by(&g, b'B'), by(&g, b'D')); let m = g.push(K::OnSeg, [s, a, 0, 0], [0.5, 0.0], PEN); assert!(cut(&mut g, [m, b, d], PEN));
        let c = g.n.iter().position(|n| n.k == K::Cut).unwrap(); let hit = g.affected(&[m]); assert!(hit[c]); let hit = g.affected(&[by(&g, b'S')]); assert!(hit[c]); let mut v = vec![]; g.build(c as u32, &g.eval(), &mut v); assert!(!v.is_empty() && v.iter().all(|s| s.a[0].is_finite()));
    }
    #[test] fn round_solids_draw_and_stay_finite() {
        for t in [T::Cone, T::Cyl, T::Ball] { let mut g = Geo::default(); let q = solid(&mut g, t, [100.0, 100.0], [500.0, 600.0], PEN); for up in [-1.5f32, -0.3, 0.0, 0.32, 1.5] { let b = g.n[q as usize].i[0] as usize; g.n[b].f[1] = up; let mut v = vec![]; g.build(q, &g.eval(), &mut v); assert!(v.len() > 20 && v.iter().all(|s| s.a[0].is_finite() && s.b[1].is_finite())); } }
    }
    fn khuc(g: &Geo, i: u32) -> Vec<(bool, Vec<P>)> { let s = g.space(); let n = &g.n[i as usize]; crate::oxyz::He::khoi_thuong(g, s.base[n.i[0] as usize]).khuc(&[s.at[n.i[0] as usize], s.at[n.i[1] as usize]], NONE, n.f[0] as u32) }
    #[test] fn a_line_pulled_out_of_a_solid_splits_into_hidden_and_seen() {
        let mut g = Geo::default(); solid(&mut g, T::Pyr4, [0.0, 0.0], [500.0, 500.0], PEN); let (s, a, c) = (by(&g, b'S'), by(&g, b'A'), by(&g, b'C')); let m = g.push(K::Mid, [a, c, 0, 0], [0.0; 2], PEN); let q = g.eval();
        // kéo dài SC: đầu kia nằm đúng trên đường SC
        let e = [q[c as usize][0] * 1.4 - q[s as usize][0] * 0.4, q[c as usize][1] * 1.4 - q[s as usize][1] * 0.4]; make(&mut g, T::Seg, Snap::At(c), Snap::New(K::Free, [0; 4], e), 0, PEN); let k = g.n.len() - 2; let sp = g.space(); let p = g.n.iter().rposition(|n| n.k == K::Par).unwrap(); assert!(vlen(vcross(vsub(sp.at[p], sp.at[s as usize]), vsub(sp.at[c as usize], sp.at[s as usize]))) < 1e3, "{k}"); assert!((g.eval()[p][0] - e[0]).abs() < 1.0);
        // từ tâm đáy ra ngoài: trong khối thì khuất, ra khỏi thì thấy, và đầu mút đúng chỗ nhấc bút
        make(&mut g, T::Seg, Snap::At(m), Snap::New(K::Free, [0; 4], [700.0, 200.0]), 0, PEN); let l = g.n.iter().rposition(|n| n.k == K::Seg).unwrap() as u32; let e = g.eval()[g.n[l as usize].i[1] as usize]; assert!(dist(e, [700.0, 200.0]) < 0.5, "{e:?}"); let v = khuc(&g, l); assert_eq!(v.iter().map(|r| r.0).collect::<Vec<_>>(), [true, false]);
        // tự đổi một khúc, đổi lại, và xoay thì app tính lại từ đầu
        let mid = |v: &Vec<P>| { let (a, b) = (v[0], v[v.len() - 1]); [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0] }; let p = mid(&v[0].1); g.flip(l, 0, p); assert_eq!(khuc(&g, l).iter().map(|r| r.0).collect::<Vec<_>>(), [false, false]); g.flip(l, 0, p); assert!(khuc(&g, l)[0].0); g.flip(l, 0, p);
        let b = g.n.iter().position(|n| n.k == K::Base).unwrap() as u32; g.drag(b, [0.0; 2], [20.0, 0.0]); assert_eq!(g.n[l as usize].f[0], 0.0);
    }
    #[test] fn dragging_any_vertex_resizes_the_solid() {
        let at = |g: &Geo, c: u8| g.eval()[by(g, c) as usize]; let keo = |g: &mut Geo, c: u8, d: P| { let i = by(g, c); let p = at(g, c); g.drag(i, [p[0] + d[0], p[1] + d[1]], d); };
        // mọi đỉnh của mọi khối đa diện chạy theo bút, kể cả C dựng từ A, B, D
        for t in [T::Pyr3, T::Pyr4, T::Prism, T::Box] { for c in [b'A', b'B', b'C'] { let mut g = Geo::default(); solid(&mut g, t, [0.0, 0.0], [500.0, 500.0], PEN); let p = at(&g, c); keo(&mut g, c, [30.0, 12.0]); let q = at(&g, c); assert!(dist(q, [p[0] + 30.0, p[1] + 12.0]) < 0.6, "{} {q:?} {p:?}", c as char); } }
        // lập phương phóng to vẫn là lập phương
        let mut g = Geo::default(); solid(&mut g, T::Cube, [0.0, 0.0], [500.0, 500.0], PEN); let canh = |g: &Geo, a: u8, b: u8| { let s = g.space(); vlen(vsub(s.at[by(g, a) as usize], s.at[by(g, b) as usize])) }; let l = canh(&g, b'A', b'B'); let c = g.eval()[g.n.iter().position(|n| n.k == K::Base).unwrap()]; let p = at(&g, b'C'); keo(&mut g, b'C', [(p[0] - c[0]) * 0.5, (p[1] - c[1]) * 0.5]);
        assert!((canh(&g, b'A', b'B') - l * 1.5).abs() < 0.5 && (canh(&g, b'A', b'A' | 0x80) - l * 1.5).abs() < 0.5);
        // SA vuông góc với đáy: kéo A thì S theo, kéo S chỉ đổi chiều cao
        let mut g = Geo::default(); solid(&mut g, T::Pyr3P, [0.0, 0.0], [500.0, 500.0], PEN); keo(&mut g, b'A', [-60.0, 10.0]); keo(&mut g, b'S', [40.0, -50.0]); let s = g.space(); let (a, b) = (s.at[by(&g, b'A') as usize], s.at[by(&g, b'S') as usize]); assert!((a[0] - b[0]).hypot(a[1] - b[1]) < 0.5);
        // hộp đứng vẫn đứng sau khi kéo đáy
        let mut g = Geo::default(); solid(&mut g, T::Box, [0.0, 0.0], [500.0, 500.0], PEN); keo(&mut g, b'A', [-60.0, 10.0]); let s = g.space(); for c in [b'A', b'B', b'C', b'D'] { let (a, b) = (s.at[by(&g, c) as usize], s.at[by(&g, c | 0x80) as usize]); assert!((a[0] - b[0]).hypot(a[1] - b[1]) < 0.5, "{}", c as char); }
    }
    #[test] fn round_solids_grow_from_rim_and_apex() {
        for t in [T::Cone, T::Cyl, T::Ball] { let mut g = Geo::default(); let q = solid(&mut g, t, [100.0, 100.0], [500.0, 600.0], PEN); let pos = g.eval(); let b = pos[g.n[q as usize].i[0] as usize]; let (r, h) = (g.n[q as usize].f[0], g.n[q as usize].f[1]);
            let y = if t == T::Ball { b[1] } else { b[1] + h / 2.0 * 0.32f32.cos() }; let p = [b[0] + r, y]; assert_eq!(g.vanh_tai(&pos, p, 10.0), Some(q)); g.drag(q, [p[0] + 50.0, p[1]], [50.0, 0.0]); assert!((g.n[q as usize].f[0] - r - 50.0).abs() < 1.0);
            if t != T::Ball { let c = if t == T::Cone { b'S' } else { b'O' | 0x80 }; let i = by(&g, c); let day = by(&g, b'O'); let p = g.eval(); let (s, o) = (p[i as usize], p[day as usize]); g.drag(i, [s[0], s[1] - 80.0], [0.0, -80.0]); let p = g.eval(); assert!((p[i as usize][1] - s[1] + 80.0).abs() < 0.6 && dist(p[day as usize], o) < 0.6, "{:?} {s:?} {:?} {o:?}", p[i as usize], p[day as usize]); }
        }
    }
    #[test] fn perpendicular_to_a_plane_by_pressing_inside_the_face() {
        let mut g = Geo::default(); solid(&mut g, T::Pyr4, [0.0, 0.0], [500.0, 500.0], PEN); let p = g.eval(); let v = |c: u8| p[by(&g, c) as usize]; let trong = [v(b'A')[0] * 0.3 + v(b'C')[0] * 0.7, v(b'A')[1] * 0.3 + v(b'C')[1] * 0.7]; let (s, tam) = (v(b'S'), [trong[0] + 9.0, trong[1]]);
        let mut got = vec![]; assert!(tap(&mut g, T::Drop, s, 12.0, 0, PEN, &mut got)); assert!(tap(&mut g, T::Drop, tam, 12.0, 0, PEN, &mut got), "{got:?}"); assert!(got.is_empty()); let h = g.n.iter().position(|n| n.k == K::Drop).unwrap(); let q = g.space(); assert!((q.at[h][2] - q.at[by(&g, b'A') as usize][2]).abs() < 0.5 && q.at[h][0].hypot(q.at[h][1]) < 1.0);
    }
    #[test] fn an_added_plane_hides_what_is_behind_it() {
        let mut g = Geo::default(); solid(&mut g, T::Cube, [0.0, 0.0], [500.0, 500.0], PEN); let v = |g: &Geo, c: u8, d: u8, t: f32| g.clone().push(K::OnSeg, [by(g, c), by(g, d), 0, 0], [t, 0.0], PEN) as usize; let _ = v;
        let e = |g: &Geo, c: u8, d: u8| { let (a, b) = (by(g, c), by(g, d)); g.n.iter().position(|n| n.k == K::Seg && (n.i[..2] == [a, b] || n.i[..2] == [b, a])).unwrap() as u32 }; let p = |b: u8| b | 0x80;
        assert_eq!(khuc(&g, e(&g, b'C', p(b'C'))).len(), 1); let m: Vec<u32> = [b'A', b'B', b'D'].iter().map(|c| { let i = [by(&g, *c), by(&g, p(*c)), 0, 0]; g.push(K::Mid, i, [0.0; 2], PEN) }).collect(); assert!(them_mat(&mut g, [m[0], m[1], m[2]], PEN));
        // mặt phẳng ngang ở giữa khối, nhìn từ trên xuống: nửa dưới của cạnh gần mắt bị phần chìa ra che bớt
        let v = khuc(&g, e(&g, b'C', p(b'C'))); assert!(v.len() > 1 && v.iter().any(|r| r.0)); let mut o = vec![]; let q = g.eval(); for i in 0..g.n.len() { g.build(i as u32, &q, &mut o); } assert!(o.iter().all(|s| s.a[0].is_finite()));
    }
}
