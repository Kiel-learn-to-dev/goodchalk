//! Hình sống: mỗi điểm biết nó được dựng từ đâu, kéo một điểm thì phần phụ thuộc chạy theo.
//! Mọi nét đều dựng bằng `Pen` đang chọn, nên hình và chữ viết cùng một loại phấn, màu, cỡ.
use crate::*;
use crate::khong_gian::*;

pub type P = [f32; 2];
pub const NONE: u32 = u32::MAX;
const BAD: P = [f32::NAN, f32::NAN];

/// Kiểu nút. `i` là các nút cha (luôn đứng trước), `f` là số tự do.
#[derive(Clone, Copy, PartialEq, Debug)]
#[repr(u8)]
pub enum K {
    Free, Mid, Inter, Foot, Tan, Rot, Apex, Side, Sum, Par, OnSeg, OnCirc,
    Circum, Incenter, Centroid, Ortho, BisFoot,
    Seg, Circle, Right, Angle, Tick,
    /// Đồ thị. Axes: gốc, hai góc khung, i[3] là bước chia trục y; f là cỡ ô và bước chia trục x. Grid: điểm có tọa độ. Off: lệch một khoảng cố định.
    /// Half: đường biên qua hai điểm. Hatch: gạch bỏ một phía của đường biên. Coord: tên kèm tọa độ.
    Axes, Grid, Off, Half, Hatch, Coord,
    /// Quỹ tích của điểm 1 khi điểm 0 chạy hết đoạn hoặc đường tròn của nó.
    Locus,
    /// Hình không gian (khong_gian.rs). Base: góc nhìn của một khối. P3: điểm có ba tọa độ. Drop: chân đường vuông góc xuống mặt phẳng.
    /// Cut: thiết diện qua ba điểm. CutPt: chỗ thiết diện cắt một cạnh. Round: nón, trụ, cầu. Rim: điểm trên vành tròn.
    Base, P3, Drop, Cut, CutPt, Round, Rim,
    /// Đồ thị hàm số trên hệ trục i[0], công thức là `tx[i[1]]`. f[0]: 0 đường cong, 1 tiệm cận, 2 cực trị và đường gióng.
    Func,
    /// Tọa độ phẳng (oxy.rs), i[0] luôn là hệ trục. Loc: điểm suy ra từ đường khác. Conic: tròn, elip, hypebol, parabol. Oxy: hình vẽ thêm. Nhan: phương trình, tọa độ, số đo.
    Loc, Conic, Oxy, Nhan,
    /// Hệ tọa độ Oxyz (oxyz.rs). Ax3: hệ trục, f là đơn vị. Cross: đầu mút tích có hướng. Ln3: đường thẳng qua hai điểm. Pl3c: mặt phẳng theo hệ số.
    /// Pl3p: mặt phẳng qua ba điểm. Sph: mặt cầu. FootPl: hình chiếu lên mặt phẳng. MeetPl: đường cắt mặt. TwoPl: điểm trên giao tuyến.
    /// NearL: chân đường vuông góc chung. Ring: mặt cầu cắt mặt phẳng. Cbox: hộp tọa độ. Co3: tên kèm tọa độ. Nrm: đầu vectơ pháp tuyến. SphCut: đường cắt mặt cầu.
    Ax3 = 48, Cross, Ln3, Pl3c, Pl3p, Sph, FootPl, MeetPl, TwoPl, NearL, Ring, Cbox, Co3, Nrm, SphCut,
    /// Bd: biểu đồ, sơ đồ cây, Ven (bieudo.rs) và đường tròn lượng giác. Lg: một góc trên đường tròn lượng giác (lg.rs). Tp: diện tích, khối tròn xoay (tichphan.rs).
    Bd = 90, Lg, Tp,
    /// Phần tô màu (tomau.rs).
    To = 100, /// Hình Lý kéo được (ly.rs).
    Ly = 120,
}
pub const KS: [K; 61] = [K::Free, K::Mid, K::Inter, K::Foot, K::Tan, K::Rot, K::Apex, K::Side, K::Sum, K::Par, K::OnSeg, K::OnCirc, K::Circum, K::Incenter, K::Centroid, K::Ortho, K::BisFoot, K::Seg, K::Circle, K::Right, K::Angle, K::Tick, K::Axes, K::Grid, K::Off, K::Half, K::Hatch, K::Coord, K::Locus, K::Base, K::P3, K::Drop, K::Cut, K::CutPt, K::Round, K::Rim, K::Func, K::Loc, K::Conic, K::Oxy, K::Nhan,
    K::Ax3, K::Cross, K::Ln3, K::Pl3c, K::Pl3p, K::Sph, K::FootPl, K::MeetPl, K::TwoPl, K::NearL, K::Ring, K::Cbox, K::Co3, K::Nrm, K::SphCut, K::Bd, K::Lg, K::Tp, K::To, K::Ly];
impl K {
    /// Loại nút theo số ghi trong file bài.
    pub fn from_code(c: u8) -> Option<K> { KS.iter().copied().find(|k| *k as u8 == c) }
    fn arity(self) -> usize { match self { K::Free => 0, K::Grid | K::Off | K::Hatch | K::Base | K::P3 | K::Round | K::Rim => 1, K::Coord | K::Locus | K::Nhan => 2, K::Loc | K::Oxy => 4, K::Rot | K::Apex | K::Side | K::Mid | K::OnSeg | K::OnCirc | K::Seg | K::Circle | K::Tick => 2, K::Inter | K::Drop | K::Cut => 4, K::Ax3 | K::Pl3c | K::Func | K::Bd | K::Tp => 1, K::Lg | K::Sph | K::Cbox | K::Co3 => 2, K::Cross | K::Pl3p | K::MeetPl | K::NearL | K::SphCut => 4, _ => 3 } }
    pub fn is_point(self) -> bool { (self as u8) < K::Seg as u8 || matches!(self, K::Grid | K::Off | K::P3 | K::Drop | K::CutPt | K::Rim | K::Loc) || self.xyz() }
    /// Các nút của hệ tọa độ Oxyz.
    pub fn oxyz(self) -> bool { (K::Ax3 as u8..=K::SphCut as u8).contains(&(self as u8)) }
    /// Điểm dựng riêng cho Oxyz.
    fn xyz(self) -> bool { matches!(self, K::Cross | K::FootPl | K::MeetPl | K::TwoPl | K::NearL | K::Nrm | K::SphCut) }
    /// Điểm chạy vòng quanh một đường tròn.
    pub fn ring(self) -> bool { matches!(self, K::OnCirc | K::Rim) }
}

/// Nét bút dùng để vẽ: đúng cài đặt của ô bút lúc dựng hình.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pen { pub color: u8, pub base: f32, pub feel: Feel }

#[derive(Clone, Debug)]
pub struct Node { pub k: K, pub i: [u32; 4], pub f: [f32; 2], pub pen: Pen, pub line: u8, pub name: u8, pub item: u32, pub vis: bool }

impl Node { /// loại của vật dựng từ nút này
    pub fn loai(&self) -> u8 { if self.k == K::To { TO } else { self.pen.feel.kind } } }

#[derive(Clone, Debug, Default)]
pub struct Geo { pub n: Vec<Node>, /// công thức các hàm số
    pub tx: Vec<String> }

thread_local! { static AUTO: std::cell::Cell<bool> = const { std::cell::Cell::new(cfg!(test)) }; }
/// Có tự gắn A, B, C cho điểm mới hay không. Mặc định là không: người dạy tự đặt tên.
pub fn auto_name() -> bool { AUTO.with(|a| a.get()) }
pub fn set_auto_name(on: bool) { AUTO.with(|a| a.set(on)); }

/// Chỗ bút bắt vào: điểm có sẵn, hoặc điểm mới dựng theo hình.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Snap { At(u32), New(K, [u32; 4], [f32; 2]) }

pub(crate) fn sub(a: P, b: P) -> P { [a[0] - b[0], a[1] - b[1]] }
pub(crate) fn add(a: P, b: P, k: f32) -> P { [a[0] + b[0] * k, a[1] + b[1] * k] }
pub(crate) fn dot(a: P, b: P) -> f32 { a[0] * b[0] + a[1] * b[1] }
pub(crate) fn cross(a: P, b: P) -> f32 { a[0] * b[1] - a[1] * b[0] }
pub(crate) fn len(a: P) -> f32 { a[0].hypot(a[1]) }
pub(crate) fn norm(a: P) -> P { let l = len(a).max(1e-6); [a[0] / l, a[1] / l] }
pub(crate) fn perp(a: P) -> P { [a[1], -a[0]] }
pub fn dist(a: P, b: P) -> f32 { len(sub(a, b)) }
pub(crate) fn cross_pt(a: P, b: P, c: P, d: P) -> P { let (u, v) = (sub(b, a), sub(d, c)); let k = cross(u, v); if k.abs() < 1e-3 * len(u) * len(v) { BAD } else { add(a, u, cross(sub(c, a), v) / k) } }
fn foot(p: P, a: P, b: P) -> P { let u = sub(b, a); add(a, u, dot(sub(p, a), u) / dot(u, u).max(1e-6)) }
fn circum(a: P, b: P, c: P) -> P { let (m, n) = (add(a, sub(b, a), 0.5), add(a, sub(c, a), 0.5)); cross_pt(m, add(m, perp(sub(b, a)), 1.0), n, add(n, perp(sub(c, a)), 1.0)) }

