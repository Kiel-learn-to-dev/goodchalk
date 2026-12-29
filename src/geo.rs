//! Hình sống: mỗi điểm biết nó được dựng từ đâu, kéo một điểm thì phần phụ thuộc chạy theo.
//! Mọi nét đều dựng bằng `Pen` đang chọn, nên hình và chữ viết cùng một loại phấn, màu, cỡ.
use crate::*;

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
}
pub const KS: [K; 22] = [K::Free, K::Mid, K::Inter, K::Foot, K::Tan, K::Rot, K::Apex, K::Side, K::Sum, K::Par, K::OnSeg, K::OnCirc, K::Circum, K::Incenter, K::Centroid, K::Ortho, K::BisFoot, K::Seg, K::Circle, K::Right, K::Angle, K::Tick];
impl K {
    fn arity(self) -> usize { match self { K::Free => 0, K::Rot | K::Apex | K::Side | K::Mid | K::OnSeg | K::OnCirc | K::Seg | K::Circle | K::Tick => 2, K::Inter => 4, _ => 3 } }
    pub fn is_point(self) -> bool { (self as u8) < K::Seg as u8 }
}

/// Nét bút dùng để vẽ: đúng cài đặt của ô bút lúc dựng hình.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pen { pub color: u8, pub base: f32, pub feel: Feel }

#[derive(Clone, Debug)]
pub struct Node { pub k: K, pub i: [u32; 4], pub f: [f32; 2], pub pen: Pen, pub line: u8, pub name: u8, pub item: u32, pub vis: bool }

#[derive(Clone, Debug, Default)]
pub struct Geo { pub n: Vec<Node> }

/// Chỗ bút bắt vào: điểm có sẵn, hoặc điểm mới dựng theo hình.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Snap { At(u32), New(K, [u32; 4], [f32; 2]) }

fn sub(a: P, b: P) -> P { [a[0] - b[0], a[1] - b[1]] }
fn add(a: P, b: P, k: f32) -> P { [a[0] + b[0] * k, a[1] + b[1] * k] }
fn dot(a: P, b: P) -> f32 { a[0] * b[0] + a[1] * b[1] }
fn cross(a: P, b: P) -> f32 { a[0] * b[1] - a[1] * b[0] }
fn len(a: P) -> f32 { a[0].hypot(a[1]) }
fn norm(a: P) -> P { let l = len(a).max(1e-6); [a[0] / l, a[1] / l] }
fn perp(a: P) -> P { [a[1], -a[0]] }
pub fn dist(a: P, b: P) -> f32 { len(sub(a, b)) }
fn cross_pt(a: P, b: P, c: P, d: P) -> P { let (u, v) = (sub(b, a), sub(d, c)); let k = cross(u, v); if k.abs() < 1e-3 * len(u) * len(v) { BAD } else { add(a, u, cross(sub(c, a), v) / k) } }
fn foot(p: P, a: P, b: P) -> P { let u = sub(b, a); add(a, u, dot(sub(p, a), u) / dot(u, u).max(1e-6)) }
fn circum(a: P, b: P, c: P) -> P { let (m, n) = (add(a, sub(b, a), 0.5), add(a, sub(c, a), 0.5)); cross_pt(m, add(m, perp(sub(b, a)), 1.0), n, add(n, perp(sub(c, a)), 1.0)) }

