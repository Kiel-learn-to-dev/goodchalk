//! Dựng hình bằng thước và compa: nhận ra đoạn thẳng, cung tròn ngay từ nét phấn đã vạch,
//! rồi tìm giao điểm của chúng để kim compa và mép thước bắt vào.
//! Không lưu thêm gì: tẩy hay hoàn tác một cung thì giao điểm của nó cũng mất theo.
use crate::{Board, Rect, IMAGE};
type P = [f32; 2];
fn d(a: P, b: P) -> f32 { (a[0] - b[0]).hypot(a[1] - b[1]) }

#[derive(Clone, Copy, Debug)]
pub enum Prim { Line(P, P), Arc { c: P, r: f32, a0: f32, sweep: f32 } }

/// Nét này là đoạn thẳng hay cung tròn vạch bằng dụng cụ? Chữ viết tay lệch hơn ngưỡng nên bị loại.
pub fn fit(v: &[P]) -> Option<Prim> {
    if v.len() < 2 { return None; } let a = v[0]; let b = *v.iter().max_by(|x, y| d(a, **x).total_cmp(&d(a, **y)))?; let l = d(a, b); if l < 36.0 { return None; }
    let u = [(b[0] - a[0]) / l, (b[1] - a[1]) / l]; let off = |p: P| ((p[0] - a[0]) * u[1] - (p[1] - a[1]) * u[0]).abs();
    let dev = v.iter().map(|p| off(*p)).fold(0.0, f32::max); if dev < 0.35 { return Some(Prim::Line(a, b)); } if v.len() < 6 || dev < 0.8 { return None; }
    // khớp đường tròn bằng bình phương tối thiểu, gốc đặt ở trọng tâm cho đỡ sai số
    let n = v.len() as f64; let m = v.iter().fold([0.0f64; 2], |s, p| [s[0] + p[0] as f64 / n, s[1] + p[1] as f64 / n]); let (mut xx, mut xy, mut yy, mut xz, mut yz, mut zz) = (0.0, 0.0, 0.0, 0.0, 0.0, 0.0);
    for p in v { let (x, y) = (p[0] as f64 - m[0], p[1] as f64 - m[1]); let z = x * x + y * y; xx += x * x; xy += x * y; yy += y * y; xz += x * z; yz += y * z; zz += z; }
    let det = xx * yy - xy * xy; if det.abs() < 1e-6 { return None; } let (cx, cy) = ((xz * yy - yz * xy) / det / 2.0, (yz * xx - xz * xy) / det / 2.0); let r = (cx * cx + cy * cy + zz / n).sqrt() as f32; let c = [(cx + m[0]) as f32, (cy + m[1]) as f32];
    if !(8.0..6000.0).contains(&r) || v.iter().any(|p| (d(*p, c) - r).abs() > 0.5 + r * 0.0006) { return None; }
    let (mut t, mut lo, mut hi) = (0.0f32, 0.0f32, 0.0f32); let ang = |p: P| (p[1] - c[1]).atan2(p[0] - c[0]); let a0 = ang(v[0]); let mut last = a0; let pi = std::f32::consts::PI;
    for p in v { let q = ang(*p); let mut e = q - last; while e > pi { e -= 2.0 * pi; } while e < -pi { e += 2.0 * pi; } t += e; last = q; lo = lo.min(t); hi = hi.max(t); }
    Some(Prim::Arc { c, r, a0: a0 + lo, sweep: hi - lo })
}
/// Điểm có nằm trên nét không, cho phép thò ra hai đầu một chút vì phấn có bề dày.
fn on(q: &Prim, p: P, slack: f32) -> bool { match *q {
    Prim::Line(a, b) => { let l = d(a, b); let t = ((p[0] - a[0]) * (b[0] - a[0]) + (p[1] - a[1]) * (b[1] - a[1])) / l; t > -slack && t < l + slack }
    Prim::Arc { c, r, a0, sweep } => { let e = slack / r; let t = ((p[1] - c[1]).atan2(p[0] - c[0]) - a0 + e).rem_euclid(std::f32::consts::TAU); t <= sweep + 2.0 * e }
} }
fn cross(x: &Prim, y: &Prim) -> Vec<P> { match (*x, *y) {
    (Prim::Line(a, b), Prim::Line(e, f)) => { let (u, v) = ([b[0] - a[0], b[1] - a[1]], [f[0] - e[0], f[1] - e[1]]); let k = u[0] * v[1] - u[1] * v[0]; if k.abs() < 0.02 * d(a, b) * d(e, f) { return vec![]; } let t = ((e[0] - a[0]) * v[1] - (e[1] - a[1]) * v[0]) / k; vec![[a[0] + u[0] * t, a[1] + u[1] * t]] }
    (Prim::Line(a, b), Prim::Arc { c, r, .. }) | (Prim::Arc { c, r, .. }, Prim::Line(a, b)) => { let l = d(a, b); let u = [(b[0] - a[0]) / l, (b[1] - a[1]) / l]; let t = (c[0] - a[0]) * u[0] + (c[1] - a[1]) * u[1]; let h = [a[0] + u[0] * t, a[1] + u[1] * t]; let q = r * r - d(h, c).powi(2); if q < -2.0 * r { return vec![]; } let q = q.max(0.0).sqrt(); vec![[h[0] - u[0] * q, h[1] - u[1] * q], [h[0] + u[0] * q, h[1] + u[1] * q]] }
    (Prim::Arc { c: a, r: p, .. }, Prim::Arc { c: b, r: q, .. }) => { let l = d(a, b); if l < 2.0 || l > p + q + 1.0 || l < (p - q).abs() - 1.0 { return vec![]; } let t = (p * p - q * q + l * l) / (2.0 * l); let h = (p * p - t * t).max(0.0).sqrt(); let u = [(b[0] - a[0]) / l, (b[1] - a[1]) / l]; let m = [a[0] + u[0] * t, a[1] + u[1] * t]; vec![[m[0] - u[1] * h, m[1] + u[0] * h], [m[0] + u[1] * h, m[1] - u[0] * h]] }
} }
/// Các điểm dựng hình trong vùng `r`: giao điểm, hai đầu đoạn, tâm đường tròn, chấm phấn.
pub fn points(b: &Board, r: &Rect) -> Vec<P> {
    let mut ids = vec![]; b.query(r, &mut ids); let (mut prim, mut o) = (vec![], vec![]); let inside = |p: &P| p[0] >= r.x0 && p[0] <= r.x1 && p[1] >= r.y0 && p[1] <= r.y1;
    for i in ids {
        let s = &b.strokes[i as usize]; if !s.alive || s.kind == IMAGE || s.kind == crate::TO || s.count == 0 { continue; } let g = &b.segs[s.first as usize..(s.first + s.count) as usize]; let bb = &s.bbox;
        // một chấm phấn cũng là một điểm
        if bb.x1 - bb.x0 < 26.0 && bb.y1 - bb.y0 < 26.0 { if g.iter().all(|q| d(q.a, g[0].a) < 5.0 && d(q.b, g[0].a) < 5.0) { o.push(g[0].a); } continue; }
        let mut v: Vec<P> = g.iter().map(|q| q.a).collect(); v.push(g[g.len() - 1].b); if let Some(q) = fit(&v) { prim.push(q); }
    }
    for (i, x) in prim.iter().enumerate() {
        match *x { Prim::Line(a, b) => o.extend([a, b]), Prim::Arc { c, sweep, .. } => if sweep > 6.0 { o.push(c); } }
        for y in &prim[i + 1..] { o.extend(cross(x, y).into_iter().filter(|p| inside(p) && on(x, *p, 7.0) && on(y, *p, 7.0))); }
    }
    o.retain(inside); o
}
/// Điểm dựng hình gần `p` nhất trong tầm `rad`.
pub fn near(b: &Board, p: P, rad: f32) -> Option<P> {
    let r = Rect { x0: p[0] - rad, y0: p[1] - rad, x1: p[0] + rad, y1: p[1] + rad }; points(b, &r).into_iter().filter(|q| d(*q, p) < rad).min_by(|x, y| d(*x, p).total_cmp(&d(*y, p)))
}
/// Kê thước: `c` tâm, `a` góc nghiêng, `off` khoảng từ trục thước tới hai mép viết, `half` nửa chiều dài.
/// Mép gần một điểm thì áp vào điểm đó; gần hai điểm thì xoay cho đi qua cả hai.
pub fn align(b: &Board, c: P, a: f32, off: f32, half: f32, tol: f32) -> Option<(P, f32, Vec<P>)> {
    let (s, k) = a.sin_cos(); let e = [half * k.abs() + (off + tol) * s.abs(), half * s.abs() + (off + tol) * k.abs()]; let all = points(b, &Rect { x0: c[0] - e[0], y0: c[1] - e[1], x1: c[0] + e[0], y1: c[1] + e[1] });
    let loc = |p: P| { let q = [p[0] - c[0], p[1] - c[1]]; [q[0] * k + q[1] * s, -q[0] * s + q[1] * k] }; let mut best: Option<(f32, P, f32, Vec<P>)> = None;
    for side in [-1.0f32, 1.0] {
        let mut v: Vec<(P, P)> = all.iter().map(|p| (*p, loc(*p))).filter(|(_, q)| q[0].abs() < half && (q[1] - side * off).abs() < tol).collect(); if v.is_empty() { continue; } v.sort_by(|x, y| (x.1[1] - side * off).abs().total_cmp(&(y.1[1] - side * off).abs())); let (p, q) = v[0];
        let far = v.iter().filter(|z| (z.1[0] - q[0]).abs() > 45.0).min_by(|x, y| (x.1[1] - side * off).abs().total_cmp(&(y.1[1] - side * off).abs()));
        let (na, hits) = if let Some((p2, q2)) = far { let (x, y) = if q[0] < q2[0] { (p, *p2) } else { (*p2, p) }; ((y[1] - x[1]).atan2(y[0] - x[0]), vec![p, *p2]) } else { (a, vec![p]) };
        // giữ điểm p trên mép, tâm thước dời theo
        let (s2, k2) = na.sin_cos(); let l = [q[0], side * off]; let nc = [p[0] - (l[0] * k2 - l[1] * s2), p[1] - (l[0] * s2 + l[1] * k2)]; let score = (q[1] - side * off).abs() - if hits.len() > 1 { 1000.0 } else { 0.0 };
        if best.as_ref().map_or(true, |z| score < z.0) { best = Some((score, nc, na, hits)); }
    }
    best.map(|z| (z.1, z.2, z.3))
}