impl Geo {
    /// Toạ độ mọi điểm; điểm không dựng được là NaN.
    pub fn eval(&self) -> Vec<P> { self.eval_to(self.n.len(), None) }
    pub fn space(&self) -> Space { let (_, at, base) = self.eval_all(self.n.len(), None); Space { at, base } }
    fn eval_to(&self, count: usize, at: Option<(u32, f32)>) -> Vec<P> { self.eval_all(count, at).0 }
    /// Tính `count` nút đầu; `at` thay tham số của một điểm đang chạy.
    fn eval_all(&self, count: usize, at: Option<(u32, f32)>) -> (Vec<P>, Vec<V>, Vec<u32>) {
        let mut o: Vec<P> = Vec::with_capacity(count); let solid = self.n[..count].iter().any(|n| n.k == K::Base); let (mut q3, mut ba): (Vec<V>, Vec<u32>) = (vec![], vec![]);
        for (me, n) in self.n[..count].iter().enumerate() {
            let p = |k: usize| o.get(n.i[k] as usize).copied().unwrap_or(BAD); let mut f = n.f; if let Some((k, t)) = at { if k as usize == me { f[0] = t; } }
            let v = match n.k {
                K::Free => f,
                K::Mid => add(p(0), sub(p(1), p(0)), 0.5),
                K::Inter => cross_pt(p(0), p(1), p(2), p(3)),
                K::Foot => foot(p(0), p(1), p(2)),
                // tiếp điểm từ điểm 2 tới đường tròn tâm 0 qua 1
                K::Tan => tangents(p(0), dist(p(0), p(1)), p(2)).map_or(BAD, |t| if f[0] > 0.0 { t.0 } else { t.1 }),
                K::Rot => { let v = sub(p(1), p(0)); let (s, c) = f[0].sin_cos(); add(p(0), [v[0] * c - v[1] * s, v[0] * s + v[1] * c], f[1]) }
                // đỉnh trên trung trực, cách đáy f lần độ dài đáy
                K::Apex => add(add(p(0), sub(p(1), p(0)), 0.5), perp(sub(p(1), p(0))), f[0]),
                // vuông góc với 0-1 tại 0
                K::Side => add(p(0), perp(sub(p(1), p(0))), f[0]),
                K::Sum => add(p(0), sub(p(1), p(2)), 1.0),
                K::Par => add(p(0), sub(p(2), p(1)), f[0]),
                K::OnSeg => add(p(0), sub(p(1), p(0)), f[0]),
                K::OnCirc => { let r = dist(p(0), p(1)); [p(0)[0] + r * f[0].cos(), p(0)[1] + r * f[0].sin()] }
                K::Circum => circum(p(0), p(1), p(2)),
                K::Centroid => [(p(0)[0] + p(1)[0] + p(2)[0]) / 3.0, (p(0)[1] + p(1)[1] + p(2)[1]) / 3.0],
                K::Ortho => { let o = circum(p(0), p(1), p(2)); [p(0)[0] + p(1)[0] + p(2)[0] - 2.0 * o[0], p(0)[1] + p(1)[1] + p(2)[1] - 2.0 * o[1]] }
                K::Incenter => { let (a, b, c) = (dist(p(1), p(2)), dist(p(0), p(2)), dist(p(0), p(1))); let s = (a + b + c).max(1e-6); [(a * p(0)[0] + b * p(1)[0] + c * p(2)[0]) / s, (a * p(0)[1] + b * p(1)[1] + c * p(2)[1]) / s] }
                // chân phân giác từ đỉnh 0 xuống cạnh 1-2
                K::BisFoot => { let (b, c) = (dist(p(0), p(1)), dist(p(0), p(2))); add(p(1), sub(p(2), p(1)), b / (b + c).max(1e-6)) }
                K::Off => add(p(0), f, 1.0),
                K::Grid => match self.n.get(n.i[0] as usize) { Some(a) if a.k == K::Axes => { let s = [a.f[1], f32::from_bits(a.i[3])]; [p(0)[0] + f[0] / s[0] * a.f[0], p(0)[1] - f[1] / s[1] * a.f[0]] } _ => BAD },
                K::Loc => crate::oxy::eval_loc(self, n, f[0], &o),
                K::Axes | K::Base | K::Bd | K::Lg => p(0),
                K::P3 | K::Drop | K::CutPt | K::Rim => BAD, k if k.xyz() => BAD,
                _ => [0.0, 0.0],
            };
            let v = if !solid { v } else { match if n.k.is_point() { point3(n, f, &q3, &ba, &self.n) } else { None } { Some((q, b)) => { let e = self.eye(b).flat(q); let c = o[b as usize]; q3.push(q); ba.push(b); [c[0] + e[0], c[1] + e[1]] } None => { q3.push([f32::NAN; 3]); ba.push(crate::oxyz::base_of(n, &ba, me as u32)); v } } };
            o.push(v);
        }
        if !solid { q3 = vec![[f32::NAN; 3]; count]; ba = vec![NONE; count]; }
        (o, q3, ba)
    }
    pub fn deps(n: &Node) -> &[u32] { &n.i[..n.k.arity()] }
    /// Các nút phải vẽ lại khi những nút đánh dấu thay đổi (cả nhãn của điểm kề).
    pub fn affected(&self, seed: &[u32]) -> Vec<bool> {
        let mut m = vec![false; self.n.len()]; for &s in seed { m[s as usize] = true; }
        for i in 0..self.n.len() { if Self::deps(&self.n[i]).iter().any(|&d| m[d as usize]) { m[i] = true; } if self.n[i].k == K::Ly && (self.n[i].i[1]..self.n[i].i[2]).any(|j| m[j as usize]) { m[i] = true; } if self.n[i].k == K::To && crate::tomau::phu(self, &self.n[i]).iter().any(|&j| m[j as usize]) { m[i] = true; } }
        for n in &self.n { if n.k == K::Seg && (m[n.i[0] as usize] || m[n.i[1] as usize]) { m[n.i[0] as usize] = true; m[n.i[1] as usize] = true; } }
        // đỉnh hay góc nhìn của khối đổi thì nét khuất của cả khối phải tính lại
        if self.has_space() { let s = self.space(); let mut hit: Vec<u32> = vec![]; for i in 0..self.n.len() { if m[i] { if self.n[i].k == K::Base { hit.push(i as u32); } else if self.n[i].line == TOP && s.base[i] != NONE { hit.push(s.base[i]); } } }
            if !hit.is_empty() { for i in 0..self.n.len() { let b = if s.base[i] != NONE { s.base[i] } else if self.n[i].k.is_point() { NONE } else { owner(&self.n[i], &s.base) }; if hit.contains(&b) || Self::deps(&self.n[i]).iter().any(|&d| m[d as usize]) { m[i] = true; } } } self.lan_oxyz(&mut m); }
        self.lan_lg(&mut m);
        // hình trên hệ trục đổi thì các nhãn tìm lại chỗ trống
        if self.n.iter().any(|n| n.k == K::Nhan) { for i in 0..self.n.len() { if self.n[i].k == K::Nhan && !m[i] { let a = self.n[i].i[0]; m[i] = (0..self.n.len()).any(|j| m[j] && (self.axes_of(j as u32) == a || self.n[j].k == K::Seg)); } } }
        // đường nào đổi thì các vùng gạch sau nó trên cùng hệ trục phải tính lại
        for i in 0..self.n.len() { if m[i] && matches!(self.n[i].k, K::Half | K::Hatch) { let a = self.axes_of(i as u32); for j in i + 1..self.n.len() { if self.n[j].k == K::Hatch && self.axes_of(j as u32) == a { m[j] = true; } } } }
        for i in 0..self.n.len() { if self.n[i].k == K::Coord && m[self.n[i].i[1] as usize] { m[i] = true; let a = self.n[i].i[0]; for j in 0..self.n.len() { if self.n[j].k == K::Hatch && self.axes_of(j as u32) == a { m[j] = true; } } } }
        m
    }
    /// Thêm bớt một góc thì tên và bảng giá trị của các góc khác trên cùng đường tròn xếp lại.
    fn lan_lg(&self, m: &mut [bool]) { for i in 0..self.n.len() { if m[i] && self.n[i].k == K::Lg { let v = self.n[i].i[0]; for j in 0..self.n.len() { if self.n[j].k == K::Lg && self.n[j].i[0] == v { m[j] = true; } } } } }
    /// Các điểm tự do mà nút này phụ thuộc vào.
    pub fn roots(&self, id: u32) -> Vec<u32> {
        let mut m = vec![false; id as usize + 1]; m[id as usize] = true; let mut o = vec![];
        for i in (0..=id as usize).rev() { if m[i] { if self.n[i].k == K::Free { o.push(i as u32); } for &d in Self::deps(&self.n[i]) { m[d as usize] = true; } for d in crate::tomau::phu(self, &self.n[i]) { m[d as usize] = true; } } }
        o
    }
    pub fn push(&mut self, k: K, i: [u32; 4], f: [f32; 2], pen: Pen) -> u32 {
        // hai điểm dựng giống hệt nhau thì dùng chung
        if k != K::Free { if let Some(q) = self.n.iter().position(|n| n.k == k && n.f == f && n.i[..k.arity()] == i[..k.arity()] && (!matches!(k, K::P3 | K::Round | K::Func | K::Conic | K::Nhan | K::Bd | K::Lg | K::Tp | K::To) || n.i == i)) { if !self.n[q].vis { self.n[q].vis = true; self.n[q].pen = pen; self.n[q].item = NONE; } return q as u32; } }
        let dot = Pen { feel: Feel { direction: false, ..pen.feel }, ..pen };
        self.n.push(Node { k, i, f, pen: dot, line: 0, name: 0, item: NONE, vis: true }); self.n.len() as u32 - 1
    }
    /// Đỉnh của một đoạn: nét của đoạn đã cho thấy chỗ đó, không cần thêm chấm.
    /// Phía trống quanh một điểm: giữa khe rộng nhất giữa các cạnh, phía ngoài đường tròn.
    pub(crate) fn phia_trong(&self, id: u32, pos: &[P]) -> P {
        let me = pos[id as usize];
        // nhãn nằm phía ít cạnh nhất
        let mut d = [0.0f32; 2];
        for s in self.n.iter().filter(|s| s.k == K::Seg && s.vis) { for (x, y) in [(0, 1), (1, 0)] { if s.i[x] == id { let u = norm(sub(pos[s.i[y] as usize], me)); if u[0].is_finite() { d = add(d, u, -1.0); } } } }
        // từ hai cạnh trở lên: đặt nhãn vào giữa khe rộng nhất giữa các cạnh
        let mut t: Vec<f32> = vec![]; let mut ray = |q: P| { if dist(q, me) > 1.0 { t.push((q[1] - me[1]).atan2(q[0] - me[0])); } };
        for s in self.n.iter().filter(|s| s.vis) { if s.k == K::Seg { let (a, b) = (pos[s.i[0] as usize], pos[s.i[1] as usize]); if a[0].is_finite() && b[0].is_finite() && dist_seg(me, a, b) < 1.0 { ray(a); ray(b); } } else if s.k == K::Cut && s.i[1..].contains(&id) { for j in &s.i[1..] { ray(pos[*j as usize]); } } }
        if t.len() > 1 { t.sort_by(f32::total_cmp); let tau = std::f32::consts::TAU; let (mut g, mut at) = (0.0, 0.0); for k in 0..t.len() { let w = if k + 1 < t.len() { t[k + 1] - t[k] } else { t[0] + tau - t[k] }; if w > g + 0.02 { g = w; at = t[k] + w / 2.0; } } d = [at.cos(), at.sin()]; }
        for s in self.n.iter().filter(|s| s.k == K::Circle && s.vis) { let o = pos[s.i[0] as usize]; if s.i[0] != id && (dist(o, me) - dist(o, pos[s.i[1] as usize])).abs() < 1.0 { d = add(d, norm(sub(me, o)), 0.9); } }
        d
    }
    pub(crate) fn tip(&self, id: u32) -> bool { self.n.iter().any(|n| n.k == K::Seg && n.i[..2].contains(&id)) }
    pub fn free_name(&self) -> u8 { (b'A'..=b'Z').find(|c| *c != b'O' && *c != b'I' && !self.n.iter().any(|n| n.vis && n.name == *c)).unwrap_or(0) }
    pub fn name(&mut self, id: u32, want: u8) {
        if self.n[id as usize].name != 0 || !auto_name() { return; }
        let c = if want != 0 && !self.n.iter().any(|n| n.vis && n.name == want) { want } else { self.free_name() }; self.n[id as usize].name = c;
    }
    pub fn point(&mut self, s: Snap, pen: Pen, name: bool) -> u32 {
        let id = match s { Snap::At(i) => i, Snap::New(k, i, f) => self.push(k, i, f, pen) };
        if name { self.name(id, 0); } id
    }
    pub fn seg(&mut self, a: u32, b: u32, line: u8, pen: Pen) -> u32 { let s = self.push(K::Seg, [a, b, 0, 0], [0.0; 2], pen); self.n[s as usize].line = line; s }

