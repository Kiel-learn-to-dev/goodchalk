//! Hệ tọa độ Oxyz: điểm, vectơ, đường thẳng, mặt phẳng, mặt cầu, và các phép dựng của phương pháp tọa độ trong không gian.
//! Mọi thứ nằm trong một `K::Base` nên xoay được; phần nào nằm sau mặt phẳng hay mặt cầu tự thành nét đứt.
//! Tọa độ một điểm lưu bằng đơn vị bảng (tọa độ thật nhân `unit`), lúc tính thì đưa về phân số gọn.
//! Phần gõ lệnh và các phép tính có lời giải nằm ở `oxyz_lenh.rs`.
use crate::geo::*;
use crate::khong_gian::*;
use crate::{chu, de, dist_seg, Feel, Seg};

pub type D = [f64; 3];
pub fn cong(a: D, b: D, k: f64) -> D { [a[0] + b[0] * k, a[1] + b[1] * k, a[2] + b[2] * k] }
pub fn tru(a: D, b: D) -> D { cong(a, b, -1.0) }
pub fn cham(a: D, b: D) -> f64 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
pub fn huong(a: D, b: D) -> D { [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]] }
pub fn dai(a: D) -> f64 { cham(a, a).sqrt() }
fn nhan(a: D, k: f64) -> D { [a[0] * k, a[1] * k, a[2] * k] }
fn don_vi(a: D) -> D { nhan(a, 1.0 / dai(a).max(1e-12)) }
fn px(a: D, u: f32) -> V { [a[0] as f32 * u, a[1] as f32 * u, a[2] as f32 * u] }
fn dv(a: V, u: f32) -> D { [(a[0] / u) as f64, (a[1] / u) as f64, (a[2] / u) as f64] }

/// Phân số gần nhất có mẫu nhỏ, để số lưu dạng thập phân ngắn vẫn tính ra kết quả đúng.
pub fn gon(v: f64) -> f64 { let e = 4e-6 * v.abs().max(1.0); (1..=120).map(|d| { let d = d as f64; (v * d).round() / d }).find(|q| (q - v).abs() < e).unwrap_or(v) }
pub fn gon3(v: D) -> D { v.map(gon) }
/// Phân số tối giản bằng đúng `v`, nếu có.
pub fn phan_so(v: f64, most: i64) -> Option<(i64, i64)> {
    if !v.is_finite() || v.abs() > 1e9 { return None; } let (mut a, mut b, mut c, mut d) = (0i64, 1i64, 1i64, 0i64); let mut x = v.abs();
    for _ in 0..24 { let k = x.floor(); if k > 1e9 { break; } let k = k as i64; (a, b, c, d) = (c, d, a + k * c, b + k * d); if d > most { return None; } if (c as f64 / d as f64 - v.abs()).abs() < 1e-10 * v.abs().max(1.0) { return Some((if v < 0.0 { -c } else { c }, d)); } x = 1.0 / (x - k as f64); } None
}
fn ucln(a: i64, b: i64) -> i64 { if b == 0 { a.abs() } else { ucln(b, a % b) } }
/// Vectơ cùng phương có tọa độ nguyên tố cùng nhau, giữ nguyên chiều.
pub fn nguyen(v: D) -> D {
    let Some(q) = v.iter().map(|x| phan_so(*x, 5000)).collect::<Option<Vec<_>>>() else { return v }; let mut m = 1i64; for x in &q { m = m / ucln(m, x.1) * x.1; if m > 1_000_000 { return v; } }
    let k: Vec<i64> = q.iter().map(|x| x.0 * (m / x.1)).collect(); let g = k.iter().fold(0, |g, x| ucln(g, *x)); if g == 0 { v } else { [(k[0] / g) as f64, (k[1] / g) as f64, (k[2] / g) as f64] }
}

/// Tên một chữ của điểm, đường, mặt. Số nhỏ là chữ Hy Lạp.
pub fn ten(n: u8) -> String { let c = match n & 0x7f { 0 => return String::new(), 1 => 'α', 2 => 'β', 3 => 'γ', 4 => 'Δ', c => c as char }; if n & 0x80 != 0 { format!("{c}'") } else { c.to_string() } }
pub fn ma(c: char) -> Option<u8> { match c { 'α' => Some(1), 'β' => Some(2), 'γ' => Some(3), 'Δ' => Some(4), c if c.is_ascii_alphabetic() => Some(c as u8), _ => None } }

/// Nút của hệ trục mà một nút thuộc về, nằm ở `i[..]` thứ mấy.
fn cho_ax(k: K) -> Option<usize> { match k { K::Pl3c | K::Co3 => Some(0), K::Sph | K::Cbox => Some(1), K::Ln3 | K::FootPl | K::TwoPl | K::Ring | K::Nrm => Some(2), K::Cross | K::Pl3p | K::MeetPl | K::SphCut => Some(3), _ => None } }
/// Khối của một nút không phải điểm, để đường và mặt cũng biết mình thuộc hệ nào.
pub(crate) fn base_of(n: &Node, ba: &[u32], me: u32) -> u32 { if n.k == K::Base { me } else if n.k == K::Ax3 { n.i[0] } else { cho_ax(n.k).and_then(|k| ba.get(n.i[k] as usize)).copied().unwrap_or(NONE) } }

/// Đơn vị của một hệ. Khối thường không có hệ trục thì lấy một ô bảng.
fn don(g: &[Node], ax: u32) -> f32 { let n = &g[ax as usize]; if n.k == K::Ax3 { n.f[0] } else { 55.0 } }