#[cfg(test)]
mod tests {
    use super::*; use crate::{stroke_from, Feel, Pt, WHITE, fill};
    const F: Feel = Feel { contrast: 0.5, direction: false, kind: 0 };
    fn ink(b: &mut Board, v: &[P]) { let p: Vec<Pt> = v.iter().map(|q| Pt { x: q[0], y: q[1], p: 0.5 }).collect(); let s = stroke_from(&p, 3.0, F); b.add(WHITE, 0, &s); }
    fn line(b: &mut Board, p: P, q: P) { let n = 60; let v: Vec<P> = (0..=n).map(|i| { let t = i as f32 / n as f32; [p[0] + (q[0] - p[0]) * t, p[1] + (q[1] - p[1]) * t] }).collect(); ink(b, &v); }
    fn arc(b: &mut Board, c: P, r: f32, a0: f32, a1: f32) { let n = (((a1 - a0).abs() * r) / 5.0).ceil() as i32; let v: Vec<P> = (0..=n).map(|i| { let t = a0 + (a1 - a0) * i as f32 / n as f32; [c[0] + r * t.cos(), c[1] + r * t.sin()] }).collect(); ink(b, &v); }
    #[test] fn angle_bisector_with_compass_and_ruler() {
        // góc 62 độ đỉnh O
        let mut b = Board::default(); let o = [400.0, 1200.0]; let w = 62.0f32.to_radians(); line(&mut b, o, [1200.0, 1200.0]); line(&mut b, o, [400.0 + 800.0 * w.cos(), 1200.0 - 800.0 * w.sin()]);
        let o2 = near(&b, [406.0, 1194.0], 18.0).unwrap(); assert!(d(o2, o) < 1.5);
        arc(&mut b, o2, 300.0, 0.15, -0.15); arc(&mut b, o2, 300.0, -w + 0.15, -w - 0.15);
        let m = near(&b, [707.0, 1193.0], 18.0).unwrap(); let n = near(&b, [400.0 + 305.0 * w.cos(), 1200.0 - 292.0 * w.sin()], 18.0).unwrap(); assert!(d(m, [700.0, 1200.0]) < 1.5, "{m:?}");
        // giữ khẩu độ, cắm kim ở hai điểm vừa cắt
        let x = [o[0] + 600.0 * (w / 2.0).cos() * (w / 2.0).cos(), o[1] - 600.0 * (w / 2.0).cos() * (w / 2.0).sin()]; for c in [m, n] { let t = (x[1] - c[1]).atan2(x[0] - c[0]); arc(&mut b, c, 300.0, t - 0.15, t + 0.15); }
        let c = near(&b, [x[0] + 6.0, x[1] - 5.0], 18.0).unwrap(); let got = (o2[1] - c[1]).atan2(c[0] - o2[0]); assert!((got - w / 2.0).abs() < 0.004, "{} {}", got.to_degrees(), (w / 2.0).to_degrees());
        // thước đặt lệch một chút vẫn tự kê qua đỉnh và giao điểm
        let a = -w / 2.0 + 0.012; let off = 48.0; let mid = [(o[0] + x[0]) / 2.0, (o[1] + x[1]) / 2.0]; let ctr = [mid[0] - a.sin() * off + 3.0, mid[1] + a.cos() * off + 2.0];
        let (_, na, hits) = align(&b, ctr, a, off, 550.0, 11.0).unwrap(); assert_eq!(hits.len(), 2); assert!((na + w / 2.0).abs() < 0.004, "{na}");
    }
    #[test] fn erased_arc_has_no_crossing() { let mut b = Board::default(); line(&mut b, [0.0, 0.0], [400.0, 0.0]); arc(&mut b, [0.0, 0.0], 200.0, -0.3, 0.3); assert!(near(&b, [203.0, 4.0], 15.0).is_some()); b.undo(); assert!(near(&b, [203.0, 4.0], 15.0).is_none()); }
    #[test] fn handwriting_gives_few_false_points() { let mut b = Board::default(); fill(&mut b, 800, 65.0, F); let n = points(&b, &Rect { x0: 0.0, y0: 0.0, x1: 2500.0, y1: 4000.0 }).len(); assert!(n < 400, "{n}"); }
}