    /// Tìm chỗ bắt điểm: đỉnh, rồi giao điểm, trung điểm, rồi trên đoạn hoặc đường tròn.
    pub fn snap(&self, pos: &[P], p: P, rad: f32) -> Snap {
        let vis = |i: usize| self.n[i].vis;
        let near = (0..self.n.len()).filter(|&i| self.n[i].k.is_point() && vis(i)).map(|i| (dist(pos[i], p), i)).filter(|d| d.0 < rad).min_by(|a, b| a.0.total_cmp(&b.0));
        if let Some((_, i)) = near { return Snap::At(i as u32); }
        let segs: Vec<[u32; 2]> = self.n.iter().filter(|n| n.k == K::Seg && n.vis).map(|n| [n.i[0], n.i[1]]).filter(|s| dist_seg(p, pos[s[0] as usize], pos[s[1] as usize]) < rad).collect();
        let segs: Vec<[u32; 2]> = segs.into_iter().chain(self.n.iter().filter(|n| n.k == K::Half && n.vis).map(|n| [n.i[1], n.i[2]]).filter(|s| { let (a, b) = (pos[s[0] as usize], pos[s[1] as usize]); dist(foot(p, a, b), p) < rad })).collect();
        let at = |s: &[u32; 2]| (pos[s[0] as usize], pos[s[1] as usize]);
        for (x, a) in segs.iter().enumerate() { for b in &segs[x + 1..] {
            let ((a0, a1), (b0, b1)) = (at(a), at(b)); if dist(cross_pt(a0, a1, b0, b1), p) < rad && self.meets(a, b) { return Snap::New(K::Inter, [a[0], a[1], b[0], b[1]], [0.0; 2]); }
        } }
        let segs: Vec<[u32; 2]> = segs.into_iter().filter(|s| self.linked(s[0], s[1])).collect();
        for s in &segs { let (a, b) = at(s); if dist(add(a, sub(b, a), 0.5), p) < rad { return Snap::New(K::Mid, [s[0], s[1], 0, 0], [0.0; 2]); } }
        if let Some(s) = segs.first() { let (a, b) = at(s); let u = sub(b, a); return Snap::New(K::OnSeg, [s[0], s[1], 0, 0], [(dot(sub(p, a), u) / dot(u, u).max(1e-6)).clamp(0.0, 1.0), 0.0]); }
        if let Some(a) = self.axes_at(pos, p) { let v = self.tick(a, p, pos); let q = self.at_value(a, v, pos); if dist(q, p) < rad { return Snap::New(K::Grid, [a, 0, 0, 0], v); } }
        if let Some(s) = self.rim_at(pos, p, rad) { return s; }
        if let Some(c) = self.circle_at(pos, p, rad) { let n = &self.n[c as usize]; let o = pos[n.i[0] as usize]; return Snap::New(K::OnCirc, [n.i[0], n.i[1], 0, 0], [(p[1] - o[1]).atan2(p[0] - o[0]), 0.0]); }
        Snap::New(K::Free, [0; 4], p)
    }
    /// Hai đoạn có cắt nhau thật không. Trong không gian, hai đường chéo nhau chỉ có vẻ cắt trên hình.
    fn meets(&self, a: &[u32; 2], b: &[u32; 2]) -> bool { if !self.has_space() { return true; } let mut g = self.clone(); let q = g.push(K::Inter, [a[0], a[1], b[0], b[1]], [0.0; 2], self.n[0].pen); g.eval()[q as usize][0].is_finite() }
    pub fn snap_pos(&self, pos: &[P], s: Snap) -> P {
        match s { Snap::At(i) => pos[i as usize], Snap::New(K::Free, _, f) => f, Snap::New(k, i, f) => { let mut g = self.clone(); let q = g.push(k, i, f, Pen { color: 0, base: 1.0, feel: Feel { contrast: 0.0, direction: false, kind: 0 } }); g.eval()[q as usize] } }
    }
    pub fn circle_at(&self, pos: &[P], p: P, rad: f32) -> Option<u32> {
        self.n.iter().enumerate().filter(|(_, n)| n.k == K::Circle && n.vis).map(|(i, n)| { let o = pos[n.i[0] as usize]; ((dist(o, p) - dist(o, pos[n.i[1] as usize])).abs(), i) }).filter(|d| d.0 < rad).min_by(|a, b| a.0.total_cmp(&b.0)).map(|d| d.1 as u32)
    }
    /// Đường tròn chạm vào viền hoặc vào bên trong.
    pub fn circle_in(&self, pos: &[P], p: P, rad: f32) -> Option<u32> {
        self.circle_at(pos, p, rad).or_else(|| self.n.iter().enumerate().filter(|(_, n)| n.k == K::Circle && n.vis).map(|(i, n)| { let o = pos[n.i[0] as usize]; (dist(o, pos[n.i[1] as usize]), dist(o, p), i) }).filter(|d| d.1 < d.0).min_by(|a, b| a.0.total_cmp(&b.0)).map(|d| d.2 as u32))
    }
    pub fn seg_at(&self, pos: &[P], p: P, rad: f32) -> Option<u32> {
        self.n.iter().enumerate().filter(|(_, n)| n.k == K::Seg && n.vis).map(|(i, n)| (dist_seg(p, pos[n.i[0] as usize], pos[n.i[1] as usize]), i)).filter(|d| d.0 < rad).min_by(|a, b| a.0.total_cmp(&b.0)).map(|d| d.1 as u32)
    }
    fn linked(&self, a: u32, b: u32) -> bool { self.n.iter().any(|n| n.k == K::Seg && n.vis && ((n.i[0], n.i[1]) == (a, b) || (n.i[1], n.i[0]) == (a, b))) }
    /// Tam giác nhỏ nhất chứa chỗ chạm, đỉnh gần chỗ chạm nhất đứng đầu.
    pub fn triangle_at(&self, pos: &[P], p: P) -> Option<[u32; 3]> {
        let mut pts: Vec<u32> = self.n.iter().filter(|n| n.k == K::Seg && n.vis).flat_map(|n| [n.i[0], n.i[1]]).collect(); pts.sort_unstable(); pts.dedup();
        let mut best: Option<(f32, [u32; 3])> = None;
        for x in 0..pts.len() { for y in x + 1..pts.len() { if !self.linked(pts[x], pts[y]) { continue; } for z in y + 1..pts.len() {
            if !self.linked(pts[x], pts[z]) || !self.linked(pts[y], pts[z]) { continue; }
            let t = [pts[x], pts[y], pts[z]]; let (a, b, c) = (pos[t[0] as usize], pos[t[1] as usize], pos[t[2] as usize]);
            let area = cross(sub(b, a), sub(c, a)); if area.abs() < 1.0 { continue; }
            // nới ra ngoài một chút để chạm đúng đỉnh vẫn nhận
            let g = [(a[0] + b[0] + c[0]) / 3.0, (a[1] + b[1] + c[1]) / 3.0]; let q = add(g, sub(p, g), 0.8);
            let s = [cross(sub(b, a), sub(q, a)), cross(sub(c, b), sub(q, b)), cross(sub(a, c), sub(q, c))];
            if s.iter().all(|v| v * area >= 0.0) && best.map_or(true, |q| area.abs() < q.0) { best = Some((area.abs(), t)); }
        } } }
        best.map(|(_, mut t)| { t.sort_by(|a, b| dist(pos[*a as usize], p).total_cmp(&dist(pos[*b as usize], p))); t })
    }
    /// Góc chứa chỗ chạm: đỉnh gần nhất cùng hai cạnh kề hai bên.
    pub fn angle_at(&self, pos: &[P], p: P, rad: f32) -> Option<[u32; 3]> {
        let mut c: Vec<(f32, u32)> = (0..self.n.len()).filter(|&i| self.n[i].k.is_point()).map(|i| (dist(pos[i], p), i as u32)).filter(|d| d.0 < rad).collect(); c.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (_, v) in c {
            let o = pos[v as usize]; let a0 = (p[1] - o[1]).atan2(p[0] - o[0]);
            let mut r: Vec<(f32, u32)> = vec![];
            for n in self.n.iter().filter(|n| n.k == K::Seg && n.vis) {
                let ends: &[u32] = if n.i[0] == v { &n.i[1..2] } else if n.i[1] == v { &n.i[0..1] } else if dist_seg(o, pos[n.i[0] as usize], pos[n.i[1] as usize]) < 0.5 { &n.i[0..2] } else { &[] };
                for &e in ends { let q = pos[e as usize]; r.push((((q[1] - o[1]).atan2(q[0] - o[0]) - a0).rem_euclid(std::f32::consts::TAU), e)); }
            }
            if r.len() < 2 { continue; }
            r.sort_by(|a, b| a.0.total_cmp(&b.0)); let (f, l) = (r[0], r[r.len() - 1]);
            if f.0 + std::f32::consts::TAU - l.0 < std::f32::consts::PI - 0.01 { return Some([l.1, v, f.1]); }
        }
        None
    }
    /// Kéo một điểm. Điểm dựng theo hình thì trượt đúng trong phạm vi của nó. Trả về các nút gốc đã đổi.
    pub fn drag(&mut self, id: u32, to: P, delta: P) -> Vec<u32> {
        let pos = self.eval(); if let Some(v) = self.keo_khoi(id, to, delta, &pos) { return v; }
        let n = self.n[id as usize].clone(); let p = |k: usize| pos[n.i[k] as usize]; let xyz = n.k == K::P3 && self.oxyz_of(n.i[0]).is_some(); let m = &mut self.n[id as usize].f;
        match n.k {
            K::Free => *m = to,
            K::P3 if xyz => { self.drag_oxyz(id, delta); }
            K::P3 if n.i[2] == 0 => { self.drag3(id, delta); }
            K::Base => { let b = self.space().base; let v: Vec<usize> = (0..self.n.len()).filter(|&i| self.n[i].k == K::Seg && self.n[i].f[0] != 0.0 && owner(&self.n[i], &b) == id).collect(); for i in v { self.n[i].f[0] = 0.0; } let m = &mut self.n[id as usize].f; m[0] = n.f[0] + delta[0] * 0.007; m[1] = (n.f[1] + delta[1] * 0.005).clamp(0.04, 1.5708); }
            K::Rim => { if let Some(Snap::New(_, _, f)) = self.rim_at(&pos, to, 1e6) { self.n[id as usize].f = f; } }
            K::Grid => { let v = self.tick(n.i[0], to, &pos); self.n[id as usize].f = v; }
            K::Loc => { if let Some(t) = crate::oxy::keo_loc(self, id, to, &pos) { self.n[id as usize].f[0] = t; } }
            K::Nhan => { m[0] += delta[0]; m[1] += delta[1]; let k = crate::oxy::ghim(self, id, &pos); self.n[id as usize].i[3] = k; }
            K::Off => if n.vis || !crate::ly::keo(self, id, delta) { let m = &mut self.n[id as usize].f; m[0] += delta[0]; m[1] += delta[1]; },
            K::Apex => { let u = perp(sub(p(1), p(0))); m[0] = dot(sub(to, add(p(0), sub(p(1), p(0)), 0.5)), u) / dot(u, u).max(1e-6); }
            K::Side => { let u = perp(sub(p(1), p(0))); m[0] = dot(sub(to, p(0)), u) / dot(u, u).max(1e-6); }
            K::Par => { let u = sub(p(2), p(1)); m[0] = dot(sub(to, p(0)), u) / dot(u, u).max(1e-6); }
            K::OnSeg => { let u = sub(p(1), p(0)); m[0] = (dot(sub(to, p(0)), u) / dot(u, u).max(1e-6)).clamp(0.0, 1.0); }
            K::OnCirc => m[0] = (to[1] - p(0)[1]).atan2(to[0] - p(0)[0]),
            K::Lg => return vec![crate::lg::keo(self, id, to)],
            K::Tp => crate::tichphan::keo(self, id, to, delta, &pos),
            _ => { let r = self.roots(id); for &i in &r { let f = &mut self.n[i as usize].f; f[0] += delta[0]; f[1] += delta[1]; } return r; }
        }
        vec![id]
    }

    // ---- quỹ tích ----
    /// Điểm chạy được trên đoạn hoặc đường tròn mà `id` phụ thuộc vào, gần `id` nhất.
    pub fn driver(&self, id: u32) -> Option<u32> {
        let mut m = vec![false; id as usize + 1]; m[id as usize] = true;
        for i in (0..=id as usize).rev() { if m[i] { if i != id as usize && matches!(self.n[i].k, K::OnSeg | K::OnCirc | K::Rim) { return Some(i as u32); } for &d in Self::deps(&self.n[i]) { m[d as usize] = true; } } } None
    }
    /// Các nhánh của đường quỹ tích. Chỗ điểm không dựng được hay nhảy xa thì ngắt nhánh.
    fn locus(&self, drv: u32, id: u32) -> Vec<Vec<P>> {
        let circ = self.n[drv as usize].k.ring(); let n = 240; let at = |t: f32| self.eval_to(id as usize + 1, Some((drv, if circ { t * std::f32::consts::TAU } else { t })))[id as usize];
        let p: Vec<P> = (0..=n).map(|i| at(i as f32 / n as f32)).collect(); let mut step: Vec<f32> = p.windows(2).map(|w| dist(w[0], w[1])).filter(|d| d.is_finite()).collect(); if step.is_empty() { return vec![]; } step.sort_by(|a, b| a.total_cmp(b)); let far = (step[step.len() / 2] * 12.0).max(60.0);
        let mut o: Vec<Vec<P>> = vec![vec![]]; let ok = |q: P| q[0].is_finite() && q[1].is_finite() && q[0].abs() < 8000.0 && q[1].abs() < 60000.0;
        for (i, q) in p.iter().enumerate() {
            if !ok(*q) { if !o.last().unwrap().is_empty() { o.push(vec![]); } continue; }
            if let Some(l) = o.last().unwrap().last().copied() { let d = dist(l, *q); if d < 0.4 { continue; } if d > far { o.push(vec![]); }
                // chỗ đi nhanh thì chia nhỏ thêm cho cong mượt
                else if d > 14.0 { let k = (d / 7.0).ceil().min(12.0) as i32; let t0 = (i as f32 - 1.0) / n as f32; for j in 1..k { let r = at(t0 + j as f32 / k as f32 / n as f32); if ok(r) { o.last_mut().unwrap().push(r); } } } }
            o.last_mut().unwrap().push(*q);
        }
        o.retain(|v| v.len() > 2); o
    }