impl Geo {
    /// Toạ độ mọi điểm; điểm không dựng được là NaN.
    pub fn eval(&self) -> Vec<P> {
        let mut o: Vec<P> = Vec::with_capacity(self.n.len());
        for n in &self.n {
            let p = |k: usize| o.get(n.i[k] as usize).copied().unwrap_or(BAD); let f = n.f;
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
                _ => [0.0, 0.0],
            };
            o.push(v);
        }
        o
    }
    pub fn deps(n: &Node) -> &[u32] { &n.i[..n.k.arity()] }
    /// Các nút phải vẽ lại khi những nút đánh dấu thay đổi (cả nhãn của điểm kề).
    pub fn affected(&self, seed: &[u32]) -> Vec<bool> {
        let mut m = vec![false; self.n.len()]; for &s in seed { m[s as usize] = true; }
        for i in 0..self.n.len() { if Self::deps(&self.n[i]).iter().any(|&d| m[d as usize]) { m[i] = true; } }
        for n in &self.n { if n.k == K::Seg && (m[n.i[0] as usize] || m[n.i[1] as usize]) { m[n.i[0] as usize] = true; m[n.i[1] as usize] = true; } }
        m
    }
    /// Các điểm tự do mà nút này phụ thuộc vào.
    pub fn roots(&self, id: u32) -> Vec<u32> {
        let mut m = vec![false; id as usize + 1]; m[id as usize] = true; let mut o = vec![];
        for i in (0..=id as usize).rev() { if m[i] { if self.n[i].k == K::Free { o.push(i as u32); } for &d in Self::deps(&self.n[i]) { m[d as usize] = true; } } }
        o
    }
    pub fn push(&mut self, k: K, i: [u32; 4], f: [f32; 2], pen: Pen) -> u32 {
        // hai điểm dựng giống hệt nhau thì dùng chung
        if k != K::Free { if let Some(q) = self.n.iter().position(|n| n.k == k && n.f == f && n.i[..k.arity()] == i[..k.arity()]) { if !self.n[q].vis { self.n[q].vis = true; self.n[q].pen = pen; self.n[q].item = NONE; } return q as u32; } }
        let dot = Pen { feel: Feel { direction: false, ..pen.feel }, ..pen };
        self.n.push(Node { k, i, f, pen: dot, line: 0, name: 0, item: NONE, vis: true }); self.n.len() as u32 - 1
    }
    pub fn free_name(&self) -> u8 { (b'A'..=b'Z').find(|c| *c != b'O' && *c != b'I' && !self.n.iter().any(|n| n.vis && n.name == *c)).unwrap_or(0) }
    pub fn name(&mut self, id: u32, want: u8) {
        if self.n[id as usize].name != 0 { return; }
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
        let at = |s: &[u32; 2]| (pos[s[0] as usize], pos[s[1] as usize]);
        for (x, a) in segs.iter().enumerate() { for b in &segs[x + 1..] {
            let ((a0, a1), (b0, b1)) = (at(a), at(b)); if dist(cross_pt(a0, a1, b0, b1), p) < rad { return Snap::New(K::Inter, [a[0], a[1], b[0], b[1]], [0.0; 2]); }
        } }
        for s in &segs { let (a, b) = at(s); if dist(add(a, sub(b, a), 0.5), p) < rad { return Snap::New(K::Mid, [s[0], s[1], 0, 0], [0.0; 2]); } }
        if let Some(s) = segs.first() { let (a, b) = at(s); let u = sub(b, a); return Snap::New(K::OnSeg, [s[0], s[1], 0, 0], [(dot(sub(p, a), u) / dot(u, u).max(1e-6)).clamp(0.0, 1.0), 0.0]); }
        if let Some(c) = self.circle_at(pos, p, rad) { let n = &self.n[c as usize]; let o = pos[n.i[0] as usize]; return Snap::New(K::OnCirc, [n.i[0], n.i[1], 0, 0], [(p[1] - o[1]).atan2(p[0] - o[0]), 0.0]); }
        Snap::New(K::Free, [0; 4], p)
    }
    pub fn snap_pos(&self, pos: &[P], s: Snap) -> P {
        match s { Snap::At(i) => pos[i as usize], Snap::New(K::Free, _, f) => f, Snap::New(k, i, f) => { let mut g = Geo { n: self.n.clone() }; let q = g.push(k, i, f, Pen { color: 0, base: 1.0, feel: Feel { contrast: 0.0, direction: false, kind: 0 } }); g.eval()[q as usize] } }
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
        let pos = self.eval(); let n = self.n[id as usize].clone(); let p = |k: usize| pos[n.i[k] as usize]; let m = &mut self.n[id as usize].f;
        match n.k {
            K::Free => *m = to,
            K::Apex => { let u = perp(sub(p(1), p(0))); m[0] = dot(sub(to, add(p(0), sub(p(1), p(0)), 0.5)), u) / dot(u, u).max(1e-6); }
            K::Side => { let u = perp(sub(p(1), p(0))); m[0] = dot(sub(to, p(0)), u) / dot(u, u).max(1e-6); }
            K::Par => { let u = sub(p(2), p(1)); m[0] = dot(sub(to, p(0)), u) / dot(u, u).max(1e-6); }
            K::OnSeg => { let u = sub(p(1), p(0)); m[0] = (dot(sub(to, p(0)), u) / dot(u, u).max(1e-6)).clamp(0.0, 1.0); }
            K::OnCirc => m[0] = (to[1] - p(0)[1]).atan2(to[0] - p(0)[0]),
            _ => { let r = self.roots(id); for &i in &r { let f = &mut self.n[i as usize].f; f[0] += delta[0]; f[1] += delta[1]; } return r; }
        }
        vec![id]
    }

    /// Kiểu nét của một đoạn: 0 liền, 1 đứt, 2 mũi tên (thân liền), 3 chấm, 4 chấm gạch.
    fn style(line: u8) -> u8 { match line { 1 => 1, 3 => 2, 4 => 3, _ => 0 } }
    fn path(pen: Pen, pts: &[P], style: u8, out: &mut Vec<Seg>) {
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
        let n = &self.n[id as usize]; if !n.vis { return; } let p = |k: usize| pos[n.i[k] as usize]; let me = pos[id as usize];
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
            _ => {
                let r = n.pen.base * 1.55 + 1.2; out.push(Seg { a: me, b: me, r: [r, r], d: [1.0, 1.0] });
                if n.name != 0 {
                    // nhãn nằm phía ít cạnh nhất
                    let mut d = [0.0f32; 2];
                    for s in self.n.iter().filter(|s| s.k == K::Seg && s.vis) { for (x, y) in [(0, 1), (1, 0)] { if s.i[x] == id { let u = norm(sub(pos[s.i[y] as usize], me)); if u[0].is_finite() { d = add(d, u, -1.0); } } } }
                    for s in self.n.iter().filter(|s| s.k == K::Circle && s.vis) { let o = pos[s.i[0] as usize]; if s.i[0] != id && (dist(o, me) - dist(o, pos[s.i[1] as usize])).abs() < 1.0 { d = add(d, norm(sub(me, o)), 0.9); } }
                    let d = if len(d) < 0.25 { [-0.75, 0.65] } else { norm(d) }; let h = 30.0; let q = add(me, d, 27.0 + n.pen.base);
                    let w = Pen { base: (n.pen.base * 0.75).clamp(1.2, 4.0), ..n.pen };
                    for l in glyph_lines(n.name as char) { let v: Vec<P> = l.iter().map(|g| [q[0] + (g[0] - 0.4) * h, q[1] + (g[1] - 0.5) * h]).collect(); if v.len() > 6 { Self::path(w, &v, 0, out); } else { for e in v.windows(2) { Self::path(w, e, 0, out); } } }
                }
            }
        }
    }
}

