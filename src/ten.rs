//! Tên điểm viết tay: chữ viết cạnh một đỉnh hay một cạnh thì đi theo đỉnh, cạnh đó khi hình xoay, dời hay bị kéo.
//! Chữ chỉ dời chỗ, không nghiêng theo hình. Dấu bằng nhau, dấu góc vẽ tay thì xoay theo hình.
use std::rc::Rc;
use crate::{dist_seg, dong::Cung, geo::*, Board, Rect, NEN, MARKER};

/// Chỗ chữ gắn vào.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Neo { /// một điểm của hình sống
    Dinh(u32), /// chỗ `t` trên đoạn nối hai điểm của hình sống
    Canh(u32, u32, f32), /// một chỗ trên nét vẽ tay
    Net }
#[derive(Clone, Debug)]
pub struct Ten { pub ids: Vec<u32>, pub neo: Neo, /// chỗ gắn, tâm chữ, nửa bề rộng và bề cao
    v: P, c: P, half: P, /// khoảng hở từ chỗ gắn tới chữ
    ho: f32, /// ban đầu chữ không đè nét nào
    thoang: bool, /// dấu vẽ trên hình, phải xoay theo
    dau: bool }

type Doan = (P, P);
fn bd(r: &Rect) -> P { [r.x1 - r.x0, r.y1 - r.y0] }
fn hop(r: &Rect) -> [f32; 4] { [r.x0, r.y0, r.x1, r.y1] }
/// Khoảng cách từ điểm tới hộp có tâm `c`.
fn toi_hop(p: P, c: P, h: P) -> f32 { let d = [((p[0] - c[0]).abs() - h[0]).max(0.0), ((p[1] - c[1]).abs() - h[1]).max(0.0)]; d[0].hypot(d[1]) }
/// Đoạn thẳng có chạm hộp không.
pub(crate) fn cham(a: P, b: P, c: P, h: P) -> bool {
    let (mut s, mut t) = (0.0f32, 1.0f32); for i in 0..2 { let d = b[i] - a[i]; let (lo, hi) = (c[i] - h[i] - a[i], c[i] + h[i] - a[i]); if d.abs() < 1e-6 { if lo > 0.0 || hi < 0.0 { return false; } continue; } let (x, y) = (lo / d, hi / d); s = s.max(x.min(y)); t = t.min(x.max(y)); } s <= t
}
fn cat(a: Doan, b: Doan) -> bool { let s = |p: P, q: P, r: P| cross(sub(q, p), sub(r, p)); s(a.0, a.1, b.0) * s(a.0, a.1, b.1) < 0.0 && s(b.0, b.1, a.0) * s(b.0, b.1, a.1) < 0.0 }
fn quay(p: P, a: f32) -> P { let (s, c) = a.sin_cos(); [p[0] * c - p[1] * s, p[0] * s + p[1] * c] }
fn goc(a: P, b: P) -> f32 { cross(a, b).atan2(dot(a, b)) }

/// Tìm chỗ đặt chữ quanh `v` theo hướng `u`, không đè lên đoạn nào; không còn chỗ thì giữ hướng cũ.
pub(crate) fn dat_cho(v: P, u: P, half: P, ho: f32, ob: &[Doan]) -> P {
    let gan: Vec<&Doan> = ob.iter().filter(|q| dist_seg(v, q.0, q.1) < 2.2 * (half[0].hypot(half[1]) + ho) + 12.0).collect(); let h = [half[0] + 3.0, half[1] + 3.0];
    let tam = |u: P, ho: f32| { let (mut a, mut b) = (0.0f32, half[0].hypot(half[1]) + ho + 1.0); for _ in 0..18 { let m = (a + b) / 2.0; if toi_hop(v, add(v, u, m), half) < ho { a = m; } else { b = m; } } add(v, u, b) };
    for ho in [ho, 9.0, 17.0, 27.0] { for i in 0..25i32 { let a = ((i + 1) / 2) as f32 * if i % 2 == 0 { 1.0 } else { -1.0 } * std::f32::consts::PI / 12.0; let c = tam(quay(u, a), ho); if !gan.iter().any(|q| cham(q.0, q.1, c, h)) { return c; } } }
    tam(u, ho)
}

/// Các nét của hình sống mà chữ phải né: cạnh, đường tròn, dấu góc. Chỉ lấy phần dính tới những nút `d`.
pub fn net_hinh(g: &Geo, pos: &[P], d: &[bool]) -> Vec<Doan> {
    let mut o = vec![]; for (i, n) in g.n.iter().enumerate() {
        if !n.vis { continue; } if n.k == K::Seg { let (a, b) = (n.i[0] as usize, n.i[1] as usize); if (d[i] || d[a] || d[b]) && pos[a][0].is_finite() && pos[b][0].is_finite() { o.push((pos[a], pos[b])); } }
        else if (d[i] || n.k == K::Axes) && matches!(n.k, K::Circle | K::Axes | K::Right | K::Angle | K::Tick | K::Round | K::Cut | K::Half | K::Conic | K::Ln3 | K::Ax3 | K::Func) { let mut v = vec![]; g.build(i as u32, pos, &mut v); o.extend(v.iter().map(|q| (q.a, q.b))); }
    } o
}
/// Hướng trống quanh một đỉnh: giữa khe rộng nhất giữa các cạnh.
fn huong(g: &Geo, pos: &[P], id: u32) -> Option<P> { let d = g.phia_trong(id, pos); (len(d) > 0.2).then(|| norm(d)) }