    // ---- đồ thị ----
    pub fn axes_of(&self, id: u32) -> u32 { let n = &self.n[id as usize]; match n.k { K::Axes => id, K::Half | K::Grid | K::Coord | K::Func | K::Loc | K::Conic | K::Oxy | K::Nhan | K::Tp => n.i[0], K::Hatch => self.n[n.i[0] as usize].i[0], _ => NONE } }
    pub fn steps(&self, ax: u32) -> P { let n = &self.n[ax as usize]; [n.f[1], f32::from_bits(n.i[3])] }
    /// Khung hệ trục: trái, trên, phải, dưới.
    pub fn frame(&self, ax: u32, pos: &[P]) -> [f32; 4] { let n = &self.n[ax as usize]; let (a, b) = (pos[n.i[1] as usize], pos[n.i[2] as usize]); [a[0].min(b[0]), a[1].min(b[1]), a[0].max(b[0]), a[1].max(b[1])] }
    /// Hệ trục có khung chứa điểm; chồng nhau thì lấy cái vẽ sau.
    pub fn axes_at(&self, pos: &[P], p: P) -> Option<u32> { (0..self.n.len()).rev().find(|&i| self.n[i].k == K::Axes && self.n[i].vis && { let f = self.frame(i as u32, pos); p[0] > f[0] && p[0] < f[2] && p[1] > f[1] && p[1] < f[3] }).map(|i| i as u32) }
    pub fn value(&self, ax: u32, p: P, pos: &[P]) -> P { let o = pos[ax as usize]; let u = self.n[ax as usize].f[0]; let s = self.steps(ax); [(p[0] - o[0]) / u * s[0], (o[1] - p[1]) / u * s[1]] }
    pub fn at_value(&self, ax: u32, v: P, pos: &[P]) -> P { let o = pos[ax as usize]; let u = self.n[ax as usize].f[0]; let s = self.steps(ax); [o[0] + v[0] / s[0] * u, o[1] - v[1] / s[1] * u] }
    /// Đặt lại hệ trục: gốc O, hai góc khung (đơn vị bảng), cỡ một vạch và bước chia. Mọi thứ dựng trên hệ trục chạy theo.
    pub fn set_axes(&mut self, ax: u32, o: P, f: [f32; 4], unit: f32, step: P) -> Vec<bool> {
        let i = self.n[ax as usize].i; let old = self.eval()[ax as usize]; if self.n[i[0] as usize].k == K::Free { self.n[i[0] as usize].f = o; } else { self.drag(i[0], o, sub(o, old)); } let o = self.eval()[i[0] as usize];
        self.n[i[1] as usize].f = [f[0] - o[0], f[1] - o[1]]; self.n[i[2] as usize].f = [f[2] - o[0], f[3] - o[1]]; let n = &mut self.n[ax as usize]; n.f = [unit, step[0]]; n.i[3] = step[1].to_bits(); let mut s = self.roots(i[0]); s.extend([i[0], i[1], i[2], ax]); self.affected(&s)
    }
    /// Thêm đồ thị một hàm số vào hệ trục, gồm tối đa ba phần tẩy riêng được.
    pub fn func(&mut self, ax: u32, t: &str, line: u8, pen: Pen) -> Option<Vec<u32>> {
        let q = dothi::nho(t)?; let k = self.tx.iter().position(|q| q == t).unwrap_or_else(|| { self.tx.push(t.into()); self.tx.len() - 1 }) as u32; let mut o = vec![];
        for (f, has) in [(0, true), (1, !q.1.dung.is_empty() || !q.1.xien.is_empty()), (2, q.1.moc.iter().any(|m| m.1 != dothi::Moc::Ho))] { if has { let id = self.push(K::Func, [ax, k, 0, 0], [f as f32, 0.0], pen); self.n[id as usize].line = line; o.push(id); } } Some(o)
    }
    /// Tọa độ tròn gần nhất: ưu tiên vạch nguyên, xa vạch thì lấy nửa ô.
    pub fn tick(&self, ax: u32, p: P, pos: &[P]) -> P { let v = self.value(ax, p, pos); let s = self.steps(ax); let r = |x: f32| if (x - x.round()).abs() < 0.32 { x.round() } else { (x * 2.0).round() / 2.0 }; [r(v[0] / s[0]) * s[0], r(v[1] / s[1]) * s[1]] }
    fn wrong(&self, hatch: u32, p: P, pos: &[P]) -> bool { let n = &self.n[hatch as usize]; let l = &self.n[n.i[0] as usize]; let (a, b) = (pos[l.i[1] as usize], pos[l.i[2] as usize]); cross(sub(b, a), sub(p, a)) * n.f[0] > 0.0 }
    fn cut_by(&self, hatch: u32, keep: bool, v: Vec<P>, pos: &[P]) -> Vec<P> { let n = &self.n[hatch as usize]; let l = &self.n[n.i[0] as usize]; let (a, b) = (pos[l.i[1] as usize], pos[l.i[2] as usize]); let s = if keep { -n.f[0].signum() } else { n.f[0].signum() }; clip_poly(&v, a, sub(b, a), s) }
    /// Vùng mà nét gạch này phải phủ: phía loại của nó, trừ những vùng các đường trước đã gạch.
    fn struck(&self, id: u32, pos: &[P]) -> Vec<P> {
        let ax = self.axes_of(id); let mut v = rect_poly(self.frame(ax, pos)); let n = &self.n[id as usize]; let l = &self.n[n.i[0] as usize]; let (a, b) = (pos[l.i[1] as usize], pos[l.i[2] as usize]); if dist(a, b) < 0.5 { return vec![]; }
        for j in 0..id { let m = &self.n[j as usize]; if m.k == K::Hatch && m.vis && self.axes_of(j) == ax && m.f[1] == 0.0 { v = self.cut_by(j, true, v, pos); } } v = self.cut_by(id, false, v, pos);
        if n.f[1] > 0.0 { let q = perp(norm(sub(b, a))); let c = add(a, q, -n.f[0].signum() * 44.0); v = clip_poly(&v, c, sub(b, a), -n.f[0].signum()); } v
    }
    /// Chỗ đặt nhãn tọa độ: góc trên trái, chữ, bề rộng, chiều cao. Ưu tiên góc nằm trong miền còn sạch.
    fn coord_box(&self, id: u32, pos: &[P]) -> (P, String, f32, f32) {
        let n = &self.n[id as usize]; let a = n.i[0]; let q = pos[n.i[1] as usize]; let v = self.value(a, q, pos); let name = self.n[n.i[1] as usize].name; let s = format!("{}({}; {})", if name != 0 { (name as char).to_string() } else { String::new() }, fmt(v[0]), fmt(v[1])); let h = 24.0; let l = width(&s) * h;
        let at = [[14.0, -h - 12.0], [-l - 14.0, -h - 12.0], [14.0, 14.0], [-l - 14.0, 14.0]]; let clean = |c: P| self.n.iter().enumerate().filter(|(_, m)| m.k == K::Hatch && m.vis && self.axes_of(m.i[0]) == a).all(|(i, _)| [[0.0, 0.0], [l, 0.0], [0.0, h], [l, h]].iter().all(|e| !self.wrong(i as u32, add(add(q, c, 1.0), *e, 1.0), pos)));
        let old: Vec<[f32; 4]> = (0..id).filter(|&i| { let m = &self.n[i as usize]; m.k == K::Coord && m.vis && m.i[0] == a && pos[m.i[1] as usize][0].is_finite() }).map(|i| { let (c, _, l, h) = self.coord_box(i, pos); [c[0], c[1], c[0] + l, c[1] + h] }).collect();
        let free = |c: P| { let q = add(q, c, 1.0); old.iter().all(|r| q[0] > r[2] + 12.0 || q[0] + l < r[0] - 12.0 || q[1] > r[3] + 4.0 || q[1] + h < r[1] - 4.0) }; let c = at.iter().copied().find(|c| clean(*c) && free(*c)).or_else(|| at.iter().copied().find(|c| free(*c))).unwrap_or(at[0]); (add(q, c, 1.0), s, l, h)
    }
    /// Phần còn sạch của hệ trục: miền nghiệm.
    pub fn region(&self, ax: u32, pos: &[P]) -> Vec<P> { let mut v = rect_poly(self.frame(ax, pos)); for j in 0..self.n.len() { let m = &self.n[j]; if m.k == K::Hatch && m.vis && self.axes_of(j as u32) == ax { v = self.cut_by(j as u32, true, v, pos); } } v }
    /// Xóa đường biên thì nét gạch của nó đi theo, xóa hệ trục thì mọi thứ trên đó đi theo.
    pub fn orphan(&mut self) { for i in 0..self.n.len() { let (k, a) = (self.n[i].k, self.n[i].i); let dead = match k { K::Hatch => !self.n[a[0] as usize].vis, K::Half => !self.n[a[0] as usize].vis, K::Coord => !self.n[a[1] as usize].vis || !self.n[a[0] as usize].vis, K::Grid | K::CutPt | K::Func => !self.n[a[0] as usize].vis, K::Loc | K::Conic | K::Oxy | K::Nhan => crate::oxy::mat(self, &self.n[i]), K::Lg | K::Tp | K::Bd => crate::bieudo::mat(self, i), K::To => crate::tomau::mat(self, i), _ => false }; if dead { self.n[i].vis = false; } }
        // đỉnh không tên của những đoạn đã xóa hết thì đi theo đoạn, kẻo bút bắt vào chỗ trống
        for i in (0..self.n.len()).rev() { if !self.n[i].k.is_point() || !self.n[i].vis || self.n[i].name != 0 || !self.tip(i as u32) { continue; } if !self.n.iter().any(|n| n.vis && Self::deps(n).contains(&(i as u32))) { self.n[i].vis = false; } } }
    /// Các nút cần dựng lại sau khi vài nét gạch biến mất.
    pub fn rehatch(&self, old: &Geo) -> Vec<bool> {
        let mut d = vec![false; self.n.len()]; let gone = |i: usize| old.n[i].vis && !self.n[i].vis;
        for i in 0..self.n.len() { if !gone(i) { continue; } if self.n[i].item != NONE { d[i] = true; } if self.n[i].k == K::Hatch { let a = self.axes_of(i as u32); for j in i + 1..self.n.len() { if self.n[j].k == K::Hatch && self.n[j].vis && self.axes_of(j as u32) == a { d[j] = true; } } } } if self.n.iter().any(|n| n.k.oxyz()) { for i in 0..d.len() { if gone(i) { d[i] = true; } } self.lan_oxyz(&mut d); } for i in 0..d.len() { if gone(i) && self.n[i].k == K::Lg { d[i] = true; } } self.lan_lg(&mut d); d
    }
    /// Nét gạch nào đổi thì các nét gạch sau nó trên cùng hệ trục cũng phải dựng lại.
    pub fn spread(&self, old: &Geo, d: &mut [bool]) {
        for (i, n) in self.n.iter().enumerate() { if n.k == K::Ly && (n.i[0]..=n.i[2]).any(|j| d.get(j as usize) == Some(&true)) { d[i] = true; } }
        if self.n.iter().any(|n| n.k.oxyz()) { for i in 0..self.n.len() { if old.n.get(i).is_none_or(|o| o.vis != self.n[i].vis) { d[i] = true; } } self.lan_oxyz(d); }
        for i in 0..self.n.len() { if self.n[i].k == K::Lg && old.n.get(i).is_none_or(|o| o.vis != self.n[i].vis) { d[i] = true; } } self.lan_lg(d);
        // hình trên hệ trục thêm bớt thì nhãn tìm lại chỗ trống
        for i in 0..self.n.len() { if self.n[i].k == K::Nhan && !d[i] { let a = self.n[i].i[0]; d[i] = (0..self.n.len()).any(|j| (d[j] || old.n.get(j).is_none_or(|o| o.vis != self.n[j].vis)) && (self.axes_of(j as u32) == a || self.n[j].k == K::Seg)); } }
        for i in 0..self.n.len() { if self.n[i].k == K::Coord && (d[i] || old.n.get(i).map_or(self.n[i].vis, |o| o.vis != self.n[i].vis)) { for j in 0..self.n.len() { if self.n[j].k == K::Hatch && self.n[i].i[0] == self.axes_of(j as u32) { d[j] = true; } } } }
        for i in 0..self.n.len() { if self.n[i].k != K::Hatch || !(d[i] || old.n.get(i).is_some_and(|o| o.vis != self.n[i].vis)) { continue; } let a = self.axes_of(i as u32); for j in i + 1..self.n.len() { if self.n[j].k == K::Hatch && self.axes_of(j as u32) == a { d[j] = true; } } }
    }
    pub fn scale(&mut self, d: &[bool], k: f32) { for (n, d) in self.n.iter_mut().zip(d) { if *d { match n.k { K::Axes | K::Bd => n.f[0] *= k, K::Ax3 => n.f[0] *= k, K::Ly => n.f[1] *= k, K::To if crate::tomau::la_goc(n) || n.i[0] == n.i[1] => { n.f[0] *= k; if !crate::tomau::la_goc(n) { n.f[1] *= k; } } K::Off | K::Round | K::P3 => { n.f[0] *= k; n.f[1] *= k; if n.k == K::P3 { n.i[1] = (f32::from_bits(n.i[1]) * k).to_bits(); } } _ => {} } } } }
    /// Điểm có tọa độ tròn ngay dưới bút, để kẻ đường biên.
    pub fn grid_snap(&self, pos: &[P], p: P) -> Option<Snap> { let a = self.axes_at(pos, p)?; Some(Snap::New(K::Grid, [a, 0, 0, 0], self.tick(a, p, pos))) }
    /// Phía nào của đường biên: 1 hay -1.
    pub fn side_of(&self, half: u32, p: P, pos: &[P]) -> f32 { let n = &self.n[half as usize]; let (a, b) = (pos[n.i[1] as usize], pos[n.i[2] as usize]); if cross(sub(b, a), sub(p, a)) > 0.0 { 1.0 } else { -1.0 } }
    pub fn half_at(&self, pos: &[P], p: P, rad: f32) -> Option<u32> { let near = |far: f32| self.n.iter().enumerate().filter(|(_, n)| n.k == K::Half && n.vis && self.axes_at(pos, p) == Some(n.i[0])).map(|(i, n)| (dist(foot(p, pos[n.i[1] as usize], pos[n.i[2] as usize]), p), i)).filter(|d| d.0 < far).min_by(|a, b| a.0.total_cmp(&b.0)).map(|d| d.1 as u32); near(rad) }
    /// Viết một dòng chữ số bằng nét bút. `at` là góc trên trái.
    pub fn write(pen: Pen, s: &str, at: P, h: f32, out: &mut Vec<Seg>) {
        let mut x = at[0]; for c in s.chars() { if c != ' ' { for l in glyph_lines(c) { let v: Vec<P> = l.iter().map(|g| [x + g[0] * h, at[1] + g[1] * h]).collect(); if v.len() > 6 { Self::path(pen, &v, 0, out); } else { for e in v.windows(2) { Self::path(pen, e, 0, out); } } } } x += advance(c) * h; }
    }