/// Công cụ hình. Nhóm đầu kéo từ điểm này sang điểm kia, nhóm sau chạm lần lượt.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum T { Seg, Circle, Tri, Iso, Equi, RightTri, Square, Rect, Rhomb, Para, Trap, Hexa, Circle3, Tangent, Perp, Parallel, Mid, Alt, Med, Bis, InC, OutC, MarkR, MarkA, MarkE, Move }
impl T { pub fn drags(self) -> bool { (self as u8) < T::Circle3 as u8 } }

/// Dựng một hình kéo từ `a` tới `b`.
pub fn make(g: &mut Geo, t: T, a: Snap, b: Snap, line: u8, pen: Pen) {
    use std::f32::consts::*; let z = [0.0; 2];
    let named = !matches!(t, T::Circle); let a = g.point(a, pen, false); if t == T::Circle { g.name(a, b'O'); } else if named { g.name(a, 0); }
    let b = g.point(b, pen, named); if a == b { return; }
    let ring = |g: &mut Geo, v: &[u32]| { for i in 0..v.len() { g.name(v[i], 0); } for i in 0..v.len() { g.seg(v[i], v[(i + 1) % v.len()], line, pen); } };
    match t {
        T::Seg => { g.seg(a, b, line, pen); }
        T::Circle => { let c = g.push(K::Circle, [a, b, 0, 0], z, pen); g.n[c as usize].line = line; if g.n[b as usize].k == K::Free && g.n[b as usize].name == 0 && !g.n.iter().any(|n| n.k == K::Seg && n.i[..2].contains(&b)) { g.n[b as usize].vis = false; } }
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

/// Xử lý một lần chạm của công cụ chạm. `got` giữ các điểm đã chọn. Trả về true nếu hình thay đổi.
pub fn tap(g: &mut Geo, t: T, p: P, rad: f32, line: u8, pen: Pen, got: &mut Vec<u32>) -> bool {
    let pos = g.eval(); let z = [0.0; 2]; let s = g.snap(&pos, p, rad);
    let need_pt = |g: &mut Geo, got: &mut Vec<u32>| { let i = g.point(s, pen, true); got.push(i); };
    let mark = |g: &mut Geo, a: u32, v: u32, b: u32| { let pos = g.eval(); if dist(pos[a as usize], pos[v as usize]) > 1.0 && dist(pos[b as usize], pos[v as usize]) > 1.0 { g.push(K::Right, [a, v, b, 0], z, pen); } };
    match t {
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