/// Mặt phẳng `n.x + d = 0`, theo đơn vị của hệ trục.
fn mat(n: &Node, at: &[V], g: &[Node]) -> Option<(D, f64)> {
    match n.k {
        K::Pl3c => { let c = |k: usize| gon(f32::from_bits(n.i[k]) as f64); let v = [c(1), c(2), c(3)]; (dai(v) > 1e-9).then(|| (v, gon(n.f[0] as f64))) }
        K::Pl3p => { let u = don(g, n.i[3]); let p = |k: usize| gon3(dv(at[n.i[k] as usize], u)); let (a, b, c) = (p(0), p(1), p(2)); let m = huong(tru(b, a), tru(c, a)); if !(dai(m) > 1e-6) { return None; } let mut m = nguyen(m); if m.iter().find(|x| x.abs() > 1e-9).is_some_and(|x| *x < 0.0) { m = nhan(m, -1.0); } Some((m, gon(-cham(m, a)))) }
        _ => None,
    }
}
/// Giao tuyến: một điểm có tọa độ gọn và vectơ chỉ phương.
pub fn giao_tuyen(p: (D, f64), q: (D, f64)) -> Option<(D, D)> {
    let u = huong(p.0, q.0); if dai(u) < 1e-7 * dai(p.0) * dai(q.0) { return None; } let mut best: Option<D> = None;
    for k in 0..3 { let (i, j) = ((k + 1) % 3, (k + 2) % 3); let e = p.0[i] * q.0[j] - p.0[j] * q.0[i]; if e.abs() < 1e-9 { continue; } let mut m = [0.0; 3]; m[i] = (-p.1 * q.0[j] + q.1 * p.0[j]) / e; m[j] = (-q.1 * p.0[i] + p.1 * q.0[i]) / e;
        // ưu tiên điểm có tọa độ nguyên, rồi tới điểm gần gốc
        let cost = |v: &D| v.iter().filter(|x| (*x - x.round()).abs() > 1e-9).count() as f64 * 100.0 + dai(*v); if best.is_none_or(|b| cost(&m) < cost(&b)) { best = Some(m); } }
    Some((best?, nguyen(u)))
}
/// Điểm trong không gian của các phép dựng riêng của Oxyz. `None` nếu không phải nút của phần này.
pub(crate) fn point(n: &Node, f: P, at: &[V], base: &[u32], g: &[Node]) -> Option<(V, u32)> {
    let bad = [f32::NAN; 3]; let p = |k: usize| at[n.i[k] as usize].map(|x| x as f64);
    if n.k == K::NearL {
        let b = base[n.i[0] as usize]; if b == NONE || n.i.iter().any(|i| base[*i as usize] != b) { return Some((bad, NONE)); }
        let (u, v, w) = (tru(p(1), p(0)), tru(p(3), p(2)), tru(p(2), p(0))); let m = huong(u, v); let q = cham(m, m); if q < 1e-9 * cham(u, u) * cham(v, v) || !q.is_finite() { return Some((bad, b)); }
        return Some((cong(p(0), u, cham(huong(w, v), m) / q).map(|x| x as f32), b));
    }
    if !n.k.is_point() { return None; } let ax = n.i[cho_ax(n.k)?] as usize; let b = *base.get(ax)?; let u = don(g, ax as u32); let e = |k: usize| dv(at[n.i[k] as usize], u); let pl = |k: usize| mat(&g[n.i[k] as usize], at, g);
    let v = match n.k {
        K::Cross => Some(cong(e(0), huong(tru(e(1), e(0)), tru(e(2), e(0))), f[0] as f64)),
        K::FootPl => pl(1).map(|(m, d)| cong(e(0), m, -(cham(m, e(0)) + d) / cham(m, m))),
        K::Nrm => pl(1).map(|(m, _)| cong(e(0), m, f[0] as f64)),
        K::MeetPl => pl(2).and_then(|(m, d)| { let u = tru(e(1), e(0)); let q = cham(m, u); if q.abs() < 1e-5 * dai(m) * dai(u) { None } else { Some(cong(e(0), u, -(cham(m, e(0)) + d) / q)) } }),
        K::TwoPl => pl(0).zip(pl(1)).and_then(|(a, b)| giao_tuyen(a, b)).map(|(m, u)| cong(m, u, f[0] as f64)),
        K::SphCut => { let s = &g[n.i[2] as usize]; let c = dv(at[s.i[0] as usize], u); let w = don_vi(tru(e(1), e(0))); let m = tru(e(0), c); let (q, r) = (cham(m, w), s.f[0] as f64); let t = q * q - cham(m, m) + r * r; if t < 0.0 { None } else { Some(cong(e(0), w, -q + t.sqrt() * f[0] as f64)) } }
        _ => return None,
    };
    Some((v.map_or(bad, |v| px(v, u)), b))
}

/// Mảnh mặt phẳng được vẽ: tâm, hai phương nằm trong mặt, hai nửa cạnh.
#[derive(Clone, Copy)]
struct Manh { id: u32, c: V, n: V, u: V, v: V, a: f32, b: f32 }
impl Manh { fn goc(&self) -> [V; 4] { [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].map(|(x, y): (f32, f32)| vadd(vadd(self.c, self.u, x * self.a), self.v, y * self.b)) } }
#[derive(Clone, Debug)]
struct Chu { id: u32, k: u8, s: String, vec: bool, sub: u8, at: P, h: f32 }