    /// Kiểu nét của một đoạn: 0 liền, 1 đứt, 2 mũi tên (thân liền), 3 chấm, 4 chấm gạch.
    pub(crate) fn style(line: u8) -> u8 { match line { 1 => 1, 3 => 2, 4 => 3, _ => 0 } }
    pub(crate) fn path(pen: Pen, pts: &[P], style: u8, out: &mut Vec<Seg>) {
        let total: f32 = pts.windows(2).map(|w| dist(w[0], w[1])).sum(); if !total.is_finite() || total > 60000.0 { return; }
        let step = if pts.len() > 2 { 5.0 } else { 9.0 };
        // chia đều điểm để nét thư pháp và vân phấn ăn đúng như viết tay
        let dash = style > 0; let mut c = crate::dash_of(style, pen.base); let full: f32 = c.iter().sum(); // co giãn cho nét kết thúc đúng bằng một vạch
        if dash { let half = if style == 3 { full } else { full / 2.0 }; let k = ((total + c[1]) / half).round().max(1.0); let z = (total + 0.01) / (k * half - c[1]).max(1.0); for q in &mut c { *q *= z; } }
        let mut run: Vec<Pt> = vec![]; let mut s = 0.0f32;
        let mut emit = |run: &mut Vec<Pt>| { if run.len() > 1 { out.extend(stroke_from(run, pen.base, pen.feel)); } run.clear(); };
        for w in pts.windows(2) {
            let l = dist(w[0], w[1]); let n = (l / if dash { 2.0 } else { step }).ceil().max(1.0) as i32;
            for i in 0..=n { let t = i as f32 / n as f32; let q = add(w[0], sub(w[1], w[0]), t); let at = s + l * t; if !dash || crate::dash_at(&c, at).0 { if run.is_empty() && dash { run.push(Pt { x: q[0], y: q[1], p: 0.5 }); let u = sub(w[1], w[0]); run.push(Pt { x: q[0] + u[0] / l.max(1e-3) * 0.4, y: q[1] + u[1] / l.max(1e-3) * 0.4, p: 0.5 }); } else { run.push(Pt { x: q[0], y: q[1], p: 0.5 }); } } else { emit(&mut run); } }
            s += l;
        }
        emit(&mut run);
    }
    /// Dựng nét của một nút.
    pub fn build(&self, id: u32, pos: &[P], out: &mut Vec<Seg>) {
        let n = &self.n[id as usize]; if !n.vis { return; } if self.has_space() && self.build_oxyz(id, out) { return; } if !n.k.is_point() && self.build3(id, pos, out) { return; } let p = |k: usize| pos[n.i[k] as usize]; let me = pos[id as usize];
        let thin = Pen { base: (n.pen.base * 0.8).max(1.0), ..n.pen };
        let all = Self::deps(n).iter().all(|d| pos[*d as usize][0].is_finite()); if !all || !me[0].is_finite() { return; }
        match n.k {
            K::Seg => {
                let (a, b) = (p(0), p(1)); if dist(a, b) < 0.5 { return; } Self::path(n.pen, &[a, b], Self::style(n.line), out);
                if n.line == 2 { let u = norm(sub(a, b)); let k = 14.0 + n.pen.base * 2.4; for s in [0.42f32, -0.42] { let (y, x) = s.sin_cos(); Self::path(n.pen, &[b, add(b, [u[0] * x - u[1] * y, u[0] * y + u[1] * x], k)], 0, out); } }
            }
            K::Circle => { let r = dist(p(0), p(1)); let k = (r / 4.0).clamp(32.0, 400.0) as i32; let v: Vec<P> = (0..=k).map(|i| { let t = i as f32 / k as f32 * std::f32::consts::TAU; [p(0)[0] + r * t.cos(), p(0)[1] + r * t.sin()] }).collect(); Self::path(n.pen, &v, Self::style(n.line), out); }
            K::Right => { let (u, v) = (norm(sub(p(0), p(1))), norm(sub(p(2), p(1)))); let k = 17.0f32.min(dist(p(0), p(1)) * 0.35).min(dist(p(2), p(1)) * 0.35).max(6.0); let (a, c) = (add(p(1), u, k), add(p(1), v, k)); let b = add(a, v, k); Self::path(thin, &[a, b], 0, out); Self::path(thin, &[b, c], 0, out); }
            K::Angle => {
                let a0 = (p(0)[1] - p(1)[1]).atan2(p(0)[0] - p(1)[0]); let mut d = (p(2)[1] - p(1)[1]).atan2(p(2)[0] - p(1)[0]) - a0;
                let pi = std::f32::consts::PI; if d > pi { d -= 2.0 * pi; } if d < -pi { d += 2.0 * pi; }
                let r0 = 34.0f32.min(dist(p(0), p(1)) * 0.4).min(dist(p(2), p(1)) * 0.4);
                for c in 0..n.f[0] as i32 { let r = r0 + c as f32 * (4.0 + thin.base * 2.2); let v: Vec<P> = (0..=16).map(|i| { let t = a0 + d * i as f32 / 16.0; [p(1)[0] + r * t.cos(), p(1)[1] + r * t.sin()] }).collect(); Self::path(thin, &v, 0, out); }
            }
            K::Tick => { let u = norm(sub(p(1), p(0))); let v = perp(u); let m = add(p(0), sub(p(1), p(0)), 0.5); let c = n.f[0]; for i in 0..c as i32 { let q = add(m, u, (i as f32 - (c - 1.0) / 2.0) * (5.0 + thin.base * 2.2)); Self::path(thin, &[add(q, v, 10.0), add(q, v, -10.0)], 0, out); } }
            K::Axes => {
                let f = self.frame(id, pos); let u = n.f[0]; let st = self.steps(id); let o = me; let w = Pen { base: (n.pen.base * 0.62).clamp(1.0, 3.0), feel: Feel { direction: false, ..n.pen.feel }, ..n.pen }; let ar = 15.0;
                for (a, b) in [([f[0], o[1]], [f[2], o[1]]), ([o[0], f[3]], [o[0], f[1]])] { Self::path(w, &[a, b], 0, out); let v = norm(sub(a, b)); for s in [0.4f32, -0.4] { let (y, x) = s.sin_cos(); Self::path(w, &[b, add(b, [v[0] * x - v[1] * y, v[0] * y + v[1] * x], ar)], 0, out); } }
                let h = 19.0; let num = Pen { base: w.base * 0.8, ..w }; let show = |v: f32| fmt(v); Self::write(w, "x", [f[2] - 14.0, o[1] + 10.0], 26.0, out); Self::write(w, "y", [o[0] - 30.0, f[1] - 8.0], 26.0, out);
                for ax in 0..2 {
                    let (lo, hi) = if ax == 0 { ((f[0] - o[0]) / u, (f[2] - o[0]) / u) } else { ((o[1] - f[3]) / u, (o[1] - f[1]) / u) }; let (lo, hi) = ((lo + 0.3).ceil() as i32, (hi - 0.72).floor() as i32);
                    let pi = if ax == 0 { dothi::theo_pi(st[0]) } else { None }; let wide = if pi.is_some() { 40.0 } else { (lo..=hi).map(|k| width(&show(k as f32 * st[ax]))).fold(0.0, f32::max) * h + 10.0 }; let every = if ax == 0 { (wide / u).ceil().max(1.0) as i32 } else { (26.0 / u).ceil().max(1.0) as i32 };
                    for k in lo..=hi { if k == 0 { continue; } let t = k as f32 * u; let q = if ax == 0 { [o[0] + t, o[1]] } else { [o[0], o[1] - t] }; let d = if ax == 0 { [0.0, 6.0] } else { [6.0, 0.0] }; Self::path(num, &[add(q, d, 1.0), add(q, d, -1.0)], 0, out);
                        if let (true, Some(c)) = (k % every == 0, pi) { let t = crate::lg::rad((k * c) as f32 * 15.0, true).unwrap_or_default(); let mut v = crate::bieudo::Ve::new(num, 1.0, [0.0; 2]); v.chu(&format!("${t}$"), [q[0], q[1] + if t.contains("frac") { 34.0 } else { 22.0 }], 21.0, 0.5); out.extend(v.o); } else if k % every == 0 { let s = show(k as f32 * st[ax]); let l = width(&s) * h; Self::write(num, &s, if ax == 0 { [q[0] - l / 2.0 - if k < 0 { 4.0 } else { 0.0 }, q[1] + 12.0] } else { [q[0] - l - 13.0, q[1] - h / 2.0] }, h, out); } }
                }
            }
            K::Locus => for v in self.locus(n.i[0], n.i[1]) { Self::path(n.pen, &v, Self::style(n.line), out); },
            K::Conic | K::Oxy | K::Nhan => crate::oxy::build(self, id, pos, out),
            K::Bd => crate::bieudo::build(self, id, pos, out), K::Lg => crate::lg::ve_goc(self, id, pos, out), K::Tp => crate::tichphan::build(self, id, pos, out),
            K::Ly => crate::ly::build(self, id, pos, out), K::To => crate::tomau::build(self, id, pos, out),
            K::Func => dothi::dung(self, id, pos, Self::style(n.line), out),
            K::Half => { if let Some((a, b)) = clip_line(p(1), p(2), &rect_poly(self.frame(n.i[0], pos))) { Self::path(n.pen, &[a, b], Self::style(n.line), out); } }
            K::Hatch => {
                let poly = self.struck(id, pos); if poly.len() < 3 { return; } let l = &self.n[n.i[0] as usize]; let (a, b) = (pos[l.i[1] as usize], pos[l.i[2] as usize]); let u = norm(sub(b, a)); let (sn, cs) = (0.95f32 * n.f[0].signum()).sin_cos(); let d = [u[0] * cs - u[1] * sn, u[0] * sn + u[1] * cs]; let m = perp(d);
                let w = Pen { base: (n.pen.base * 0.42).clamp(0.9, 2.4), feel: Feel { direction: false, ..n.pen.feel }, ..n.pen }; let gap = 21.0; let ax = self.axes_of(id); let boxes: Vec<Vec<P>> = (0..self.n.len() as u32).filter(|&i| self.n[i as usize].k == K::Coord && self.n[i as usize].vis && self.n[i as usize].i[0] == ax && pos[self.n[i as usize].i[1] as usize][0].is_finite()).map(|i| { let (c, _, l, h) = self.coord_box(i, pos); rect_poly([c[0] - 6.0, c[1] - 5.0, c[0] + l + 6.0, c[1] + h + 6.0]) }).collect(); let at = dot(a, m); let (lo, hi) = poly.iter().map(|q| dot(*q, m) - at).fold((1e9f32, -1e9f32), |s, v| (s.0.min(v), s.1.max(v)));
                for k in (lo / gap).ceil() as i32..=(hi / gap).floor() as i32 { let q = add(a, m, k as f32 * gap); let Some((x, y)) = clip_line(q, add(q, d, 1.0), &poly) else { continue }; let mut parts = vec![(add(x, d, 3.0), add(y, d, -3.0))];
                    // chừa chỗ cho nhãn tọa độ để đọc được chữ
                    for r in &boxes { parts = parts.into_iter().flat_map(|(x, y)| match clip_line(x, y, r) { Some((a, b)) => { let l = dist(x, y); let (s, t) = (dot(sub(a, x), d).clamp(0.0, l), dot(sub(b, x), d).clamp(0.0, l)); if t - s < 0.5 { vec![(x, y)] } else { vec![(x, add(x, d, s)), (add(x, d, t), y)] } } None => vec![(x, y)] }).collect(); }
                    for (x, y) in parts { let e = dot(sub(y, x), d); if e < 6.0 { continue; } let c = (e / 70.0).ceil().max(1.0) as i32; let v: Vec<Pt> = (0..=c).map(|i| { let q = add(x, sub(y, x), i as f32 / c as f32); Pt { x: q[0], y: q[1], p: 0.5 } }).collect(); out.extend(stroke_from(&v, w.base, w.feel)); } }
            }
            K::Coord => {
                let (c, s, _, h) = self.coord_box(id, pos); Self::write(Pen { base: (n.pen.base * 0.7).clamp(1.1, 3.0), ..n.pen }, &s, c, h, out);
            }
            _ => {
                if !self.tip(id) { let r = n.pen.base * 1.1 + 0.6; out.push(Seg { a: me, b: me, r: [r, r], d: [1.0, 1.0] }); }
                if n.name != 0 && !self.n.iter().any(|c| matches!(c.k, K::Coord | K::Nhan) && c.vis && c.i[1] == id) {
                    let d = self.phia_trong(id, pos); let d = if len(d) < 0.25 { [-0.75, 0.65] } else { norm(d) }; let h = 30.0; let phay = n.name & 0x80 != 0; let half = [if phay { 20.0 } else { 15.0 }, 16.0];
                    // né cả những cạnh, đường tròn không đi qua điểm này
                    let mut ob: Vec<(P, P)> = vec![]; for s in self.n.iter().filter(|s| s.vis) { let (a, b) = (pos[s.i[0] as usize % pos.len()], pos[s.i[1] as usize % pos.len()]); if !a[0].is_finite() || !b[0].is_finite() { continue; } if s.k == K::Seg { if dist_seg(me, a, b) < 110.0 { ob.push((a, b)); } } else if s.k == K::Circle { let r = dist(a, b); if (dist(a, me) - r).abs() < 110.0 { let q = |i: i32| { let t = i as f32 * std::f32::consts::TAU / 72.0; [a[0] + r * t.cos(), a[1] + r * t.sin()] }; ob.extend((0..72).map(|i| (q(i), q(i + 1)))); } } }
                    let q = crate::ten::dat_cho(me, d, half, 10.0 + n.pen.base, &ob); let q = if phay { [q[0] - 5.0, q[1]] } else { q };
                    let w = Pen { base: (n.pen.base * 0.75).clamp(1.2, 4.0), ..n.pen };
                    let mut lines = glyph_lines((n.name & 0x7f) as char); if n.name & 0x80 != 0 { lines.push(vec![[1.12, -0.12], [1.0, 0.2]]); } for l in lines { let v: Vec<P> = l.iter().map(|g| [q[0] + (g[0] - 0.4) * h, q[1] + (g[1] - 0.5) * h]).collect(); if v.len() > 6 { Self::path(w, &v, 0, out); } else { for e in v.windows(2) { Self::path(w, e, 0, out); } } }
                }
            }
        }
    }
}

fn advance(c: char) -> f32 { match c { '1' => 0.62, ',' | ';' => 0.36, ' ' => 0.3, '(' | ')' => 0.5, '-' => 0.78, 'A'..='Z' => 1.05, _ => 0.85 } }
fn width(s: &str) -> f32 { s.chars().map(advance).sum() }
fn fmt(v: f32) -> String { let r = (v * 100.0).round() / 100.0; let r = if r == 0.0 { 0.0 } else { r }; format!("{r}").replace('.', ",") }
fn rect_poly(f: [f32; 4]) -> Vec<P> { vec![[f[0], f[1]], [f[2], f[1]], [f[2], f[3]], [f[0], f[3]]] }
/// Giữ phần đa giác lồi nằm phía `s` của đường qua `a` hướng `u`.
fn clip_poly(v: &[P], a: P, u: P, s: f32) -> Vec<P> {
    let e = |p: P| cross(u, sub(p, a)) * s; let mut o = vec![];
    for i in 0..v.len() { let (p, q) = (v[i], v[(i + 1) % v.len()]); let (x, y) = (e(p), e(q)); if x >= 0.0 { o.push(p); } if (x > 0.0 && y < 0.0) || (x < 0.0 && y > 0.0) { o.push(add(p, sub(q, p), x / (x - y))); } } o
}
/// Gạch song song trong một đa giác lồi.
pub(crate) fn hatch(poly: &[P], d: P, gap: f32, w: Pen, out: &mut Vec<Seg>) {
    let d = norm(d); let m = perp(d); let (lo, hi) = poly.iter().map(|q| dot(*q, m)).fold((1e9f32, -1e9f32), |s, v| (s.0.min(v), s.1.max(v)));
    for k in (lo / gap).ceil() as i32..=(hi / gap).floor() as i32 { let q = [m[0] * k as f32 * gap, m[1] * k as f32 * gap]; if let Some((x, y)) = clip_line(q, add(q, d, 1.0), poly) { let (x, y) = (add(x, d, 3.0), add(y, d, -3.0)); if dot(sub(y, x), d) > 5.0 { Geo::path(w, &[x, y], 0, out); } } }
}
/// Phần của đường thẳng qua hai điểm nằm trong đa giác lồi.
fn clip_line(a: P, b: P, v: &[P]) -> Option<(P, P)> {
    let u = norm(sub(b, a)); let (mut lo, mut hi) = (f32::MAX, f32::MIN); if dist(a, b) < 0.5 { return None; }
    for i in 0..v.len() { let (p, q) = (v[i], v[(i + 1) % v.len()]); let (x, y) = (cross(u, sub(p, a)), cross(u, sub(q, a))); if (x <= 0.0 && y >= 0.0) || (x >= 0.0 && y <= 0.0) { let t = if (x - y).abs() < 1e-6 { 0.0 } else { x / (x - y) }; for t in if (x - y).abs() < 1e-6 { [0.0, 1.0] } else { [t, t] } { let k = dot(sub(add(p, sub(q, p), t), a), u); lo = lo.min(k); hi = hi.max(k); } } }
    if hi > lo { Some((add(a, u, lo), add(a, u, hi))) } else { None }
}
/// Dựng hệ trục gốc `o`, hai góc khung tính từ gốc.
pub fn axes_at(g: &mut Geo, o: Snap, a: P, b: P, unit: f32, step: P, pen: Pen) -> u32 {
    let o = g.point(o, pen, false); g.n[o as usize].name = b'O'; let (p, q) = (g.push(K::Off, [o, 0, 0, 0], a, pen), g.push(K::Off, [o, 0, 0, 0], b, pen)); g.n[p as usize].vis = false; g.n[q as usize].vis = false; g.push(K::Axes, [o, p, q, step[1].to_bits()], [unit, step[0]], pen)
}
/// Gạch bỏ một phía của đường. Gọi lại đúng phía đó thì bỏ gạch, phía kia thì đổi bên.
pub fn strike(g: &mut Geo, half: u32, side: f32, mode: u8, pen: Pen) {
    if let Some(q) = g.n.iter().position(|n| n.k == K::Hatch && n.vis && n.i[0] == half) { if g.n[q].f[0] == side { g.n[q].vis = false; } else { g.n[q].f = [side, mode as f32]; } return; }
    g.push(K::Hatch, [half, 0, 0, 0], [side, mode as f32], pen);
}
/// Đánh dấu các đỉnh của miền nghiệm kèm tọa độ.
pub fn corners(g: &mut Geo, ax: u32, pen: Pen) -> Vec<u32> {
    let pos = g.eval(); let v = g.region(ax, &pos); let mut o = vec![]; let f = g.frame(ax, &pos); let h: Vec<[u32; 2]> = g.n.iter().filter(|n| n.k == K::Half && n.vis && n.i[0] == ax).map(|n| [n.i[1], n.i[2]]).collect();
    for c in v { if (c[0] - f[0]).abs() < 1.0 || (c[0] - f[2]).abs() < 1.0 || (c[1] - f[1]).abs() < 1.0 || (c[1] - f[3]).abs() < 1.0 { continue; }
        'a: for i in 0..h.len() { for j in i + 1..h.len() { let q = |k: u32| pos[k as usize]; if dist(cross_pt(q(h[i][0]), q(h[i][1]), q(h[j][0]), q(h[j][1])), c) < 0.8 {
            let at = (0..g.n.len()).find(|&k| g.n[k].vis && g.n[k].k.is_point() && dist(pos.get(k).copied().unwrap_or(BAD), c) < 0.8); let id = at.map(|k| k as u32).unwrap_or_else(|| g.push(K::Inter, [h[i][0], h[i][1], h[j][0], h[j][1]], [0.0; 2], pen)); if o.contains(&id) { break 'a; } g.name(id, 0); g.push(K::Coord, [ax, id, 0, 0], [0.0; 2], pen); o.push(id); break 'a; } } } } o
}