/// Vị trí của chỗ gắn trên hình.
fn vi_tri(g: &Geo, pos: &[P], n: Neo) -> Option<P> { let co = |i: u32| g.n.get(i as usize).is_some_and(|n| n.k.is_point() && (n.vis || g.tip(i))) && pos[i as usize][0].is_finite(); match n { Neo::Dinh(i) if co(i) => Some(pos[i as usize]), Neo::Canh(i, j, t) if co(i) && co(j) => Some(add(pos[i as usize], sub(pos[j as usize], pos[i as usize]), t)), _ => None } }
/// Một cụm nét viết tay.
struct Cum { ids: Vec<u32>, r: Rect }
/// Những chữ viết tay thuộc về hình: `d` là các nút hình sống sắp đổi, `net` là các nét vẽ tay sắp xoay cùng.
pub fn tim(b: &Board, g: &Geo, d: &[bool], net: &[u32]) -> Vec<Ten> {
    let pos = g.eval(); let hinh: std::collections::HashSet<u32> = g.n.iter().filter(|n| n.item != NONE).map(|n| n.item).collect();
    // hình vẽ tay là nét dài; nét ngắn là chữ
    let to: Vec<u32> = net.iter().copied().filter(|i| { let s = &b.strokes[*i as usize]; let z = bd(&s.bbox); s.img == NONE && s.kind < MARKER && !hinh.contains(i) && z[0].max(z[1]) > 130.0 }).collect();
    // đầu đoạn thẳng, vectơ là đỉnh dù chấm của nó đang ẩn
    let mut dung = vec![false; g.n.len()]; let mut dau_doan = dung.clone(); for n in &g.n { if n.vis && n.k == K::Seg { for i in &n.i[..2] { dau_doan[*i as usize] = true; } } if n.vis && !n.k.is_point() { for &i in Geo::deps(n) { if g.n[i as usize].k.is_point() { dung[i as usize] = true; } } } }
    let dinh: Vec<u32> = (0..g.n.len() as u32).filter(|&i| { let n = &g.n[i as usize]; (n.vis || dau_doan[i as usize]) && n.k.is_point() && pos[i as usize][0].is_finite() && (dung[i as usize] || n.name != 0 || !g.tip(i)) }).collect();
    let mut kv = Rect::EMPTY; for &i in &dinh { if d.get(i as usize) == Some(&true) { let p = pos[i as usize]; kv.join(&Rect { x0: p[0], y0: p[1], x1: p[0], y1: p[1] }); } } for i in &to { kv.join(&b.strokes[*i as usize].bbox); } if kv.is_empty() { return vec![]; }
    let kv = Rect { x0: kv.x0 - 420.0, y0: kv.y0 - 260.0, x1: kv.x1 + 420.0, y1: kv.y1 + 260.0 }; let mut q = vec![]; b.query(&kv, &mut q); let mut nho: Vec<(u32, Rect)> = vec![]; let mut hang: Vec<Rect> = vec![];
    for i in q { let s = &b.strokes[i as usize]; if s.img != NONE || s.kind >= MARKER || s.kind == NEN || s.count == 0 || hinh.contains(&i) || to.contains(&i) { continue; } let r = b.khung(i); let z = bd(&r); if z[0] <= 100.0 && z[1] <= 110.0 { nho.push((i, r)); } else if (25.0..=110.0).contains(&z[1]) { hang.push(r); } }
    // chữ đã theo hình từ lần trước thì vẫn thuộc đỉnh cũ, dù lúc này hai đỉnh trùng nhau
    let quen: Vec<(Rc<Vec<u32>>, Neo)> = { let mut o: Vec<(Rc<Vec<u32>>, Neo)> = vec![]; for (i, _) in &nho { if let Some(q) = b.ten.get(i) { if !o.iter().any(|p| Rc::ptr_eq(&p.0, &q.0)) && q.0.iter().all(|i| b.strokes[*i as usize].alive) { let mut r = Rect::EMPTY; for i in q.0.iter() { r.join(&b.khung(*i)); } let z = bd(&r); if vi_tri(g, &pos, q.1).is_some_and(|v| toi_hop(v, [(r.x0 + r.x1) / 2.0, (r.y0 + r.y1) / 2.0], [z[0] / 2.0, z[1] / 2.0]) < 60.0) { o.push(q.clone()); } } } } o };
    nho.retain(|q| !quen.iter().any(|w| w.0.contains(&q.0)));
    // viết thêm dấu phẩy hay chỉ số vào tên cũ
    let quen: Vec<(Vec<u32>, Neo)> = quen.into_iter().map(|q| { let mut v = q.0.to_vec(); let mut r = Rect::EMPTY; for i in &v { r.join(&b.khung(*i)); } nho.retain(|(i, s)| { let z = bd(s); let them = z[0].max(z[1]) < 26.0 && s.x0 > r.x0 && s.x0 - r.x1 < 10.0 && s.y0 < r.y1 + 6.0 && s.y1 > r.y0 - 10.0; if them { v.push(*i); } !them }); (v, q.1) }).collect();
    // gom nét thành chữ
    nho.sort_by(|a, c| a.1.x0.total_cmp(&c.1.x0)); let n = nho.len(); let mut u: Vec<usize> = (0..n).collect(); fn root(u: &mut [usize], mut i: usize) -> usize { while u[i] != i { u[i] = u[u[i]]; i = u[i]; } i }
    for i in 0..n { for j in i + 1..n { let (a, c) = (nho[i].1, nho[j].1); if c.x0 - a.x0 > 140.0 { break; } let h = bd(&a)[1].max(bd(&c)[1]).clamp(26.0, 80.0); if c.x0.max(a.x0) - c.x1.min(a.x1) < 0.3 * h && a.y0.max(c.y0) - a.y1.min(c.y1) < 0.22 * h { let (x, y) = (root(&mut u, i), root(&mut u, j)); u[x] = y; } } }
    let mut m: std::collections::BTreeMap<usize, Cum> = Default::default(); for i in 0..n { let k = root(&mut u, i); let c = m.entry(k).or_insert(Cum { ids: vec![], r: Rect::EMPTY }); c.ids.push(nho[i].0); c.r.join(&nho[i].1); } let mut cum: Vec<Cum> = m.into_values().collect(); let moi = cum.len(); for q in &quen { let mut r = Rect::EMPTY; for i in q.0.iter() { r.join(&b.khung(*i)); } cum.push(Cum { ids: q.0.clone(), r }); }
    let ob = net_hinh(g, &pos, &vec![true; g.n.len()]); let ve: Vec<Doan> = to.iter().flat_map(|i| b.net(*i).iter().map(|s| (s.a, s.b))).collect();
    let canh: Vec<(u32, u32)> = g.n.iter().filter(|n| n.vis && n.k == K::Seg && pos[n.i[0] as usize][0].is_finite() && pos[n.i[1] as usize][0].is_finite()).map(|n| (n.i[0], n.i[1])).collect(); let mut o = vec![];
    // chỗ gần nhất: đỉnh được ưu tiên hơn cạnh
    let neo = |r: &Rect| -> Option<(f32, Neo, P)> {
        let (c, z) = ([(r.x0 + r.x1) / 2.0, (r.y0 + r.y1) / 2.0], bd(r)); let half = [z[0] / 2.0, z[1] / 2.0]; let voi = 45.0f32.max(0.7 * z[1]); let mut best: Option<(f32, Neo, P)> = None; let mut them = |k: f32, n: Neo, p: P| if best.is_none_or(|q| k < q.0) { best = Some((k, n, p)); };
        for &i in &dinh { let p = pos[i as usize]; let k = toi_hop(p, c, half); if k < voi { them(k + 0.05 * dist(p, c), Neo::Dinh(i), p); } }
        if best.is_some() { return best; }
        let mut them = |k: f32, n: Neo, p: P| if best.is_none_or(|q| k < q.0) { best = Some((k, n, p)); };
        for &(i, j) in &canh { let (p, q) = (pos[i as usize], pos[j as usize]); let l = dist(p, q); if l < 1.0 { continue; } let t = (dot(sub(c, p), sub(q, p)) / (l * l)).clamp(0.0, 1.0); let f = add(p, sub(q, p), t); let k = toi_hop(f, c, half); if k < 26.0 { them(k + 0.05 * dist(f, c) + 18.0, Neo::Canh(i, j, t), f); } }
        let mut gn = (1e9f32, c); for s in &ve { let f = { let v = sub(s.1, s.0); let l = dot(v, v); if l < 1e-6 { s.0 } else { add(s.0, v, (dot(sub(c, s.0), v) / l).clamp(0.0, 1.0)) } }; let k = toi_hop(f, c, half) + 0.05 * dist(f, c); if k < gn.0 { gn = (k, f); } } if gn.0 < voi { them(gn.0 + 4.0, Neo::Net, gn.1); }
        best
    };
    for (k, w) in cum.iter().enumerate() {
        let quen = (k >= moi).then(|| quen[k - moi].1);
        let z = bd(&w.r); if quen.is_none() && (z[1] > 110.0 || z[0] > 100.0 || z[0] > 1.7 * z[1].max(34.0) || z[0].max(z[1]) < 3.0) { continue; } let Some((ne, v)) = (match quen { Some(n) => vi_tri(g, &pos, n).map(|v| (n, v)), None => neo(&w.r).map(|q| (q.1, q.2)) }) else { continue };
        if !match ne { Neo::Dinh(i) => d.get(i as usize) == Some(&true), Neo::Canh(i, j, _) => d.get(i as usize) == Some(&true) || d.get(j as usize) == Some(&true), Neo::Net => true } { continue; }
        // còn chữ khác cùng hàng ngay bên cạnh thì đây là một dòng lời giải, trừ khi chữ kia là tên của đỉnh khác
        let h = z[1].max(26.0); let canh_hang = |r: &Rect| { let (a, c) = (hop(&w.r), hop(r)); a[3].min(c[3]) - a[1].max(c[1]) >= 0.35 * z[1].min(c[3] - c[1]) && a[0].max(c[0]) - a[2].min(c[2]) < 1.4 * h.max((c[3] - c[1]).min(70.0)) };
        if quen.is_none() && (hang.iter().any(|r| canh_hang(r)) || cum[..moi].iter().enumerate().any(|(j, q)| j != k && canh_hang(&q.r) && match (ne, neo(&q.r)) { (_, None) => true, (Neo::Net, Some((_, Neo::Net, p))) => dist(p, v) < 1.2 * h, (_, Some((_, n, _))) => n == ne })) { continue; }
        let c = [(w.r.x0 + w.r.x1) / 2.0, (w.r.y0 + w.r.y1) / 2.0]; let half = [z[0] / 2.0, z[1] / 2.0]; let thoang = !ob.iter().chain(&ve).any(|q| cham(q.0, q.1, c, half));
        // dấu bằng nhau cắt ngang cạnh, dấu góc nối hai cạnh: thuộc về hình
        let dau = !thoang && w.ids.iter().all(|i| { let s = b.net(*i); let (p, q) = (s[0].a, s[s.len() - 1].b); let dai: f32 = s.iter().map(|s| dist(s.a, s.b)).sum(); let gan = |p: P| ob.iter().chain(&ve).any(|q| dist_seg(p, q.0, q.1) < 8.0); (dai < 1.12 * dist(p, q) && ob.iter().chain(&ve).any(|r| cat((p, q), *r))) || (dist(p, q) > 10.0 && gan(p) && gan(q)) });
        // dấu bằng, dấu trừ đứng một mình là đầu dòng lời giải, không phải tên
        if !dau && z[1] < 0.55 * z[0] { continue; }
        o.push(Ten { ids: w.ids.clone(), neo: ne, v, c, half, ho: toi_hop(v, c, half), thoang, dau });
    }
    o
}
impl Ten {
    /// Chỗ mới của chữ khi hình đổi từ `g0` sang `g`. `m` là phép xoay của các nét vẽ tay, `ob` là các nét phải né.
    pub fn theo(&self, (g0, p0): (&Geo, &[P]), (g, p1): (&Geo, &[P]), m: &Cung, ob: &[Doan]) -> Cung {
        let yen = Cung { c: [0.0; 2], a: 0.0, d: [0.0; 2] }; let (v, a) = match self.neo {
            Neo::Dinh(i) => (p1[i as usize], match (huong(g0, p0, i), huong(g, p1, i)) { (Some(a), Some(b)) => goc(a, b), _ => 0.0 }),
            Neo::Canh(i, j, t) => { let (i, j) = (i as usize, j as usize); (add(p1[i], sub(p1[j], p1[i]), t), goc(sub(p0[j], p0[i]), sub(p1[j], p1[i]))) }
            Neo::Net => (m.at(self.v), m.a) };
        if !v[0].is_finite() || !v[1].is_finite() || !a.is_finite() { return yen; } if dist(v, self.v) < 0.01 && a.abs() < 1e-3 { return yen; }
        if self.dau { return Cung { c: self.v, a, d: sub(v, self.v) }; }
        let u = quay(sub(self.c, self.v), a); let c = if self.ho < 0.5 || len(u) < 1.0 { add(v, u, 1.0) } else { dat_cho(v, norm(u), self.half, self.ho, if self.thoang || a.abs() > 0.02 { ob } else { &[] }) };
        Cung { d: sub(c, self.c), ..yen }
    }
}
/// Chỗ mới của mọi chữ trong `t`; `net` là các nét vẽ tay xoay cùng theo `m`.
pub fn dat(b: &Board, t: &[Ten], g0: &Geo, g: &Geo, d: &[bool], m: &Cung, net: &[u32]) -> Vec<Cung> {
    if t.is_empty() { return vec![]; } let (p0, p1) = (g0.eval(), g.eval()); let mut ob = net_hinh(g, &p1, d);
    for i in net { if t.iter().any(|t| t.ids.contains(i)) { continue; } let s = &b.strokes[*i as usize]; let z = bd(&s.bbox); if s.img == NONE && z[0].max(z[1]) > 130.0 && !g0.n.iter().any(|n| n.item == *i) { ob.extend(b.net(*i).iter().map(|s| (m.at(s.a), m.at(s.b)))); } }
    t.iter().map(|t| { let c = t.theo((g0, &p0), (g, &p1), m, &ob); if !t.dau { let q = c.at(t.c); let h = t.half; let k = |x: f32, y: f32| [q[0] + x * h[0], q[1] + y * h[1]]; let v = [k(-1.0, -1.0), k(1.0, -1.0), k(1.0, 1.0), k(-1.0, 1.0)]; for i in 0..4 { ob.push((v[i], v[(i + 1) % 4])); } } c }).collect()
}
impl Board {
    /// Khung thật của nét, bỏ phần nới thêm khi tìm kiếm.
    fn khung(&self, i: u32) -> Rect { let mut r = Rect::EMPTY; for g in self.net(i) { for p in [g.a, g.b] { r.join(&Rect { x0: p[0], y0: p[1], x1: p[0], y1: p[1] }); } } r }
    /// Dời chữ theo hình, ghi vào bước hoàn tác `op`. Trả về (nét mới, vùng vẽ lại).
    pub fn doi_ten(&mut self, t: &[Ten], v: &[Cung], op: &mut crate::Op) -> (Vec<u32>, Vec<Rect>) {
        let (mut o, mut r) = (vec![], vec![]); for (t, m) in t.iter().zip(v) { let n0 = o.len(); for &i in &t.ids { if !self.strokes[i as usize].alive { continue; } if m.a == 0.0 && m.d == [0.0; 2] { o.push(i); continue; } let (c, k) = (self.strokes[i as usize].color, self.strokes[i as usize].kind); let s: Vec<crate::Seg> = self.net(i).iter().map(|g| crate::Seg { a: m.at(g.a), b: m.at(g.b), ..*g }).collect(); r.push(self.hide(i)); op.off.push(i); let n = self.put(c, k, &s, None); r.push(self.strokes[n as usize].bbox); op.on.push(n); o.push(n); } if t.neo != Neo::Net { for ids in [t.ids.clone(), o[n0..].to_vec()] { let q = Rc::new(ids); for i in q.iter() { self.ten.insert(*i, (q.clone(), t.neo)); } } } } (o, r)
    }
}