/// Một hệ trục cùng mọi thứ trên nó, tính sẵn để vẽ và để chạm.
pub struct He<'a> { g: &'a Geo, pub s: Space, pub ax: u32, pub b: u32, pub u: f32, o: P, e: Eye, to: V, mp: Vec<Manh>, cau: Vec<(u32, V, f32)>, dt: Vec<(u32, V, V)>, khoi: Hull, truc: [(f32, f32); 3], chu: Vec<Chu> }
impl<'a> He<'a> {
    pub fn new(g: &'a Geo, ax: u32) -> He<'a> { Self::moi(g, ax, true) }
    fn moi(g: &'a Geo, ax: u32, nhan: bool) -> He<'a> {
        let s = g.space(); let b = if g.n[ax as usize].k == K::Base { ax } else { g.n[ax as usize].i[0] }; let e = g.eye(b); let o = g.eval()[b as usize]; let u = don(&g.n, ax); let khoi = g.hull(b, &s); let mut h = He { g, s, ax, b, u, o, e, to: e.toward(), mp: vec![], cau: vec![], dt: vec![], khoi, truc: [(1.0, 3.0); 3], chu: vec![] };
        h.dan(); if nhan && g.n[ax as usize].k == K::Ax3 { h.dat_chu(); } h
    }
    /// Chỉ để xét thấy và khuất, không dàn chữ.
    pub(crate) fn khoi_thuong(g: &'a Geo, ax: u32) -> He<'a> { Self::moi(g, ax, false) }
    pub fn v(&self, i: u32) -> D { gon3(dv(self.s.at[i as usize], self.u)) }
    pub fn mat(&self, i: u32) -> Option<(D, f64)> { mat(&self.g.n[i as usize], &self.s.at, &self.g.n) }
    pub fn len(&self, v: V) -> P { let q = self.e.flat(v); [q[0] + self.o[0], q[1] + self.o[1]] }
    fn mine(&self, i: usize) -> bool { let n = &self.g.n[i]; n.k != K::Base && (self.s.base[i] == self.b || owner(n, &self.s.base) == self.b) }
    /// Tính cỡ trục, cỡ mảnh mặt phẳng, độ dài đường thẳng sao cho ôm hết các điểm.
    fn dan(&mut self) {
        let g = self.g; let u = self.u; let mut on: Vec<u32> = vec![]; let add = |i: u32, on: &mut Vec<u32>| if !on.contains(&i) && self.s.at[i as usize][0].is_finite() { on.push(i); };
        for i in 0..g.n.len() { let n = &g.n[i]; if !n.vis || !self.mine(i) { continue; } if n.k.is_point() { add(i as u32, &mut on); } else if n.k == K::Seg { add(n.i[0], &mut on); add(n.i[1], &mut on); } }
        let p: Vec<V> = on.iter().map(|i| self.s.at[*i as usize]).collect(); let mut r = [(0.0f32, 3.2f32); 3]; let put = |q: V, m: f32, r: &mut [(f32, f32); 3]| for k in 0..3 { r[k].0 = r[k].0.max(m - q[k] / u); r[k].1 = r[k].1.max(q[k] / u + m); }; for q in &p { put(*q, 0.0, &mut r); }
        for i in 0..g.n.len() { let n = &g.n[i]; if n.k == K::Sph && n.vis && self.mine(i) { let c = self.s.at[n.i[0] as usize]; if c[0].is_finite() { self.cau.push((i as u32, c, n.f[0] * u)); put(c, n.f[0], &mut r); } } }
        // đường xuyên mặt phẳng thì kéo quá chỗ xuyên, và mảnh mặt phẳng ôm lấy chỗ ấy
        let ms: Vec<(V, f32)> = (0..g.n.len()).filter(|&i| g.n[i].vis && matches!(g.n[i].k, K::Pl3c | K::Pl3p) && self.mine(i)).filter_map(|i| self.mat(i as u32)).map(|(m, d)| (px(don_vi(m), 1.0), (-d / dai(m)) as f32 * u)).collect(); let mut xu: Vec<V> = vec![];
        for i in 0..g.n.len() { let n = &g.n[i]; if !n.vis || !self.mine(i) { continue; } match n.k {
            K::Ln3 => { let (a, b) = (self.s.at[n.i[0] as usize], self.s.at[n.i[1] as usize]); let w = vsub(b, a); let l = vlen(w); if !(l > 0.01) { continue; } let w = [w[0] / l, w[1] / l, w[2] / l]; let (mut lo, mut hi) = (0.0f32, l);
                for q in &p { let d = vsub(*q, a); let t = vdot(d, w); if vlen(vadd(d, w, -t)) < 0.02 * u && t.abs() < 14.0 * u { lo = lo.min(t); hi = hi.max(t); } } for (m, d) in &ms { let q = vdot(*m, w); if q.abs() < 0.12 { continue; } let t = (d - vdot(*m, a)) / q; if t > lo - 3.5 * u && t < hi + 3.5 * u { lo = lo.min(t); hi = hi.max(t); xu.push(vadd(a, w, t)); } } let m = (1.3 * u).max((4.4 * u - (hi - lo)) / 2.0); self.dt.push((i as u32, vadd(a, w, lo - m), vadd(a, w, hi + m))); }
            _ => {} } }
        for i in 0..g.n.len() { let n = &g.n[i]; if !n.vis || !self.mine(i) { continue; } match n.k {
            K::Pl3c | K::Pl3p => { let Some((m, d)) = self.mat(i as u32) else { continue }; let l = dai(m); let w = don_vi(m); let hu = if w[0].hypot(w[1]) < 1e-6 { [1.0, 0.0, 0.0] } else { don_vi(huong([0.0, 0.0, 1.0], w)) }; let hv = huong(w, hu); let f = |v: D| px(v, 1.0);
                let (n0, hu, hv) = (f(w), f(hu), f(hv)); let d0 = (-d / l) as f32 * u; let mut q: Vec<V> = p.iter().chain(&xu).copied().filter(|q| (vdot(*q, n0) - d0).abs() < 0.02 * u).collect(); if n.k == K::Pl3p { q.extend(n.i[..3].iter().map(|k| self.s.at[*k as usize])); }
                if g.n[self.ax as usize].k == K::Ax3 { for k in 0..3 { if m[k].abs() > 1e-9 && (d / m[k]).abs() < 7.0 { let mut e = [0.0f32; 3]; e[k] = (-d / m[k]) as f32 * u; q.push(e); } } } if !self.khoi.empty() { if let Some(o) = q.first().copied() { q.extend(self.khoi.section(o, n0)); } } for (_, c, r) in &self.cau { let h = d0 - vdot(*c, n0); if h.abs() < r * 1.02 { let c = vadd(*c, n0, h); for (a, k) in [(hu, 1.0f32), (hu, -1.0), (hv, 1.0), (hv, -1.0)] { q.push(vadd(c, a, k * r)); } } } if q.is_empty() { q.push(vadd([0.0; 3], n0, d0)); }
                let le = if self.khoi.empty() { 0.7 } else { 1.2 } * u; let x = |a: V| q.iter().map(|q| vdot(*q, a)).fold((1e9f32, -1e9f32), |m, v| (m.0.min(v), m.1.max(v))); let (a, b) = (x(hu), x(hv)); let c = vadd(vadd(vadd([0.0; 3], n0, d0), hu, (a.0 + a.1) / 2.0), hv, (b.0 + b.1) / 2.0);
                self.mp.push(Manh { id: i as u32, c, n: n0, u: hu, v: hv, a: ((a.1 - a.0) / 2.0 + le).max(2.0 * u), b: ((b.1 - b.0) / 2.0 + le).max(2.0 * u) }); }
            _ => {}
        } }
        self.truc = r.map(|(a, b)| (a + 0.8, b + 1.0));
    }
    /// Điểm `x` có nằm sau một mặt phẳng hay mặt cầu nào không.
    fn khuat(&self, x: V, bo: u32) -> bool {
        if self.khoi.hides(x, self.to) { return true; }
        for m in &self.mp { if m.id == bo { continue; } let q = vdot(m.n, self.to); if q.abs() < 0.02 { continue; } let t = (vdot(m.n, m.c) - vdot(m.n, x)) / q; if t < 1.5 { continue; } let d = vsub(vadd(x, self.to, t), m.c); if vdot(d, m.u).abs() < m.a && vdot(d, m.v).abs() < m.b { return true; } }
        for (i, c, r) in &self.cau { if *i == bo { continue; } let r = r - 0.8; let d = vsub(x, *c); let b = vdot(d, self.to); let q = b * b - vdot(d, d) + r * r; if q > 0.0 && -b + q.sqrt() > 2.0 { return true; } } false
    }
    /// Vẽ đường gấp khúc: phần thấy nét liền, phần khuất nét đứt.
    pub(crate) fn net(&self, pen: Pen, v: &[V], bo: u32, out: &mut Vec<Seg>) {
        let thang = v.len() == 2; for (h, q) in self.khuc(v, bo, 0) { if thang { Geo::path(pen, &[q[0], q[q.len() - 1]], h as u8, out); } else { Geo::path(pen, &q, h as u8, out); } }
    }
    /// Chia đường gấp khúc thành các khúc thấy và khuất. `dao` là các khúc người dùng đã tự đổi nét, mỗi bit một khúc.
    pub(crate) fn khuc(&self, v: &[V], bo: u32, dao: u32) -> Vec<(bool, Vec<P>)> {
        let mut runs: Vec<(bool, Vec<P>, f32)> = vec![];
        for w in v.windows(2) { let d = vsub(w[1], w[0]); let (a, b) = (self.len(w[0]), self.len(w[1])); let l = dist(a, b); let n = (l / 4.0).ceil().clamp(1.0, 600.0) as i32;
            for i in 0..n { let (s, t) = (i as f32 / n as f32, (i + 1) as f32 / n as f32); let h = self.khuat(vadd(w[0], d, (s + t) / 2.0), bo); let at = |t: f32| [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]; match runs.last_mut() { Some(r) if r.0 == h => { r.1.push(at(t)); r.2 += l / n as f32; } _ => runs.push((h, vec![at(s), at(t)], l / n as f32)) } } }
        // mẩu quá ngắn thì nhập vào bên cạnh, khỏi lấm tấm
        while runs.len() > 1 { let Some(k) = (0..runs.len()).filter(|&k| runs[k].2 < 9.0).min_by(|a, b| runs[*a].2.total_cmp(&runs[*b].2)) else { break }; runs[k].0 = !runs[k].0; let mut o: Vec<(bool, Vec<P>, f32)> = vec![]; for r in runs { match o.last_mut() { Some(q) if q.0 == r.0 => { q.1.extend_from_slice(&r.1[1..]); q.2 += r.2; } _ => o.push(r) } } runs = o; }
        runs.into_iter().enumerate().map(|(k, r)| (r.0 ^ (dao >> k.min(31) & 1 == 1), r.1)).collect()
    }
    fn mui(pen: Pen, a: P, b: P, k: f32, out: &mut Vec<Seg>) { let l = dist(a, b); if l < 2.0 { return; } let k = k.min(l * 0.5); let u = [(a[0] - b[0]) / l, (a[1] - b[1]) / l]; for s in [0.4f32, -0.4] { let (y, x) = s.sin_cos(); Geo::path(pen, &[b, [b[0] + (u[0] * x - u[1] * y) * k, b[1] + (u[0] * y + u[1] * x) * k]], 0, out); } }
    fn vong(&self, c: V, u: V, w: V, r: f32) -> Vec<V> { (0..=144).map(|i| { let (s, k) = (i as f32 / 144.0 * std::f32::consts::TAU).sin_cos(); vadd(vadd(c, u, r * k), w, r * s) }).collect() }
    fn ngang(&self) -> (V, V) { let (s, c) = self.e.yaw.sin_cos(); let u = [c, -s, 0.0]; let t = self.to; (u, [t[1] * u[2] - t[2] * u[1], t[2] * u[0] - t[0] * u[2], t[0] * u[1] - t[1] * u[0]]) }
    fn tron_giao(&self, n: &Node) -> Option<(V, V, V, f32)> { let s = &self.g.n[n.i[0] as usize]; let c = dv(self.s.at[s.i[0] as usize], self.u); let (m, d) = self.mat(n.i[1])?; let l = dai(m); let h = (cham(m, c) + d) / l; let r2 = (s.f[0] as f64).powi(2) - h * h; if r2 < 1e-6 { return None; } let w = don_vi(m); let a = if w[2].abs() > 0.99 { [1.0, 0.0, 0.0] } else { don_vi(huong([0.0, 0.0, 1.0], w)) }; Some((px(cong(c, w, -h), self.u), px(a, 1.0), px(huong(w, a), 1.0), r2.sqrt() as f32 * self.u)) }
    fn hop(&self, i: u32) -> [V; 7] { let [x, y, z] = self.s.at[i as usize]; [[x, y, z], [x, y, 0.0], [x, 0.0, 0.0], [0.0, y, 0.0], [0.0, 0.0, z], [0.0; 3], [0.0; 3]] }
    /// Đường viền trên bảng của một nút, để chạm và để đặt chữ tránh ra.
    fn vien(&self, i: u32) -> Vec<Vec<P>> {
        let n = &self.g.n[i as usize]; let f = |v: &[V]| -> Vec<P> { v.iter().map(|v| self.len(*v)).collect() };
        match n.k {
            K::Seg => { let (a, b) = (self.s.at[n.i[0] as usize], self.s.at[n.i[1] as usize]); if a[0].is_finite() && b[0].is_finite() { vec![f(&[a, b])] } else { vec![] } }
            K::Ln3 => self.dt.iter().filter(|d| d.0 == i).map(|d| f(&[d.1, d.2])).collect(), K::Pl3c | K::Pl3p => self.mp.iter().filter(|m| m.id == i).map(|m| { let g = m.goc(); f(&[g[0], g[1], g[2], g[3], g[0]]) }).collect(),
            K::Sph => { let (u, w) = self.ngang(); self.cau.iter().filter(|c| c.0 == i).map(|c| f(&self.vong(c.1, u, w, c.2))).collect() }
            K::Ring => self.tron_giao(n).map(|(c, u, w, r)| f(&self.vong(c, u, w, r))).into_iter().collect(),
            K::Cbox => { let h = self.hop(n.i[0]); if !h[0][0].is_finite() { return vec![]; } [[0, 1], [1, 2], [1, 3], [0, 4], [1, 5]].iter().map(|e| f(&[h[e[0]], h[e[1]]])).collect() }
            K::Ax3 => (0..3).map(|k| { let (a, b) = self.dau_truc(k); f(&[a, b]) }).collect(), _ => vec![],
        }
    }
    fn dau_truc(&self, k: usize) -> (V, V) { let (mut a, mut b) = ([0.0; 3], [0.0; 3]); a[k] = -self.truc[k].0 * self.u; b[k] = self.truc[k].1 * self.u; (a, b) }

    // ---- chữ ----
    /// Xếp mọi nhãn vào chỗ thoáng nhất quanh vật của nó, không đè nét và không đè nhau.
    fn dat_chu(&mut self) {
        let g = self.g; let mut l: Vec<(P, P)> = vec![]; for i in 0..g.n.len() { if g.n[i].vis && self.mine(i) { for v in self.vien(i as u32) { let k = if v.len() > 20 { 6 } else { 1 }; let q: Vec<P> = v.iter().copied().step_by(k).collect(); l.extend(q.windows(2).map(|w| (w[0], w[1]))); } } }
        let mut bx: Vec<[f32; 4]> = vec![]; let mut out: Vec<Chu> = vec![];
        let mut dat = |id: u32, k: u8, s: String, vec: bool, sub: u8, h: f32, c: Vec<P>| {
            let w = rong(&s, sub, h); let mut best = (-1e9f32, c[0]);
            for (j, q) in c.iter().enumerate() { let r = [q[0] - w / 2.0, q[1] - h * 0.42, q[0] + w / 2.0, q[1] + h * 0.42]; let hit = bx.iter().any(|b| r[0] < b[2] + 3.0 && r[2] > b[0] - 3.0 && r[1] < b[3] + 2.0 && r[3] > b[1] - 2.0); let mut m = 14.0f32;
                let n = (w / (h * 0.6)).ceil().max(1.0) as i32; for e in 0..=n { let x = r[0] + w * e as f32 / n as f32; for y in [r[1], q[1], r[3]] { for (a, b) in &l { m = m.min(dist_seg([x, y], *a, *b)); } } }
                let v = m - if hit { 60.0 } else { 0.0 } - j as f32 * 0.12; if v > best.0 { best = (v, *q); } }
            let q = best.1; bx.push([q[0] - w / 2.0, q[1] - h * 0.42 - if vec { 9.0 } else { 0.0 }, q[0] + w / 2.0, q[1] + h * 0.42]); out.push(Chu { id, k, s, vec, sub, at: q, h });
        };
        let quanh = |c: P, w: f32, h: f32, near: f32| -> Vec<P> { [near, near + 9.0, near + 20.0].iter().flat_map(|r| (0..12).map(move |i| { let (s, k) = (-0.7 + i as f32 * std::f32::consts::TAU / 12.0).sin_cos(); [c[0] + k * (r + w / 2.0), c[1] + s * (r + h * 0.42)] })).collect() };
        // điểm có tên trùng gốc thì ghi chung một nhãn
        let goc = (0..g.n.len()).find(|&i| g.n[i].vis && g.n[i].name != 0 && g.n[i].name != b'O' && g.n[i].k.is_point() && self.mine(i) && self.s.at[i][0].is_finite() && vlen(self.s.at[i]) < 0.02 * self.u && !g.n.iter().any(|c| c.k == K::Co3 && c.vis && c.i[1] == i as u32)).filter(|_| g.n[self.ax as usize].vis);
        // tên trục ở đầu mũi tên
        if g.n[self.ax as usize].vis { let h = 33.0; for (k, s) in ["x", "y", "z"].iter().enumerate() { let (a, b) = self.dau_truc(k); let (a, b) = (self.len(a), self.len(b)); let l = dist(a, b).max(1.0); let u = [(b[0] - a[0]) / l, (b[1] - a[1]) / l]; let e = [b[0] - u[0] * 8.0, b[1] - u[1] * 8.0]; let m = [-u[1], u[0]]; let r = 22.0; dat(self.ax, k as u8, s.to_string(), false, 0, h, vec![[e[0] + m[0] * r, e[1] + m[1] * r], [e[0] - m[0] * r, e[1] - m[1] * r], [b[0] + u[0] * 20.0, b[1] + u[1] * 20.0], [e[0] + m[0] * 32.0, e[1] + m[1] * 32.0], [e[0] - m[0] * 32.0, e[1] - m[1] * 32.0], [b[0] + u[0] * 32.0, b[1] + u[1] * 32.0], [e[0] - u[0] * 24.0 + m[0] * r, e[1] - u[1] * 24.0 + m[1] * r], [e[0] - u[0] * 24.0 - m[0] * r, e[1] - u[1] * 24.0 - m[1] * r]]); }
            let o = self.o; let t = goc.map_or("O".into(), |i| format!("O≡{}", ten(g.n[i].name))); let w = rong(&t, 0, 29.0); dat(self.ax, 3, t, false, 0, 29.0, quanh(o, w, 29.0, 8.0)); }
        for pass in 0..2 { for i in 0..g.n.len() {
            let n = &g.n[i]; if !n.vis || !self.mine(i) { continue; } let id = i as u32;
            if n.k == K::Cbox && pass == 0 { let h = self.hop(n.i[0]); if !h[0][0].is_finite() { continue; } let v = self.v(n.i[0]); for k in 0..3 { if v[k].abs() < 1e-6 { continue; } let c = self.len(h[2 + k]); let s = so_thuong(v[k]); let w = rong(&s, 0, 27.0); dat(id, k as u8, s, false, 0, 27.0, quanh(c, w, 27.0, 7.0)); } }
            if n.k == K::Co3 && pass == 0 { let q = self.s.at[n.i[1] as usize]; if !q[0].is_finite() { continue; } let v = self.v(n.i[1]); let s = format!("{}({}; {}; {})", ten(g.n[n.i[1] as usize].name), so_thuong(v[0]), so_thuong(v[1]), so_thuong(v[2])); let w = rong(&s, 0, 28.0); dat(id, 0, s, false, 0, 28.0, quanh(self.len(q), w, 28.0, 8.0)); }
            if n.name == 0 { continue; }
            if n.k.is_point() && pass == 0 { let q = self.s.at[i]; if !q[0].is_finite() || goc == Some(i) || n.name == b'O' && vlen(q) < 0.02 * self.u && g.n[self.ax as usize].vis || g.n.iter().any(|c| c.k == K::Co3 && c.vis && c.i[1] == id) { continue; } dat(id, 0, ten(n.name), false, 0, 32.0, quanh(self.len(q), 20.0, 32.0, 9.0)); }
            if n.k == K::Seg && pass == 1 { let Some(v) = self.vien(id).pop() else { continue }; let (a, b) = (v[0], v[1]); let l = dist(a, b); if l < 6.0 { continue; } let m = [-(b[1] - a[1]) / l, (b[0] - a[0]) / l]; let mut c = vec![]; for r in [23.0f32, 31.0] { for t in [0.55f32, 0.4, 0.7, 0.85, 0.25] { for s in [1.0f32, -1.0] { c.push([a[0] + (b[0] - a[0]) * t + m[0] * s * r, a[1] + (b[1] - a[1]) * t + m[1] * s * r + 3.0]); } } } dat(id, 0, ten(n.name), n.line == 2, n.f[1] as u8, 31.0, c); }
            if n.k == K::Ln3 && pass == 1 { let Some(v) = self.vien(id).pop() else { continue }; let (a, b) = (v[0], v[1]); let l = dist(a, b).max(1.0); let m = [-(b[1] - a[1]) / l, (b[0] - a[0]) / l]; let mut c = vec![]; for t in [0.96f32, 0.04, 0.88, 0.12] { for s in [1.0f32, -1.0] { c.push([a[0] + (b[0] - a[0]) * t + m[0] * s * 22.0, a[1] + (b[1] - a[1]) * t + m[1] * s * 22.0]); } } dat(id, 0, ten(n.name), false, n.f[1] as u8, 32.0, c); }
            if matches!(n.k, K::Pl3c | K::Pl3p | K::Sph) && pass == 1 { let Some(v) = self.vien(id).pop() else { continue }; let s = format!("({})", ten(n.name)); let w = rong(&s, 0, 31.0);
                let c: Vec<P> = if n.k == K::Sph { [30, 114, 20, 124, 72].iter().map(|k| { let (q, o) = (v[*k], [(v[0][0] + v[72][0]) / 2.0, (v[0][1] + v[72][1]) / 2.0]); let l = dist(q, o).max(1.0); [q[0] + (q[0] - o[0]) / l * (w / 2.0 + 12.0), q[1] + (q[1] - o[1]) / l * 26.0] }).collect() }
                    // chữ nằm trong góc của mảnh mặt phẳng, góc nhọn thì lùi vào xa hơn
                    else { let mut c = vec![]; for z in [34.0f32, 46.0, 60.0] { for k in 0..4 { let (p, a, b) = (v[k], v[(k + 3) % 4], v[k + 1]); let f = |q: P| { let l = dist(p, q).max(1.0); [(q[0] - p[0]) / l, (q[1] - p[1]) / l] }; let (x, y) = (f(a), f(b)); let si = (x[0] * y[1] - x[1] * y[0]).abs().max(0.3); c.push([p[0] + (x[0] + y[0]) * z / si, p[1] + (x[1] + y[1]) * z / si]); } } c };
                dat(id, 0, s, false, 0, 31.0, c); }
        } }
        self.chu = out;
    }
    fn viet(&self, id: u32, k: Option<u8>, pen: Pen, out: &mut Vec<Seg>) { let q = Pen { base: (pen.base * 0.72).clamp(1.2, 2.7), ..pen }; for c in self.chu.iter().filter(|c| c.id == id && k.is_none_or(|k| c.k == k)) { viet(&c.s, c.vec, c.sub, c.at, c.h, q, out); } }

    /// Dựng nét của một nút.
    fn build(&self, id: u32, out: &mut Vec<Seg>) -> bool {
        let n = &self.g.n[id as usize]; let nhe = Feel { direction: false, ..n.pen.feel }; let manh = Pen { base: (n.pen.base * 0.62).clamp(1.0, 3.0), feel: nhe, ..n.pen };
        if n.k.is_point() { let q = self.s.at[id as usize]; if !q[0].is_finite() { return true; } let p = self.len(q); let r = n.pen.base.max(1.6) * 1.05; out.push(Seg { a: p, b: p, r: [r, r], d: [1.0, 1.0] }); self.viet(id, None, n.pen, out); return true; }
        match n.k {
            K::Ax3 => {
                for k in 0..3 { let (a, b) = self.dau_truc(k); self.net(manh, &[a, b], NONE, out); let (p, q) = (self.len(a), self.len(b)); Self::mui(manh, p, q, 16.0, out);
                    let l = dist(p, q); if l < self.u { continue; } let m = [-(q[1] - p[1]) / l * 5.0, (q[0] - p[0]) / l * 5.0]; let vach = Pen { base: manh.base * 0.8, ..manh };
                    for i in (-self.truc[k].0 + 0.3).ceil() as i32..=(self.truc[k].1 - 0.55).floor() as i32 { if i == 0 { continue; } let mut c = [0.0; 3]; c[k] = i as f32 * self.u; let c = self.len(c); Geo::path(vach, &[[c[0] - m[0], c[1] - m[1]], [c[0] + m[0], c[1] + m[1]]], 0, out); } }
                self.viet(id, None, n.pen, out);
            }
            K::Seg => { let (a, b) = (self.s.at[n.i[0] as usize], self.s.at[n.i[1] as usize]); if !a[0].is_finite() || !b[0].is_finite() { return true; } let (p, q) = (self.len(a), self.len(b)); if dist(p, q) < 0.5 { return true; }
                match n.line { 0 | 2 => for (h, q) in self.khuc(&[a, b], NONE, n.f[0] as u32) { Geo::path(n.pen, &[q[0], q[q.len() - 1]], h as u8, out); }, k => Geo::path(n.pen, &[p, q], match k { SOLID => 0, 1 => 1, 3 => 2, _ => 3 }, out) } if n.line == 2 { Self::mui(n.pen, p, q, 13.0 + n.pen.base * 2.2, out); } self.viet(id, None, n.pen, out); }
            K::Ln3 => { for d in self.dt.iter().filter(|d| d.0 == id) { self.net(n.pen, &[d.1, d.2], NONE, out); } self.viet(id, None, n.pen, out); }
            K::Pl3c | K::Pl3p => { for m in self.mp.iter().filter(|m| m.id == id) { let g = m.goc(); for k in 0..4 { self.net(n.pen, &[g[k], g[(k + 1) % 4]], id, out); } if !self.khoi.empty() { let mut c = self.khoi.section(m.c, m.n); if let Some(f) = c.first().copied() { c.push(f); self.net(n.pen, &c, id, out); } } } self.viet(id, None, n.pen, out); }
            K::Sph => { let (u, w) = self.ngang(); for c in self.cau.iter().filter(|c| c.0 == id) { self.net(n.pen, &self.vong(c.1, u, w, c.2), id, out); self.net(manh, &self.vong(c.1, [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], c.2), NONE, out); } self.viet(id, None, n.pen, out); }
            K::Ring => if let Some((c, u, w, r)) = self.tron_giao(n) { self.net(n.pen, &self.vong(c, u, w, r), n.i[1], out); },
            K::Cbox => { for v in self.vien(id) { Geo::path(manh, &v, 1, out); } self.viet(id, None, n.pen, out); }
            K::Co3 => self.viet(id, None, n.pen, out),
            _ => return false,
        }
        true
    }
}
/// Bề rộng một nhãn.
fn rong(s: &str, sub: u8, h: f32) -> f32 { s.chars().map(|c| adv(c) * h).sum::<f32>() + if sub > 0 { 0.36 * h } else { 0.0 } }
fn adv(c: char) -> f32 { if c == ' ' { 0.18 } else { chu::glyph(if c == 'x' { '𝑥' } else { c }).map_or(0.4, |g| g.adv / 1000.0) + if c.is_ascii_digit() { 0.02 } else { 0.0 } } }
/// Viết một nhãn, `at` là tâm. `vec` thêm mũi tên trên đầu, `sub` là chỉ số dưới.
fn viet(s: &str, vec: bool, sub: u8, at: P, h: f32, pen: Pen, out: &mut Vec<Seg>) {
    let feel = Feel { direction: false, ..pen.feel }; let mut net = |c: char, x: f32, y: f32, h: f32| if let Some(g) = chu::glyph(if c == 'x' { '𝑥' } else { c }) { for l in &g.lines { let l: Vec<P> = l.iter().map(|p| [x + p[0] * h / 1000.0, y - p[1] * h / 1000.0]).collect(); de::ink(&chu::smooth(&l, 4.0), pen.base, feel, out); } };
    let w = rong(s, sub, h); let (mut x, y) = (at[0] - w / 2.0, at[1] + h * 0.35); let x0 = x; for c in s.chars() { net(c, x, y, h); x += adv(c) * h; } if sub > 0 { net((b'0' + sub.min(9)) as char, x, y + h * 0.2, h * 0.66); }
    if vec { let high = s.chars().any(|c| c.is_uppercase() || "bdfhklt".contains(c)); let y = y - h * if high { 0.92 } else { 0.68 }; let (a, b) = ([x0 - 1.0, y], [x.max(x0 + h * 0.45) + 2.0, y]); let k = Pen { base: pen.base * 0.85, feel, ..pen }; Geo::path(k, &[a, b], 0, out); for d in [-4.0, 4.0] { Geo::path(k, &[b, [b[0] - 6.0, y + d]], 0, out); } }
}
/// Số viết trên hình: nguyên, phân số hoặc thập phân ngắn.
pub fn so_thuong(v: f64) -> String { match phan_so(gon(v), 120) { Some((a, 1)) => a.to_string(), Some((a, b)) => format!("{a}/{b}"), None => format!("{}", (v * 100.0).round() / 100.0).replace('.', ",") } }

impl Geo {
    /// Hệ trục Oxyz của khối `b`.
    pub fn oxyz_of(&self, b: u32) -> Option<u32> { if b == NONE { None } else { self.n.iter().position(|n| n.k == K::Ax3 && n.i[0] == b).map(|i| i as u32) } }
    /// Hệ cần xét che khuất chung: có hệ trục, hoặc khối đã được thêm mặt phẳng, đường thẳng.
    pub(crate) fn he_cua(&self, b: u32) -> Option<u32> { if b == NONE { return None; } self.oxyz_of(b).or_else(|| self.n.iter().any(|n| n.vis && n.k == K::Pl3p && n.i[3] == b).then_some(b)) }
    pub(crate) fn build_oxyz(&self, id: u32, out: &mut Vec<Seg>) -> bool {
        let n = &self.n[id as usize]; let mine = n.k as u8 >= K::Ax3 as u8; if !(mine || n.k.is_point() || n.k == K::Seg) || !self.n.iter().any(|n| n.k as u8 >= K::Ax3 as u8) { return false; } let s = self.space();
        let b = if n.k.is_point() || mine { s.base[id as usize] } else { owner(n, &s.base) }; let Some(ax) = self.he_cua(b) else { return mine }; if self.n[ax as usize].k == K::Base && n.k.is_point() { return false; } He::new(self, ax).build(id, out)
    }
    /// Một vật trong hệ đổi thì phần khuất và chỗ đặt chữ của cả hệ đổi theo.
    pub(crate) fn lan_oxyz(&self, m: &mut [bool]) {
        if !self.n.iter().any(|n| n.k as u8 >= K::Ax3 as u8) { return; } let s = self.space(); let he = |i: usize| { let n = &self.n[i]; if n.k == K::Base { i as u32 } else if s.base[i] != NONE { s.base[i] } else { owner(n, &s.base) } };
        for ax in 0..self.n.len() { let n = &self.n[ax]; let b = match n.k { K::Ax3 => n.i[0], K::Pl3p if self.n[n.i[3] as usize].k == K::Base => n.i[3], _ => continue }; if (0..self.n.len()).any(|i| m[i] && he(i) == b) { for i in 0..self.n.len() { if he(i) == b { m[i] = true; } } } }
    }
    /// Kéo điểm có tọa độ: chạy dọc theo trục gần hướng kéo nhất, dừng ở nửa đơn vị.
    pub(crate) fn drag_oxyz(&mut self, id: u32, d: P) -> bool {
        let n = self.n[id as usize].clone(); let Some(ax) = self.oxyz_of(n.i[0]) else { return false }; let u = self.n[ax as usize].f[0]; let e = self.eye(n.i[0]); let mut best = (0.0f32, 0usize, 0.0f32);
        for k in 0..3 { let mut v = [0.0; 3]; v[k] = 1.0; let q = e.flat(v); let l = q[0].hypot(q[1]); if l < 0.12 { continue; } let t = d[0] * q[0] + d[1] * q[1]; if t.abs() / l > best.0 { best = (t.abs() / l, k, t / (l * l)); } }
        let mut v = [n.f[0], n.f[1], f32::from_bits(n.i[1])]; v[best.1] = ((v[best.1] + best.2) / u * 2.0).round() / 2.0 * u; let m = &mut self.n[id as usize]; m.f = [v[0], v[1]]; m.i[1] = v[2].to_bits(); true
    }
}

/// Đặt một hệ trục mới, gốc ở `o`.
pub fn he_truc(g: &mut Geo, o: P, unit: f32, pen: Pen) -> u32 { let c = g.push(K::Free, [0; 4], o, pen); g.n[c as usize].vis = false; let b = g.push(K::Base, [c, 0, 0, 0], [-2.07, 0.36], pen); g.push(K::Ax3, [b, 0, 0, 0], [unit, 0.0], pen) }
/// Phóng to hay thu nhỏ cả hệ quanh gốc.
pub fn doi_co(g: &mut Geo, ax: u32, k: f32) {
    let (b, u) = (g.n[ax as usize].i[0], g.n[ax as usize].f[0]); let k = (u * k).clamp(14.0, 220.0) / u; g.n[ax as usize].f[0] = u * k; for n in &mut g.n { if n.k == K::P3 && n.i[0] == b { n.f = [n.f[0] * k, n.f[1] * k]; n.i[1] = (f32::from_bits(n.i[1]) * k).to_bits(); } }
}
/// Khung chứa mọi nét của hệ.
pub fn khung(g: &Geo, ax: u32) -> [f32; 4] { let h = He::new(g, ax); let mut v = vec![]; for i in 0..g.n.len() { if g.n[i].vis && h.mine(i) { h.build(i as u32, &mut v); } } v.iter().fold([1e9, 1e9, -1e9, -1e9], |m: [f32; 4], s| [m[0].min(s.a[0]).min(s.b[0]), m[1].min(s.a[1]).min(s.b[1]), m[2].max(s.a[0]).max(s.b[0]), m[3].max(s.a[1]).max(s.b[1])]) }
/// Các nét trên bảng thuộc về hệ này.
pub fn net_cua(g: &Geo, ax: u32) -> std::collections::HashSet<u32> { let h = He::new(g, ax); (0..g.n.len()).filter(|&i| h.mine(i) && g.n[i].item != NONE).map(|i| g.n[i].item).collect() }
pub fn cham_khung(a: &[f32; 4], b: &[f32; 4]) -> bool { a[0] < b[2] && b[0] < a[2] && a[1] < b[3] && b[1] < a[3] }
/// Đoạn dời ngắn nhất để khung `r` không đè lên các ô `can`, vẫn nằm trong bảng rộng `w`. Không dời quá nửa cỡ hình.
pub fn tranh(r: [f32; 4], can: &[[f32; 4]], w: f32) -> Option<P> {
    let m = 14.0; let r = [r[0] - m, r[1] - m, r[2] + m, r[3] + m]; let most = (r[2] - r[0]).max(r[3] - r[1]) * 0.5; let can: Vec<_> = can.iter().filter(|c| cham_khung(&[r[0] - most, r[1] - most, r[2] + most, r[3] + most], c)).collect();
    let (lo, hi) = (4.0 - r[0], w - 4.0 - r[2]); let trong = |d: P| d[0] >= lo.min(0.0) - 0.01 && d[0] <= hi.max(0.0) + 0.01 && (r[1] + d[1] >= 0.0 || d[1] >= 0.0); let ho = |d: P| !can.iter().any(|c| cham_khung(&[r[0] + d[0], r[1] + d[1], r[2] + d[0], r[3] + d[1]], c));
    let gom = |mut v: Vec<f32>| { for x in &mut v { *x += x.signum(); } v.retain(|x| x.abs() <= most); v.push(0.0); v.sort_by(|a, b| a.abs().total_cmp(&b.abs())); v.dedup_by(|a, b| (*a - *b).abs() < 1.0); v.truncate(160); v };
    let (x, y) = (gom(can.iter().flat_map(|c| [c[0] - r[2], c[2] - r[0]]).collect()), gom(can.iter().flat_map(|c| [c[1] - r[3], c[3] - r[1]]).collect())); let mut o: Option<(f32, P)> = None;
    for &a in &x { for &b in &y { let l = a.hypot(b); if o.is_some_and(|q| l >= q.0) { break; } if trong([a, b]) && ho([a, b]) { o = Some((l, [a, b])); break; } } } o.map(|q| q.1)
}
/// Hệ trục có gốc hoặc nét gần chỗ chạm nhất.
pub fn he_gan(g: &Geo, p: P) -> Option<u32> { let pos = g.eval(); let b = g.solid_at(&pos, p).and_then(|b| g.oxyz_of(b)); b.or_else(|| (0..g.n.len() as u32).rev().find(|&i| g.n[i as usize].k == K::Ax3 && g.n[i as usize].vis)) }

/// Vật chạm vào được. Đường thẳng luôn mang theo hai điểm của nó.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Vat { Diem(u32), Vt(u32), Dt(u32, u32, u32), Mp(u32), Cau(u32) }
impl Vat { pub fn nut(self) -> u32 { match self { Vat::Diem(i) | Vat::Vt(i) | Vat::Mp(i) | Vat::Cau(i) => i, Vat::Dt(_, _, i) => i } } }
/// Vật dưới bút: điểm trước, rồi vectơ, đường, viền mặt, cuối cùng là bên trong mặt phẳng hay mặt cầu. `diem`: chỉ tìm điểm, hoặc bỏ qua điểm. Chung đầu mút thì lấy vật có tên.
pub fn cham_vao(g: &Geo, ax: u32, p: P, rad: f32, diem: Option<bool>) -> Option<Vat> {
    let h = He::moi(g, ax, false); let mut best: Option<(f32, u32)> = None; for i in 0..g.n.len() { let n = &g.n[i]; if diem != Some(false) && n.vis && n.k.is_point() && h.mine(i) && h.s.at[i][0].is_finite() { let d = dist(h.len(h.s.at[i]), p); if d < rad && best.is_none_or(|b| d < b.0) { best = Some((d, i as u32)); } } } if let Some(b) = best { return Some(Vat::Diem(b.1)); }
    if diem == Some(true) { return None; } let mut best: Option<(f32, Vat)> = None;
    for i in 0..g.n.len() { let n = &g.n[i]; if !n.vis || !h.mine(i) || !matches!(n.k, K::Seg | K::Ln3 | K::Pl3c | K::Pl3p | K::Sph) { continue; } let d = h.vien(i as u32).iter().flat_map(|v| v.windows(2).map(|w| dist_seg(p, w[0], w[1])).collect::<Vec<_>>()).fold(1e9, f32::min);
        let (v, more) = match n.k { K::Seg if n.line == 2 => (Vat::Vt(i as u32), 0.0), K::Seg | K::Ln3 => (Vat::Dt(n.i[0], n.i[1], i as u32), 1.5), K::Sph => (Vat::Cau(i as u32), 3.0), _ => (Vat::Mp(i as u32), 3.0) }; let more = if n.name == 0 { more + rad * 0.3 } else { more }; if d < rad && best.is_none_or(|b| d + more < b.0) { best = Some((d + more, v)); } }
    if let Some(b) = best { return Some(b.1); } let q = [p[0] - h.o[0], p[1] - h.o[1]]; let (u, w) = h.ngang(); let (a, b) = (h.e.flat(u), h.e.flat(w)); let x = vadd(vadd([0.0; 3], u, q[0] * a[0] + q[1] * a[1]), w, q[0] * b[0] + q[1] * b[1]); let mut top: Option<(f32, Vat)> = None;
    for m in &h.mp { let e = vdot(m.n, h.to); if e.abs() < 0.05 { continue; } let t = (vdot(m.n, m.c) - vdot(m.n, x)) / e; let d = vsub(vadd(x, h.to, t), m.c); if vdot(d, m.u).abs() < m.a && vdot(d, m.v).abs() < m.b && top.is_none_or(|z| t > z.0) { top = Some((t, Vat::Mp(m.id))); } }
    for (i, c, r) in &h.cau { let d = vsub(x, *c); let b = vdot(d, h.to); let s = b * b - vdot(d, d) + r * r; if s > 0.0 { let t = -b + s.sqrt(); if top.is_none_or(|z| t > z.0) { top = Some((t, Vat::Cau(*i))); } } } top.map(|t| t.1)
}
/// Tọa độ nguyên trên mặt phẳng Oxy ngay dưới bút, rồi kéo dọc từ `a` tới `b` thành cao độ.
pub fn toa_do_cham(g: &Geo, ax: u32, a: P, b: P) -> D {
    let n = &g.n[ax as usize]; let u = n.f[0]; let e = g.eye(n.i[0]); let o = g.eval()[n.i[0] as usize]; let (i, j) = (e.flat([1.0, 0.0, 0.0]), e.flat([0.0, 1.0, 0.0])); let k = i[0] * j[1] - i[1] * j[0]; let d = [(a[0] - o[0]) / u, (a[1] - o[1]) / u]; if k.abs() < 0.03 { return [0.0; 3]; }
    let r = |x: f32| (x.round() + 0.0) as f64; [r((d[0] * j[1] - d[1] * j[0]) / k), r((i[0] * d[1] - i[1] * d[0]) / k), r((a[1] - b[1]) / u / e.up.cos().max(0.2))]
}
/// Điểm có tọa độ cho trước.
pub fn diem(g: &mut Geo, ax: u32, v: D, pen: Pen) -> u32 { let (b, u) = (g.n[ax as usize].i[0], g.n[ax as usize].f[0]); let q = px(v, u); g.push(K::P3, [b, q[2].to_bits(), 0, 0], [q[0], q[1]], pen) }