/// Công cụ hình. Nhóm đầu kéo từ điểm này sang điểm kia, nhóm sau chạm lần lượt.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum T { Seg, Circle, Tri, Iso, Equi, RightTri, Square, Rect, Rhomb, Para, Trap, Hexa, Circle3, Tangent, Perp, Parallel, Mid, Alt, Med, Bis, InC, OutC, MarkR, MarkA, MarkE, Move, Axes, Half, Dot, Trace, Locus, Run, Pyr3, Pyr4, Pyr3P, Pyr4P, Tetra, Prism, Box, Cube, Cone, Cyl, Ball, Spin, Cut, Drop, Flip, Plane, Name, Line,
    /// Tọa độ phẳng (oxy.rs): sáu cái đầu kéo, còn lại chạm.
    OVec, ODg, OTron, OElip, OHyp, OPara, ODiem, OCp, OPt, OTong, OHieu, OGoc, OKc, OViTri, OSong, OVg, OTruc, OPhan, OTron3, OTt, OTieu, OChuan, OBan, OPtr, OMove }
impl T { pub fn drags(self) -> bool { (self as u8) < T::Circle3 as u8 || matches!(self, T::Line | T::Axes | T::Half | T::OVec | T::ODg | T::OTron | T::OElip | T::OHyp | T::OPara) || self.solid() }
    pub fn solid(self) -> bool { (self as u8) >= T::Pyr3 as u8 && (self as u8) <= T::Ball as u8 } }

/// Dựng một hình kéo từ `a` tới `b`.
pub fn make(g: &mut Geo, t: T, a: Snap, b: Snap, line: u8, pen: Pen) {
    use std::f32::consts::*; let z = [0.0; 2];
    if t == T::Axes { let (p, q) = { let pos = g.eval(); (g.snap_pos(&pos, a), g.snap_pos(&pos, b)) }; let r = |x: f32| (x / 55.0).round() * 55.0; let o = [r((p[0] + q[0]) / 2.0), r((p[1] + q[1]) / 2.0)]; axes_at(g, Snap::New(K::Free, [0; 4], o), [p[0].min(q[0]) - o[0], p[1].min(q[1]) - o[1]], [p[0].max(q[0]) - o[0], p[1].max(q[1]) - o[1]], 55.0, [1.0, 1.0], pen); return; }
    if t.oxy() { crate::oxy::keo(g, t, a, b, line, pen); return; }
    if t.solid() { let (p, q) = { let pos = g.eval(); (g.snap_pos(&pos, a), g.snap_pos(&pos, b)) }; solid(g, t, p, q, pen); return; }
    if t == T::Half { let (Snap::New(K::Grid, i, _), Snap::New(K::Grid, j, _)) = (a, b) else { return }; if i[0] != j[0] { return; } let (p, q) = (g.point(a, pen, false), g.point(b, pen, false)); if p != q { let h = g.push(K::Half, [i[0], p, q, 0], z, pen); g.n[h as usize].line = if line == 1 { 1 } else { 0 }; } return; }
    let (a, b) = if t == T::Seg { nang(g, a, b, pen) } else { (a, b) };
    let named = !matches!(t, T::Circle); let a = g.point(a, pen, false); if t == T::Circle { g.name(a, b'O'); } else if named { g.name(a, 0); }
    let fresh = matches!(b, Snap::New(..)); let b = g.point(b, pen, named); if a == b { return; }
    let ring = |g: &mut Geo, v: &[u32]| { for i in 0..v.len() { g.name(v[i], 0); } for i in 0..v.len() { g.seg(v[i], v[(i + 1) % v.len()], line, pen); } };
    match t {
        T::Seg => { g.seg(a, b, line, pen); }
        T::Circle => { let c = g.push(K::Circle, [a, b, 0, 0], z, pen); g.n[c as usize].line = line; if fresh && g.n[b as usize].k == K::Free && !g.n.iter().any(|n| n.k == K::Seg && n.i[..2].contains(&b)) { g.n[b as usize].vis = false; } }
        T::Tri => { let p = g.eval(); let (p, q) = (p[a as usize], p[b as usize]); let c = g.push(K::Free, [0; 4], add(add(p, sub(q, p), 0.32), perp(sub(q, p)), 0.72), pen); ring(g, &[a, b, c]); }
        T::Iso => { let c = g.push(K::Apex, [a, b, 0, 0], [1.05, 0.0], pen); ring(g, &[a, b, c]); }
        T::Equi => { let c = g.push(K::Rot, [a, b, 0, 0], [-FRAC_PI_3, 1.0], pen); ring(g, &[a, b, c]); }
        T::RightTri => { let c = g.push(K::Side, [a, b, 0, 0], [0.75, 0.0], pen); ring(g, &[a, b, c]); g.push(K::Right, [b, a, c, 0], z, pen); }
        T::Square => { let d = g.push(K::Rot, [a, b, 0, 0], [-FRAC_PI_2, 1.0], pen); let c = g.push(K::Sum, [b, d, a, 0], z, pen); ring(g, &[a, b, c, d]); }
        T::Rect => { let d = g.push(K::Side, [a, b, 0, 0], [0.6, 0.0], pen); let c = g.push(K::Sum, [b, d, a, 0], z, pen); ring(g, &[a, b, c, d]); }
        T::Rhomb => { let d = g.push(K::Rot, [a, b, 0, 0], [-1.15, 1.0], pen); let c = g.push(K::Sum, [b, d, a, 0], z, pen); ring(g, &[a, b, c, d]); }
        T::Para => { let p = g.eval(); let (p, q) = (p[a as usize], p[b as usize]); let d = g.push(K::Free, [0; 4], add(add(p, sub(q, p), 0.25), perp(sub(q, p)), 0.55), pen); let c = g.push(K::Sum, [b, d, a, 0], z, pen); ring(g, &[a, b, c, d]); }
        T::Trap => { let p = g.eval(); let (p, q) = (p[a as usize], p[b as usize]); let d = g.push(K::Free, [0; 4], add(add(p, sub(q, p), 0.22), perp(sub(q, p)), 0.5), pen); let c = g.push(K::Par, [d, a, b, 0], [0.5, 0.0], pen); ring(g, &[a, b, c, d]); }
        T::Hexa => { let mut v = vec![b]; for i in 1..6 { v.push(g.push(K::Rot, [a, b, 0, 0], [-(i as f32) * FRAC_PI_3, 1.0], pen)); } g.n[a as usize].name = 0; ring(g, &v); if g.n[a as usize].k == K::Free { g.name(a, b'O'); } }
        _ => {}
    }
}

/// Đường thẳng đặt đâu cũng được. Đi sát điểm có sẵn thì qua đúng điểm đó; qua hai điểm thì kéo hình đường thẳng chạy theo.
pub fn duong_thang(g: &mut Geo, a: P, b: P, rad: f32, line: u8, pen: Pen) -> Option<u32> {
    let l = dist(a, b); if !(l > 1.0) { return None; } let pos = g.eval(); let u = norm(sub(b, a)); let t = |p: P| dot(sub(p, a), u); let du = 45.0;
    let gan: Vec<(f32, u32)> = if rad > 0.0 { (0..g.n.len()).filter(|&i| g.n[i].vis && g.n[i].k.is_point() && pos[i][0].is_finite() && t(pos[i]) > -rad && t(pos[i]) < l + rad).map(|i| (cross(u, sub(pos[i], a)).abs(), i as u32)).filter(|q| q.0 < rad).collect() } else { vec![] };
    let mut doi: Option<(f32, u32, u32)> = None; for (x, p) in gan.iter().enumerate() { for q in &gan[x + 1..] { let d = dist(pos[p.1 as usize], pos[q.1 as usize]); if d > 50.0 && doi.is_none_or(|k| d > k.0) { doi = Some((d, p.1, q.1)); } } }
    let (p, q) = if let Some((d, x, y)) = doi {
        let (x, y) = if t(pos[x as usize]) <= t(pos[y as usize]) { (x, y) } else { (y, x) }; let k = |i: u32, e: P| (dist(pos[i as usize], e).max(du)) / d; let (m, n) = (k(x, a), k(y, b)); (g.push(K::Par, [x, x, y, 0], [-m, 0.0], pen), g.push(K::Par, [y, x, y, 0], [n, 0.0], pen))
    } else if let Some(&(_, i)) = gan.iter().min_by(|a, b| a.0.total_cmp(&b.0)) {
        let o = pos[i as usize]; let (x, y) = (dist(o, a), dist(o, b)); let (xa, kia) = if x > y { (a, y) } else { (b, x) }; let f = g.push(K::Free, [0; 4], xa, pen); (f, g.push(K::Par, [i, f, i, 0], [kia.max(du) / dist(o, xa).max(1.0), 0.0], pen))
    } else { (g.push(K::Free, [0; 4], a, pen), g.push(K::Free, [0; 4], b, pen)) };
    Some(g.seg(p, q, line, pen))
}

/// Hình khép kín kéo theo khung, luôn ngay ngắn. Riêng tam giác cân, đều và hình vuông kéo từ điểm có sẵn đến điểm có sẵn thì đó là một cạnh, và đường tròn bắt đầu tại điểm có sẵn thì điểm ấy là tâm.
pub fn theo_khung(t: T, a: Snap, b: Snap) -> bool { let co = |s: Snap| matches!(s, Snap::At(_)); match t { T::Circle => !co(a), T::Iso | T::Equi | T::Square => !(co(a) && co(b)), T::Tri | T::RightTri | T::Rect | T::Rhomb | T::Para | T::Trap | T::Hexa => true, _ => false } }
/// Vẽ hình nằm gọn trong khung kéo từ `a` tới `b`. Kéo gần ngang hoặc gần dọc thì chiều kia lấy theo tỉ lệ thường gặp, hình mọc xuống dưới và sang phải.
pub fn ve_khung(g: &mut Geo, t: T, a: Snap, b: Snap, line: u8, pen: Pen) {
    if !theo_khung(t, a, b) { return make(g, t, a, b, line, pen); } let (p, q) = { let pos = g.eval(); (g.snap_pos(&pos, a), g.snap_pos(&pos, b)) }; let r3 = 3f32.sqrt();
    let ti = match t { T::Tri | T::RightTri => 0.75, T::Iso => 0.95, T::Equi | T::Hexa => r3 / 2.0, T::Rect | T::Para => 0.6, T::Rhomb => 0.7, T::Trap => 0.55, _ => 1.0 }; let (mut w, mut h) = ((q[0] - p[0]).abs(), (q[1] - p[1]).abs()); if w < 1.0 && h < 1.0 { return; }
    let (det, dung) = (h < 0.2 * w, w < 0.2 * h); if det { h = w * ti; } if dung { w = h / ti; } if matches!(t, T::Circle | T::Square | T::Equi | T::Hexa) { w = w.min(h / ti); h = w * ti; }
    let x0 = if q[0] >= p[0] || dung { p[0] } else { p[0] - w }; let y0 = if q[1] >= p[1] || det { p[1] } else { p[1] - h }; let (x1, y1) = (x0 + w, y0 + h); let f = |x: f32, y: f32| Snap::New(K::Free, [0; 4], [x, y]); let n = g.n.len();
    // góc trên trái là một đỉnh thật: bắt đầu từ điểm có sẵn thì đỉnh gắn vào điểm ấy
    let goc = if [x0, y0] == p { a } else { f(x0, y0) };
    match t {
        T::Circle => make(g, t, f(x0 + w / 2.0, y0 + h / 2.0), f(x1, y0 + h / 2.0), line, pen), T::Hexa => make(g, t, f(x0 + w / 2.0, y0 + h / 2.0), f(x1, y0 + h / 2.0), line, pen),
        T::Square | T::Rect => { make(g, t, goc, f(x1, y0), line, pen); if let Some(m) = g.n[n..].iter_mut().find(|m| matches!(m.k, K::Rot | K::Side)) { m.f[0] = if t == T::Square { std::f32::consts::FRAC_PI_2 } else { -h / w }; } }
        T::Rhomb => { make(g, t, f(x0, y0 + h / 2.0), f(x0 + w / 2.0, y0), line, pen); g.n[n + 2].f[0] = 2.0 * (h / w).atan(); }
        _ => {
            let d = if t == T::Para { (0.22 * w).min(0.6 * h) } else { 0.0 }; make(g, t, f(x0, y1), f(x1 - d, y1), line, pen); let c = &mut g.n[n + 2];
            match t { T::Tri => c.f = [x0 + 0.32 * w, y0], T::Iso | T::RightTri => c.f[0] = h / w, T::Para => c.f = [x0 + d, y0], T::Trap => { c.f = [x0 + 0.22 * w, y0]; g.n[n + 3].f[0] = 0.56; } _ => {} }
            // tên theo sách: tam giác có A ở trên (vuông thì tại A), tứ giác đọc từ góc trên trái theo chiều kim đồng hồ
            let v: &[usize] = match t { T::RightTri => &[0, 2, 1], T::Para | T::Trap => &[2, 3, 1, 0], _ => &[2, 0, 1] }; let mut ten: Vec<u8> = v.iter().map(|i| g.n[n + i].name).collect(); ten.sort_unstable(); for (i, c) in v.iter().zip(ten) { g.n[n + i].name = c; }
        }
    }
}