#[cfg(test)]
mod tests {
    use super::*; use crate::{glyph_lines, sample_line, stroke_from, Feel, Op, Rng, Seg, Xf};
    const F: Feel = Feel { contrast: 0.5, direction: false, kind: 0 };
    const PEN: Pen = Pen { color: 0, base: 3.0, feel: F };
    fn fr(x: f32, y: f32) -> Snap { Snap::New(K::Free, [0; 4], [x, y]) }
    /// Viết tay chữ `t`, chữ đầu có tâm tại `p`.
    fn viet(b: &mut Board, t: &str, p: P, h: f32) -> Vec<u32> { let mut r = Rng(7); let mut o = vec![]; let mut x = p[0] - 0.4 * h; for c in t.chars() { if c != ' ' { for l in glyph_lines(c) { let s = stroke_from(&sample_line(&l, [x, p[1] - h / 2.0], h, &mut r), 2.5, F); o.push(b.add(0, 0, &s)); } } x += h * 0.95; } o }
    fn net(b: &mut Board, v: &[P]) -> u32 { let s: Vec<Seg> = v.windows(2).map(|w| Seg { a: w[0], b: w[1], r: [2.0; 2], d: [1.0; 2] }).collect(); b.add(0, 0, &s) }
    fn song(b: &Board) -> Vec<u32> { (0..b.strokes.len() as u32).filter(|&i| b.strokes[i as usize].alive).collect() }
    fn tam(b: &Board, v: &[u32]) -> P { let mut r = Rect::EMPTY; for i in v { r.join(&b.khung(*i)); } [(r.x0 + r.x1) / 2.0, (r.y0 + r.y1) / 2.0] }
    fn hinh(t: T) -> Board { let mut b = Board::default(); let mut g = Geo::default(); make(&mut g, t, fr(900.0, 900.0), fr(1300.0, 1220.0), 0, PEN); b.set_geo(g, &[], Op::default()); b }
    /// Các đỉnh có cạnh đi qua, và phía trống của từng đỉnh.
    fn dinh(b: &Board) -> Vec<(u32, P, P)> { let g = &b.geo; let p = g.eval(); let mut v: Vec<(u32, P, P)> = vec![]; for i in 0..g.n.len() as u32 { if g.n[i as usize].vis && g.n[i as usize].k.is_point() && g.tip(i) && v.iter().all(|q| dist(q.1, p[i as usize]) > 110.0) { v.push((i, p[i as usize], norm(g.phia_trong(i, &p)))); } } v }
    fn ghi_ten(b: &mut Board) -> Vec<(u32, Vec<u32>)> { let d = dinh(b); d.iter().zip("ABCDMNHK".chars()).map(|(q, c)| (q.0, viet(b, &c.to_string(), add(q.1, q.2, 42.0), 34.0))).collect() }
    const LOAI: [T; 13] = [T::Seg, T::Tri, T::RightTri, T::Square, T::Rect, T::Para, T::Hexa, T::Pyr3, T::Pyr4, T::Prism, T::Box, T::Cube, T::Tetra];
    fn cu() -> Vec<(T, Board, Vec<(u32, Vec<u32>)>)> { set_auto_name(false); LOAI.iter().map(|&t| { let mut b = hinh(t); let v = ghi_ten(&mut b); (t, b, v) }).collect() }