/// Xử lý một lần chạm của công cụ chạm. `got` giữ các điểm đã chọn. Trả về true nếu hình thay đổi.
pub fn tap(g: &mut Geo, t: T, p: P, rad: f32, line: u8, pen: Pen, got: &mut Vec<u32>) -> bool {
    let pos = g.eval(); let z = [0.0; 2]; let s = g.snap(&pos, p, rad);
    let need_pt = |g: &mut Geo, got: &mut Vec<u32>| { let i = g.point(s, pen, true); got.push(i); };
    let mark = |g: &mut Geo, a: u32, v: u32, b: u32| { let pos = g.eval(); if dist(pos[a as usize], pos[v as usize]) > 1.0 && dist(pos[b as usize], pos[v as usize]) > 1.0 { g.push(K::Right, [a, v, b, 0], z, pen); } };
    match t {
        T::Dot => { let i = g.point(s, pen, true); let _ = i; true }
        T::Flip => { let Some(l) = g.seg_at(&pos, p, rad * 1.5) else { return false }; g.flip(l, line, p); true }
        T::Cut => {
            if matches!(s, Snap::New(K::Free | K::Grid, ..)) { return false; } let i = g.point(s, pen, true); if got.contains(&i) { return bao_loi("Điểm này đã chọn. Chọn điểm khác"); } got.push(i);
            // không dựng được thì giữ hai điểm đầu, chỉ chọn lại điểm thứ ba
            if got.len() == 3 { let v = [got[0], got[1], got[2]]; let ok = cut(g, v, pen); if ok { got.clear(); } else { got.pop(); } return ok; } true
        }
        T::Plane => {
            if matches!(s, Snap::New(K::Free | K::Grid, ..)) { return false; } let i = g.point(s, pen, false); if !got.contains(&i) { got.push(i); }
            if got.len() == 3 { let v = [got[0], got[1], got[2]]; let ok = them_mat(g, v, pen); if ok { got.clear(); } else { got.pop(); bao_loi("Ba điểm phải nằm trên cùng một khối và không thẳng hàng. Chọn lại điểm thứ ba"); } return ok; } true
        }
        T::Drop => {
            if matches!(s, Snap::New(K::Free | K::Grid, ..)) { return false; } need_pt(g, got); if got.len() < 4 { return true; } let v = [got[0], got[1], got[2], got[3]]; got.clear(); let h = g.push(K::Drop, v, z, pen); let q = g.eval(); if !q[h as usize][0].is_finite() { return false; }
            g.name(h, b'H'); if dist(q[h as usize], q[v[0] as usize]) < 1.0 { return true; } g.seg(v[0], h, 0, pen); let e = v[1..].iter().copied().max_by(|a, b| dist(q[*a as usize], q[h as usize]).total_cmp(&dist(q[*b as usize], q[h as usize]))).unwrap(); if !g.n.iter().any(|n| n.k == K::Seg && n.vis && (n.i[..2] == [h, e] || n.i[..2] == [e, h])) { g.seg(h, e, 0, pen); } g.push(K::Right, [v[0], h, e, 0], z, pen); true
        }
        T::Circle3 => { need_pt(g, got); got.dedup(); if got.len() == 3 { let o = g.push(K::Circum, [got[0], got[1], got[2], 0], z, pen); g.name(o, b'O'); let c = g.push(K::Circle, [o, got[0], 0, 0], z, pen); g.n[c as usize].line = line; got.clear(); } true }
        T::Tangent => {
            if got.is_empty() {
                // chạm ngay trên đường tròn: tiếp tuyến tại điểm đó
                if let Some(c) = g.circle_at(&pos, p, rad) { let o = g.n[c as usize].i[0]; let i = g.point(s, pen, true); if i != o { let (a, b) = (g.push(K::Side, [i, o, 0, 0], [1.1, 0.0], pen), g.push(K::Side, [i, o, 0, 0], [-1.1, 0.0], pen)); g.seg(a, b, line, pen); g.seg(o, i, 0, pen); g.push(K::Right, [o, i, a, 0], z, pen); return true; } }
                need_pt(g, got); return true;
            }
            let Some(c) = g.circle_in(&pos, p, rad) else { return false }; let (o, on) = (g.n[c as usize].i[0], g.n[c as usize].i[1]); let m = got.pop().unwrap(); if m == o || m == on { return false; }
            for k in [1.0, -1.0] { let t = g.push(K::Tan, [o, on, m, 0], [k, 0.0], pen); g.name(t, 0); g.seg(m, t, line, pen); g.seg(o, t, 0, pen); g.push(K::Right, [o, t, m, 0], z, pen); }
            got.clear(); true
        }
        T::Perp | T::Parallel => {
            if got.is_empty() { need_pt(g, got); return true; }
            let Some(l) = g.seg_at(&pos, p, rad * 1.5) else { return false }; let (a, b) = (g.n[l as usize].i[0], g.n[l as usize].i[1]); let m = got.pop().unwrap(); got.clear();
            let d = dist(foot(pos[m as usize], pos[a as usize], pos[b as usize]), pos[m as usize]);
            if t == T::Parallel { let (x, y) = (g.push(K::Par, [m, a, b, 0], [-0.5, 0.0], pen), g.push(K::Par, [m, a, b, 0], [0.5, 0.0], pen)); g.seg(x, y, line, pen); }
            else if d < 1.0 { let e = if dist(pos[b as usize], pos[m as usize]) > 1.0 { b } else { a }; let k = g.push(K::Side, [m, e, 0, 0], [0.8, 0.0], pen); g.name(k, 0); g.seg(m, k, line, pen); g.push(K::Right, [e, m, k, 0], z, pen); }
            else { let h = g.push(K::Foot, [m, a, b, 0], z, pen); g.name(h, b'H'); g.seg(m, h, line, pen); let e = if dist(g.eval()[h as usize], pos[a as usize]) > 20.0 { a } else { b }; mark(g, m, h, e); }
            true
        }
        T::Mid => {
            if got.is_empty() { if let (Some(l), Snap::New(..)) = (g.seg_at(&pos, p, rad * 1.5), s) { let (a, b) = (g.n[l as usize].i[0], g.n[l as usize].i[1]); let m = g.push(K::Mid, [a, b, 0, 0], z, pen); g.name(m, b'M'); return true; } }
            need_pt(g, got); got.dedup(); if got.len() == 2 { let m = g.push(K::Mid, [got[0], got[1], 0, 0], z, pen); g.name(m, b'M'); got.clear(); } true
        }
        T::Alt | T::Med | T::Bis | T::InC | T::OutC => {
            let Some([a, b, c]) = g.triangle_at(&pos, p) else { return false };
            match t {
                T::Alt => { let h = g.push(K::Foot, [a, b, c, 0], z, pen); g.name(h, b'H'); g.seg(a, h, line, pen); let e = if dist(g.eval()[h as usize], pos[b as usize]) > 20.0 { b } else { c }; mark(g, a, h, e); }
                T::Med => { let m = g.push(K::Mid, [b, c, 0, 0], z, pen); g.name(m, b'M'); g.seg(a, m, line, pen); }
                T::Bis => { let d = g.push(K::BisFoot, [a, b, c, 0], z, pen); g.name(d, b'D'); g.seg(a, d, line, pen); for e in [b, c] { g.push(K::Angle, [e, a, d, 0], [1.0, 0.0], pen); } }
                T::InC => { let i = g.push(K::Incenter, [a, b, c, 0], z, pen); g.name(i, b'I'); let f = g.push(K::Foot, [i, b, c, 0], z, pen); let r = g.push(K::Circle, [i, f, 0, 0], z, pen); g.n[r as usize].line = line; }
                _ => { let o = g.push(K::Circum, [a, b, c, 0], z, pen); g.name(o, b'O'); let r = g.push(K::Circle, [o, a, 0, 0], z, pen); g.n[r as usize].line = line; }
            }
            true
        }
        T::MarkR | T::MarkA => {
            let Some([a, v, b]) = g.angle_at(&pos, p, 90.0) else { return false };
            if let Some(q) = g.n.iter().position(|n| matches!(n.k, K::Angle | K::Right) && n.vis && n.i[1] == v && ((n.i[0], n.i[2]) == (a, b) || (n.i[0], n.i[2]) == (b, a))) {
                // chạm lại thì đổi 1, 2, 3 cung
                if g.n[q].k == K::Angle && t == T::MarkA { g.n[q].f[0] = g.n[q].f[0] % 3.0 + 1.0; g.n[q].pen = pen; return true; }
                g.n[q].vis = false;
            }
            if t == T::MarkR { g.push(K::Right, [a, v, b, 0], z, pen); } else { g.push(K::Angle, [a, v, b, 0], [1.0, 0.0], pen); } true
        }
        T::MarkE => {
            let Some(l) = g.seg_at(&pos, p, rad * 1.5) else { return false }; let (a, b) = (g.n[l as usize].i[0], g.n[l as usize].i[1]);
            if let Some(q) = g.n.iter().position(|n| n.k == K::Tick && n.vis && n.i[..2] == [a, b]) { g.n[q].f[0] = g.n[q].f[0] % 3.0 + 1.0; g.n[q].pen = pen; } else { g.push(K::Tick, [a, b, 0, 0], [1.0, 0.0], pen); } true
        }
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const PEN: Pen = Pen { color: 13, base: 3.0, feel: Feel { contrast: 0.6, direction: false, kind: 0 } };
    fn fr(x: f32, y: f32) -> Snap { Snap::New(K::Free, [0; 4], [x, y]) }
    fn near(a: f32, b: f32) { assert!((a - b).abs() < 0.05 * a.abs().max(1.0) * 0.1 + 0.05, "{a} {b}"); }
    fn shape(t: T) -> Geo { let mut g = Geo::default(); make(&mut g, t, fr(100.0, 400.0), fr(500.0, 420.0), 0, PEN); g }
    #[test] fn a_line_goes_anywhere_and_through_the_points_on_its_way() {
        let mut g = Geo::default(); let s = duong_thang(&mut g, [10.0, 10.0], [500.0, 90.0], 16.0, 0, PEN).unwrap(); let p = g.eval(); let e = |g: &Geo, s: u32| { let p = g.eval(); (p[g.n[s as usize].i[0] as usize], p[g.n[s as usize].i[1] as usize]) }; assert_eq!((e(&g, s), p.len()), (([10.0, 10.0], [500.0, 90.0]), 3));
        // đi gần hai điểm thì qua đúng hai điểm, chìa ra hai đầu, kéo điểm thì đường chạy theo
        let mut g = Geo::default(); let (a, b) = (g.point(fr(200.0, 205.0), PEN, false), g.point(fr(400.0, 292.0), PEN, false)); let s = duong_thang(&mut g, [100.0, 150.0], [600.0, 400.0], 16.0, 0, PEN).unwrap(); let off = |g: &Geo| { let p = g.eval(); let (x, y) = e(g, s); let d = |q: P| cross(norm(sub(y, x)), sub(q, x)).abs(); d(p[a as usize]).max(d(p[b as usize])) }; assert!(off(&g) < 0.1); let (x, y) = e(&g, s); assert!(x[0] < 130.0 && y[0] > 570.0, "{x:?} {y:?}"); g.n[b as usize].f = [420.0, 500.0]; assert!(off(&g) < 0.1);
        // một điểm; tắt bắt điểm thì đặt đúng chỗ kéo
        let mut g = Geo::default(); let a = g.point(fr(300.0, 208.0), PEN, false); let s = duong_thang(&mut g, [100.0, 200.0], [600.0, 200.0], 16.0, 0, PEN).unwrap(); let (x, y) = e(&g, s); assert!(cross(norm(sub(y, x)), sub(g.eval()[a as usize], x)).abs() < 0.1); let n = g.n.len(); duong_thang(&mut g, [100.0, 200.0], [600.0, 200.0], 0.0, 0, PEN); assert_eq!(e(&g, n as u32 + 2).0, [100.0, 200.0]);
    }
    #[test] fn a_bad_third_point_keeps_the_first_two() {
        let mut g = Geo::default(); set_auto_name(false); solid(&mut g, T::Pyr4, [400.0, 300.0], [1000.0, 900.0], PEN); let v: Vec<u32> = (0..g.n.len() as u32).filter(|&i| g.n[i as usize].line == crate::khong_gian::TOP).collect(); let p = g.eval(); let n = g.n.len(); let day: Vec<u32> = v.iter().copied().filter(|i| f32::from_bits(g.n[*i as usize].i[1]) < 0.0 || g.n[*i as usize].k == K::Sum).collect(); let s = *v.iter().find(|i| !day.contains(i)).unwrap(); let mut got = vec![];
        let mut t = |g: &mut Geo, q: P, got: &mut Vec<u32>| tap(g, T::Cut, q, 10.0, 0, PEN, got); assert!(t(&mut g, p[day[1] as usize], &mut got) && t(&mut g, p[day[2] as usize], &mut got)); let _ = loi(); assert!(!t(&mut g.clone(), p[day[0] as usize], &mut got)); assert!(loi().contains("cùng nằm trên một mặt")); assert_eq!(got.len(), 2); assert!(t(&mut g, p[s as usize], &mut got) && got.is_empty() && g.n.len() > n && g.n.iter().any(|n| n.k == K::Cut));
    }
    #[test] fn solids_turn_in_the_plane_of_the_board() {
        let mut g = Geo::default(); solid(&mut g, T::Box, [400.0, 300.0], [1000.0, 900.0], PEN); let p = g.eval(); let m = crate::dong::Cung { c: [500.0, 500.0], a: 0.7, d: [0.0; 2] }; let s = g.n.iter().position(|n| n.k == K::Seg).unwrap() as u32; crate::dong::xoay_hinh(&mut g, &[s], &m); let q = g.eval(); for i in 0..p.len() { if g.n[i].k.is_point() && p[i][0].is_finite() { assert!(dist(m.at(p[i]), q[i]) < 0.1, "{i}"); } }
        // kéo đỉnh sau khi nghiêng thì đỉnh vẫn theo bút
        let k = (0..g.n.len() as u32).find(|&i| g.n[i as usize].k == K::P3 && g.n[i as usize].i[3] == 1).unwrap(); let u = [-0.7f32.sin() * -60.0, -60.0 * 0.7f32.cos()]; let to = add(q[k as usize], u, 1.0); g.drag(k, to, u); assert!(dist(g.eval()[k as usize], to) < 3.0, "{:?} {to:?}", g.eval()[k as usize]);
    }
    #[test] fn closed_shapes_fill_the_dragged_frame_from_any_corner() {
        let fr = |x: f32, y: f32| Snap::New(K::Free, [0; 4], [x, y]);
        for t in [T::Circle, T::Tri, T::Iso, T::Equi, T::RightTri, T::Square, T::Rect, T::Rhomb, T::Para, T::Trap, T::Hexa] { for (a, b) in [([100.0, 200.0], [500.0, 480.0]), ([500.0, 480.0], [100.0, 200.0]), ([500.0, 200.0], [100.0, 480.0]), ([100.0, 200.0], [400.0, 205.0]), ([100.0, 200.0], [103.0, 500.0])] {
            let mut g = Geo::default(); ve_khung(&mut g, t, fr(a[0], a[1]), fr(b[0], b[1]), 0, PEN); for n in &mut g.n { n.name = 0; } let p = g.eval(); let mut v = vec![]; for i in 0..g.n.len() { g.build(i as u32, &p, &mut v); } assert!(!v.is_empty());
            let m = v.iter().fold([1e9f32, 1e9, -1e9, -1e9], |m, s| [m[0].min(s.a[0]).min(s.b[0]), m[1].min(s.a[1]).min(s.b[1]), m[2].max(s.a[0]).max(s.b[0]), m[3].max(s.a[1]).max(s.b[1])]); let e = 6.0; let (w, h) = (m[2] - m[0], m[3] - m[1]);
            let (kx, ky) = ((b[0] - a[0]).abs(), (b[1] - a[1]).abs()); if kx > 50.0 && ky > 50.0 { assert!(m[0] > 100.0 - e && m[1] > 200.0 - e && m[2] < 500.0 + e && m[3] < 480.0 + e, "{t:?} {m:?}"); assert!((w - 400.0).abs() < 2.0 * e || (h - 280.0).abs() < 2.0 * e, "{t:?} {m:?}"); }
            else { assert!((m[0] - 100.0).abs() < e && (m[1] - 200.0).abs() < e && w > 200.0 && h > 100.0, "{t:?} {m:?}"); } // mọc xuống dưới, sang phải
        } }
        // vẽ trên cạnh có sẵn: hai điểm có sẵn là hai đỉnh
        let mut g = Geo::default(); make(&mut g, T::Seg, fr(0.0, 0.0), fr(200.0, 0.0), 0, PEN); let n = g.n.len(); ve_khung(&mut g, T::Equi, Snap::At(0), Snap::At(1), 0, PEN); assert_eq!(g.n[n].k, K::Rot);
        // hình chữ nhật kéo chéo giữa hai điểm có sẵn vẫn ngay ngắn
        let mut g = Geo::default(); make(&mut g, T::Seg, fr(0.0, 0.0), fr(200.0, 120.0), 0, PEN); let n = g.n.len(); ve_khung(&mut g, T::Rect, Snap::At(0), Snap::At(1), 0, PEN); let p = g.eval(); let mut v = vec![]; for i in n..g.n.len() { if g.n[i].k == K::Seg { g.build(i as u32, &p, &mut v); } } assert!(!v.is_empty() && v.iter().all(|s| (s.a[0] - s.b[0]).abs() < 1.0 || (s.a[1] - s.b[1]).abs() < 1.0));
        // hình chữ nhật bắt đầu tại điểm có sẵn thì dính vào điểm đó
        let mut g = Geo::default(); g.point(fr(50.0, 60.0), PEN, false); ve_khung(&mut g, T::Rect, Snap::At(0), fr(250.0, 160.0), 0, PEN); g.n[0].f = [80.0, 60.0]; assert!(g.n.iter().any(|n| n.k == K::Seg && n.i[0] == 0));
    }
    #[test] fn shapes_come_without_names_or_dots_unless_asked() {
        set_auto_name(false); let pen = Pen { color: 1, base: 3.0, feel: Feel { contrast: 0.0, direction: false, kind: 0 } }; let f = |x: f32, y: f32| Snap::New(K::Free, [0; 4], [x, y]);
        for t in [T::Seg, T::Tri, T::Square, T::Hexa, T::Circle, T::Pyr4, T::Prism, T::Cyl] {
            let mut g = Geo::default(); make(&mut g, t, f(0.0, 0.0), f(400.0, 300.0), 0, pen); assert!(g.n.iter().all(|n| n.name == 0), "{t:?}"); let p = g.eval();
            for i in 0..g.n.len() as u32 { if g.n[i as usize].k.is_point() && g.tip(i) { let mut v = vec![]; g.build(i, &p, &mut v); assert!(v.is_empty(), "{t:?}"); } }
        }
        // tự đặt tên thì chỉ hiện chữ; xóa hết đoạn thì đỉnh không tên cũng đi
        let mut g = Geo::default(); make(&mut g, T::Seg, f(0.0, 0.0), f(400.0, 0.0), 0, pen); g.n[0].name = b'M'; let p = g.eval(); let mut v = vec![]; g.build(0, &p, &mut v); assert!(!v.is_empty()); g.n[2].vis = false; g.orphan(); assert!(g.n[0].vis && !g.n[1].vis); set_auto_name(true);
    }
    fn pts(g: &Geo, s: &str) -> Vec<P> { let e = g.eval(); s.bytes().map(|c| e[g.n.iter().position(|n| n.name == c).unwrap_or_else(|| panic!("thiếu {}", c as char))]).collect() }
    #[test] fn triangles_keep_their_kind_when_dragged() {
        for t in [T::Iso, T::Equi, T::RightTri] { let mut g = shape(t); for to in [[140.0, 700.0], [900.0, 90.0]] {
            g.drag(1, to, [0.0; 2]); let p = pts(&g, "ABC"); let (ab, bc, ca) = (dist(p[0], p[1]), dist(p[1], p[2]), dist(p[2], p[0]));
            match t { T::Iso => near(bc, ca), T::Equi => { near(ab, bc); near(bc, ca); } _ => near(ab * ab + ca * ca, bc * bc) }
        } }
    }
    #[test] fn quads() {
        for t in [T::Square, T::Rect, T::Rhomb, T::Para, T::Trap] {
            let mut g = shape(t); g.drag(0, [30.0, 60.0], [0.0; 2]); let p = pts(&g, "ABCD"); let (ab, ad, dc) = (sub(p[1], p[0]), sub(p[3], p[0]), sub(p[2], p[3]));
            near(cross(norm(ab), norm(dc)), 0.0); if t != T::Trap { near(len(ab), len(dc)); }
            if matches!(t, T::Square | T::Rect) { near(dot(norm(ab), norm(ad)), 0.0); } if matches!(t, T::Square | T::Rhomb) { near(len(ab), len(ad)); }
        }
    }
    #[test] fn tangent_follows() {
        let mut g = Geo::default(); make(&mut g, T::Circle, fr(300.0, 300.0), fr(400.0, 300.0), 0, PEN); let mut got = vec![];
        assert!(tap(&mut g, T::Tangent, [700.0, 350.0], 20.0, 0, PEN, &mut got)); assert!(tap(&mut g, T::Tangent, [300.0, 201.0], 20.0, 0, PEN, &mut got)); assert!(got.is_empty());
        let m = g.n.iter().position(|n| n.name == b'A').unwrap() as u32; g.drag(m, [250.0, 900.0], [0.0; 2]);
        let p = pts(&g, "OABC"); for t in [p[2], p[3]] { near(dist(p[0], t), 100.0); near(dot(norm(sub(t, p[0])), norm(sub(t, p[1]))), 0.0); }
        g.drag(m, [310.0, 300.0], [0.0; 2]); let e = g.eval(); let mut o = vec![]; for i in 0..g.n.len() { g.build(i as u32, &e, &mut o); } assert!(o.iter().all(|s| s.a[0].is_finite() && s.b[1].is_finite()));
    }
    #[test] fn triangle_centres() {
        let mut g = shape(T::Tri); let mut got = vec![]; let p = pts(&g, "ABC"); let c = [(p[0][0] + p[1][0] + p[2][0]) / 3.0, (p[0][1] + p[1][1] + p[2][1]) / 3.0 - 30.0];
        for t in [T::Alt, T::Med, T::Bis, T::InC, T::OutC] { assert!(tap(&mut g, t, c, 14.0, 0, PEN, &mut got), "{t:?}"); }
        g.drag(0, [60.0, 610.0], [0.0; 2]); let p = pts(&g, "ABCIO");
        let d: Vec<f32> = [(0, 1), (1, 2), (2, 0)].iter().map(|&(x, y)| dist(p[3], foot(p[3], p[x], p[y]))).collect(); near(d[0], d[1]); near(d[1], d[2]);
        near(dist(p[4], p[0]), dist(p[4], p[1])); near(dist(p[4], p[1]), dist(p[4], p[2]));
        let h = pts(&g, "H")[0]; near(dot(norm(sub(h, p[2])), norm(sub(p[1], p[0]))), 0.0);
    }
    #[test] fn locus_of_a_midpoint_is_the_half_size_circle() {
        // M chạy trên (O), A cố định: trung điểm I của AM chạy trên đường tròn bán kính một nửa, tâm là trung điểm AO
        let mut g = Geo::default(); make(&mut g, T::Circle, fr(500.0, 500.0), fr(700.0, 500.0), 0, PEN); let (o, r) = (0, 1); let m = g.push(K::OnCirc, [o, r, 0, 0], [1.0, 0.0], PEN); let a = g.point(fr(1200.0, 500.0), PEN, true); let i = g.push(K::Mid, [a, m, 0, 0], [0.0; 2], PEN);
        assert_eq!(g.driver(i), Some(m)); assert_eq!(g.driver(m), None); let l = g.push(K::Locus, [m, i, 0, 0], [0.0; 2], PEN); let mut s = vec![]; g.build(l, &g.eval(), &mut s); assert!(s.len() > 80);
        for q in &s { assert!((dist(q.a, [850.0, 500.0]) - 100.0).abs() < 0.6, "{:?}", q.a); }
        // kéo A thì quỹ tích đi theo
        let d = g.drag(a, [500.0, 1200.0], [0.0; 2]); assert!(g.affected(&d)[l as usize]); let mut s = vec![]; g.build(l, &g.eval(), &mut s); assert!((dist(s[9].a, [500.0, 850.0]) - 100.0).abs() < 0.6);
    }
    #[test] fn locus_breaks_where_the_point_flies_away() {
        // giao điểm chạy ra vô cực: phải tách nhánh, không kéo một vạch ngang bảng
        let mut g = Geo::default(); let (a, b) = (g.point(fr(100.0, 100.0), PEN, true), g.point(fr(500.0, 100.0), PEN, true)); let m = g.push(K::OnSeg, [a, b, 0, 0], [0.3, 0.0], PEN); let (c, d, e) = (g.point(fr(300.0, 400.0), PEN, true), g.point(fr(305.0, 0.0), PEN, true), g.point(fr(301.0, 800.0), PEN, true));
        let x = g.push(K::Inter, [m, c, d, e], [0.0; 2], PEN); let l = g.push(K::Locus, [m, x, 0, 0], [0.0; 2], PEN); let mut s = vec![]; g.build(l, &g.eval(), &mut s); assert!(s.iter().all(|q| q.a[0].is_finite() && dist(q.a, q.b) < 200.0));
    }
    #[test] fn snapping_and_marks() {
        let mut g = shape(T::Tri); let e = g.eval(); let m = [(e[0][0] + e[1][0]) / 2.0, (e[0][1] + e[1][1]) / 2.0];
        assert_eq!(g.snap(&e, [103.0, 404.0], 15.0), Snap::At(0)); assert!(matches!(g.snap(&e, [m[0] + 3.0, m[1] + 4.0], 15.0), Snap::New(K::Mid, ..))); assert!(matches!(g.snap(&e, [900.0, 900.0], 15.0), Snap::New(K::Free, ..)));
        let mut got = vec![]; let q = add(e[0], sub(m, e[0]), 0.15); let q = [q[0], q[1] - 12.0]; for k in [1.0, 2.0, 3.0, 1.0] { assert!(tap(&mut g, T::MarkA, q, 14.0, 0, PEN, &mut got)); assert_eq!(g.n.iter().filter(|n| n.k == K::Angle && n.vis).map(|n| n.f[0]).collect::<Vec<_>>(), vec![k]); }
        assert!(tap(&mut g, T::MarkE, m, 14.0, 0, PEN, &mut got));
    }
    #[test] fn figures_use_the_selected_pen() {
        // đoạn thẳng phải ra đúng nét mà tay viết ra với cùng ô bút
        for kind in 0..5u8 { let pen = Pen { color: 7, base: 5.0, feel: Feel { contrast: 0.6, direction: false, kind } }; let mut g = Geo::default(); make(&mut g, T::Seg, fr(0.0, 0.0), fr(300.0, 300.0), 0, pen);
            let s = g.n.iter().position(|n| n.k == K::Seg).unwrap(); assert_eq!(g.n[s].pen, pen); let mut o = vec![]; g.build(s as u32, &g.eval(), &mut o);
            let hand = stroke_from(&(0..=48).map(|i| Pt { x: i as f32 * 6.25, y: i as f32 * 6.25, p: 0.5 }).collect::<Vec<_>>(), pen.base, pen.feel); near(o[o.len() / 2].r[0], hand[hand.len() / 2].r[0]); assert_eq!(o[o.len() / 2].d, hand[hand.len() / 2].d); }
    }
    #[test] fn dashes_have_gaps() { let mut g = Geo::default(); make(&mut g, T::Seg, fr(0.0, 0.0), fr(300.0, 0.0), 1, PEN); let mut o = vec![]; g.build(2, &g.eval(), &mut o); let gaps = o.windows(2).filter(|w| dist(w[0].b, w[1].a) > 4.0).count(); assert!(gaps > 5, "{gaps}"); }
}