    #[test] fn every_handwritten_name_is_tied_to_its_own_vertex() {
        for (t, b, v) in cu() { let g = b.geo.clone(); let k = tim(&b, &g, &vec![true; g.n.len()], &[]); assert_eq!(k.len(), v.len(), "{t:?}"); for (i, ids) in &v { let q = k.iter().find(|q| ids.iter().all(|i| q.ids.contains(i))).unwrap(); assert_eq!((q.neo, q.ids.len()), (Neo::Dinh(*i), ids.len()), "{t:?}"); } }
    }
    #[test] fn names_turn_with_the_figure_but_stay_upright() {
        for (t, _, v) in cu() { for goc in [0.3f32, 0.9, 1.57, 2.5, -2.0, 3.1] {
            let mut b = hinh(t); ghi_ten(&mut b); let g0 = b.geo.clone(); let geo: Vec<u32> = g0.n.iter().filter(|n| n.item != NONE && n.vis).map(|n| n.item).collect(); let mot = &geo[geo.len() - 1..]; // chỉ chạm vào một nét của hình, không khoanh chữ
            let d = g0.affected(&g0.roots(b.node_of(mot[0]).unwrap())); let k = tim(&b, &g0, &d, &geo); let mut ids = geo.clone(); ids.extend(k.iter().flat_map(|t| t.ids.clone())); let cu: Vec<Vec<Seg>> = k[0].ids.iter().map(|i| b.net(*i).to_vec()).collect();
            let truoc = song(&b); let (moi, _) = b.xoay(&ids, [1100.0, 1060.0], goc, &k, &[]); let p = b.geo.eval(); assert_eq!(b.alive, truoc.len(), "{t:?}");
            // chữ không nghiêng, không đổi cỡ
            for (s, i) in cu.iter().zip(&moi) { let n = b.net(*i); let d = sub(n[0].a, s[0].a); assert!(s.iter().zip(n).all(|(a, c)| dist(sub(c.b, a.b), d) < 0.01), "{t:?}"); }
            let mut at = 0; for q in &k { let m = &moi[at..at + q.ids.len()]; at += q.ids.len(); let c = tam(&b, m); let Neo::Dinh(i) = q.neo else { panic!() }; let l = dist(c, p[i as usize]); assert!(l < 85.0, "{t:?} {goc}: {l}"); assert!(p.iter().enumerate().all(|(j, r)| !v.iter().any(|w| w.0 == j as u32) || dist(*r, c) > l - 0.1), "{t:?}: gần đỉnh khác hơn");
                let ob = net_hinh(&b.geo, &p, &vec![true; p.len()]); if q.thoang { assert!(!ob.iter().any(|s| cham(s.0, s.1, c, q.half)), "{t:?} {goc}: đè lên cạnh"); } }
            b.undo(); assert_eq!(song(&b), truoc, "{t:?}");
        } }
    }
    #[test] fn names_follow_dragged_vertices_and_spinning_solids() {
        for (t, b0, _) in cu() { let g0 = b0.geo.clone(); let mut r = Rng(5); let nut: Vec<u32> = (0..g0.n.len() as u32).filter(|&i| matches!(g0.n[i as usize].k, K::Free | K::Base)).collect();
            for lan in 0..12 { let mut b = hinh(t); ghi_ten(&mut b); let id = nut[lan % nut.len()]; let mut g = (*g0).clone(); let w = [700.0 + 800.0 * r.f(), 700.0 + 700.0 * r.f()]; let e = g.drag(id, w, [300.0 * r.f() - 150.0, 200.0 * r.f() - 100.0]); let d = g0.affected(&e); let k = tim(&b, &g0, &d, &[]); let m = dat(&b, &k, &g0, &g, &d, &Cung { c: [0.0; 2], a: 0.0, d: [0.0; 2] }, &[]); let mut op = Op::default(); let n = b.alive; b.doi_ten(&k, &m, &mut op); b.set_geo(g, &d, op); let p = b.geo.eval(); assert_eq!(b.alive, n);
                for (q, m) in k.iter().zip(&m) { let Neo::Dinh(i) = q.neo else { panic!("{t:?}") }; if !p[i as usize][0].is_finite() { continue; } assert!(dist(m.at(q.c), p[i as usize]) < 85.0, "{t:?}"); } } }
    }
    #[test] fn many_turns_in_a_row_never_lose_a_name() {
        for (t, mut b, v) in cu() { let mut r = Rng(9); let goc = b.geo.n.iter().position(|n| n.k == K::Base).unwrap_or(1) as u32; for lan in 0..60 { let g0 = b.geo.clone(); let mut g = (*g0).clone(); let e = if g.n[goc as usize].k == K::Base { g.drag(goc, [0.0; 2], [400.0 * r.f() - 200.0, 160.0 * r.f() - 80.0]) } else { let a = 6.28 * r.f(); let o = g0.eval()[0]; g.drag(goc, [o[0] + 420.0 * a.cos(), o[1] + 420.0 * a.sin()], [0.0; 2]) }; let d = g0.affected(&e); let k = tim(&b, &g0, &d, &[]); assert_eq!(k.len(), v.iter().filter(|q| d[q.0 as usize]).count(), "{t:?} lần {lan}"); let m = dat(&b, &k, &g0, &g, &d, &Cung { c: [0.0; 2], a: 0.0, d: [0.0; 2] }, &[]); let mut op = Op::default(); b.doi_ten(&k, &m, &mut op); b.set_geo(g, &d, op); } }
    }
    #[test] fn a_prime_added_later_joins_the_name() {
        set_auto_name(false); let mut b = hinh(T::Tri); ghi_ten(&mut b); let g0 = b.geo.clone(); let d = vec![true; g0.n.len()]; let mut g = (*g0).clone(); g.drag(0, [820.0, 960.0], [0.0; 2]); let k = tim(&b, &g0, &d, &[]); let n = k.len(); let i = k.iter().position(|q| q.neo == Neo::Dinh(0)).unwrap(); let cu = k[i].ids.len(); let m = dat(&b, &k, &g0, &g, &d, &Cung { c: [0.0; 2], a: 0.0, d: [0.0; 2] }, &[]); let mut op = Op::default(); let moi = b.doi_ten(&k, &m, &mut op).0; b.set_geo(g, &d, op);
        let at: usize = k[..i].iter().map(|q| q.ids.len()).sum(); let mut r = Rect::EMPTY; for j in &moi[at..at + cu] { r.join(&b.khung(*j)); } net(&mut b, &[[r.x1 + 4.0, r.y0 - 3.0], [r.x1 + 2.0, r.y0 + 7.0]]); let g = b.geo.clone(); let k = tim(&b, &g, &d, &[]); assert_eq!(k.len(), n); assert_eq!(k.iter().find(|q| q.neo == Neo::Dinh(0)).unwrap().ids.len(), cu + 1);
    }
    #[test] fn names_beside_a_plane_vector_follow() {
        set_auto_name(false); let mut b = Board::default(); let mut g = Geo::default(); make(&mut g, T::Axes, fr(600.0, 400.0), fr(1500.0, 1200.0), 0, PEN); let pos = g.eval(); let ax = g.n.iter().position(|n| n.k == K::Axes).unwrap() as u32; let o = pos[ax as usize]; let q = |x: f32, y: f32| Snap::New(K::Grid, [ax, 0, 0, 0], [x, y]);
        make(&mut g, T::OVec, q(1.0, 1.0), q(4.0, 3.5), 0, PEN); b.set_geo(g, &[], Op::default()); viet(&mut b, "A", [o[0] + 82.0, o[1] - 15.0], 40.0); viet(&mut b, "B", [o[0] + 260.0, o[1] - 200.0], 40.0); let g = b.geo.clone(); let k = tim(&b, &g, &vec![true; g.n.len()], &[]); assert_eq!(k.len(), 2, "{k:?}"); assert!(k.iter().all(|k| matches!(k.neo, Neo::Dinh(_))));
    }
    #[test] fn a_full_page_does_not_slow_the_drag() {
        set_auto_name(false); let mut b = hinh(T::Cube); ghi_ten(&mut b); crate::fill(&mut b, 3000, 60.0, F); let g = b.geo.clone(); let d = vec![true; g.n.len()]; let t = std::time::Instant::now(); let k = tim(&b, &g, &d, &[]); let a = t.elapsed().as_millis(); let t = std::time::Instant::now(); let mut h = (*g).clone(); let i = h.n.iter().position(|n| n.k == K::Base).unwrap() as u32; h.drag(i, [0.0; 2], [90.0, 20.0]); for _ in 0..20 { dat(&b, &k, &g, &h, &d, &Cung { c: [0.0; 2], a: 0.0, d: [0.0; 2] }, &[]); } let c = t.elapsed().as_millis() / 20; println!("tìm {a} ms, mỗi khung {c} ms, {} chữ", k.len()); assert!(a < 1500 && c < 60);
    }
    #[test] fn dragging_nothing_moves_nothing() { for (t, b, _) in cu() { let g = b.geo.clone(); let d = vec![true; g.n.len()]; let k = tim(&b, &g, &d, &[]); for m in dat(&b, &k, &g, &g, &d, &Cung { c: [0.0; 2], a: 0.0, d: [0.0; 2] }, &[]) { assert_eq!(m.d, [0.0; 2], "{t:?}"); } } }
    #[test] fn solutions_beside_the_figure_stay() {
        set_auto_name(false); for t in [T::Tri, T::Square, T::Pyr4] { let mut b = hinh(t); let q = dinh(&b); let g = b.geo.clone(); let d = vec![true; g.n.len()]; let phai = q.iter().map(|q| q.1[0]).fold(0.0, f32::max);
            // lời giải nhiều dòng, sát mép phải của hình, và một dòng ngay trên hình
            for (i, l) in ["AB = 3a", "x + 2 = 5", "S = 2AB", "= 12", "M = 3"].iter().enumerate() { viet(&mut b, l, [phai + 55.0, 900.0 + 80.0 * i as f32], 36.0); } let y = q.iter().map(|q| q.1[1]).fold(1e9, f32::min); viet(&mut b, "ABC 3 = A + B", [850.0, y - 50.0], 36.0);
            let k = tim(&b, &g, &d, &[]); assert!(k.is_empty(), "{t:?}: {:?}", k.iter().map(|k| (k.c, k.neo)).collect::<Vec<_>>()); }
    }
    #[test] fn hand_drawn_figures_carry_their_names_too() {
        let mut b = Board::default(); let v = [[900.0, 900.0], [1300.0, 900.0], [1050.0, 600.0], [900.0, 900.0]]; let i = net(&mut b, &v); let a = viet(&mut b, "A", [865.0, 925.0], 34.0); let c = viet(&mut b, "C", [1050.0, 565.0], 34.0); viet(&mut b, "x = 2", [1500.0, 700.0], 34.0); let g = b.geo.clone();
        let k = tim(&b, &g, &[], &[i]); assert_eq!(k.len(), 2); let mut ids = vec![i]; ids.extend(a.iter().chain(&c)); let n = b.alive; let (m, _) = b.xoay(&ids, [1050.0, 800.0], 1.2, &k, &[]); assert_eq!((b.alive, m.len()), (n, ids.len()));
        let w = Cung { c: [1050.0, 800.0], a: 1.2, d: [0.0; 2] }; let mut at = 0; for q in &k { let c = tam(&b, &m[at..at + q.ids.len()]); at += q.ids.len(); assert!(dist(c, w.at(q.v)) < 60.0); }
    }
    #[test] fn edge_labels_and_marks() {
        set_auto_name(false); let mut b = hinh(T::Seg); let p = b.geo.eval(); let g = b.geo.clone(); let m = [(p[0][0] + p[1][0]) / 2.0, (p[0][1] + p[1][1]) / 2.0]; let u = norm(sub(p[1], p[0])); let a = viet(&mut b, "H", add(m, perp(u), 34.0), 30.0); let m = add(p[0], sub(p[1], p[0]), 0.3); let v = net(&mut b, &[add(m, perp(u), 10.0), add(m, perp(u), -10.0)]); let _ = a;
        let k = tim(&b, &g, &vec![true; g.n.len()], &[]); assert_eq!(k.len(), 2, "{k:?}"); assert!(k.iter().all(|k| matches!(k.neo, Neo::Canh(..)))); assert!(k.iter().find(|k| k.ids == [v]).unwrap().dau); assert!(!k.iter().find(|k| k.ids != [v]).unwrap().dau);
    }
    #[test] fn typed_names_never_sit_on_an_edge() {
        set_auto_name(true); let mut xau = 0; let mut het = 0; for t in [T::Tri, T::Square, T::Pyr3, T::Pyr4, T::Prism, T::Box, T::Cube, T::Tetra] { for yaw in 0..12 { let mut g = Geo::default(); make(&mut g, t, fr(900.0, 900.0), fr(1400.0, 1400.0), 0, PEN); if let Some(n) = g.n.iter_mut().find(|n| n.k == K::Base) { n.f[0] += yaw as f32 * 0.5; } let p = g.eval(); let ob = net_hinh(&g, &p, &vec![true; p.len()]);
            for i in 0..g.n.len() as u32 { let n = &g.n[i as usize]; if n.name == 0 || !n.vis || !n.k.is_point() || !g.tip(i) { continue; } let mut v = vec![]; g.build(i, &p, &mut v); het += 1; if v.iter().any(|s| dist(s.a, s.b) > 0.01 && ob.iter().any(|q| cat((s.a, s.b), *q))) { xau += 1; } } } }
        assert!(het > 300 && xau * 100 <= het * 2, "{xau}/{het}");
    }
    #[test] fn moving_and_zooming_keep_names_beside_vertices() { for (t, mut b, _) in cu() { let ids = song(&b); let g0 = b.geo.clone(); let k = tim(&b, &g0, &vec![true; g0.n.len()], &[]); let x = Xf { k: 1.4, d: [40.0, -30.0] }; let n = b.alive; b.transform(&ids, x, false, None); assert_eq!(b.alive, n); let p = b.geo.eval(); for q in &k { let Neo::Dinh(i) = q.neo else { continue }; assert!(dist(x.at(q.v), p[i as usize]) < 1.5, "{t:?}"); } } }
}
