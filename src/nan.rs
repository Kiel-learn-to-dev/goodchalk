//! Nắn hình: nhận ra hình trong một nét vẽ phác rồi dựng lại cho ngay ngắn.
//! Nét mới mượn độ đậm nhạt, thanh đậm, nét đứt của chính nét cũ nên vẫn là nét phấn viết tay.
use crate::{dist_seg, geo::{dist, P}, Seg};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

#[derive(Clone, Debug, PartialEq)]
pub enum Hinh {
    Line(P, P),
    Arrow(P, P),
    /// Đa giác kín hoặc đường gấp khúc.
    Poly(Vec<P>, bool),
    /// Elip hay cung của nó: tâm, hai bán trục, góc nghiêng, góc bắt đầu, góc quét.
    Oval { c: P, a: f32, b: f32, rot: f32, t0: f32, sweep: f32 },
    /// Parabol trục đứng y = k(x - đỉnh)² + đỉnh, từ x0 tới x1.
    Parab { v: P, k: f32, x0: f32, x1: f32 },
}
use Hinh::*;

fn sub(a: P, b: P) -> P { [a[0] - b[0], a[1] - b[1]] }
fn add(a: P, b: P, k: f32) -> P { [a[0] + b[0] * k, a[1] + b[1] * k] }
fn dot(a: P, b: P) -> f32 { a[0] * b[0] + a[1] * b[1] }
fn cross(a: P, b: P) -> f32 { a[0] * b[1] - a[1] * b[0] }
fn unit(a: P) -> P { let l = a[0].hypot(a[1]).max(1e-6); [a[0] / l, a[1] / l] }
fn rot(p: P, c: P, a: f32) -> P { let (s, k) = a.sin_cos(); let q = sub(p, c); [c[0] + q[0] * k - q[1] * s, c[1] + q[0] * s + q[1] * k] }
fn mean(v: &[P]) -> P { let n = v.len().max(1) as f32; let s = v.iter().fold([0.0; 2], |s, p| add(s, *p, 1.0)); [s[0] / n, s[1] / n] }
fn length(v: &[P]) -> f32 { v.windows(2).map(|w| dist(w[0], w[1])).sum() }
/// Độ lệch của góc so với phương ngang hoặc đứng gần nhất, trong ±45°.
fn off_axis(a: f32) -> f32 { a - (a / FRAC_PI_2).round() * FRAC_PI_2 }
/// Góc giữa hai phương (không kể chiều), 0 tới 90°.
fn between(u: P, v: P) -> f32 { cross(unit(u), unit(v)).abs().min(1.0).asin() }
pub fn diag(v: &[P]) -> f32 { let (mut a, mut b) = ([f32::MAX; 2], [f32::MIN; 2]); for p in v { for i in 0..2 { a[i] = a[i].min(p[i]); b[i] = b[i].max(p[i]); } } if v.is_empty() { 0.0 } else { dist(a, b) } }
/// Chia đều một đường thành `n` khoảng.
fn resample(v: &[P], n: usize) -> Vec<P> {
    let l = length(v); let mut o = vec![v[0]]; let (mut i, mut s) = (0, 0.0);
    for k in 1..n { let want = l * k as f32 / n as f32; while i + 2 < v.len() && s + dist(v[i], v[i + 1]) < want { s += dist(v[i], v[i + 1]); i += 1; } let d = dist(v[i], v[i + 1]).max(1e-6); o.push(add(v[i], sub(v[i + 1], v[i]), ((want - s) / d).clamp(0.0, 1.0))); }
    o.push(v[v.len() - 1]); o
}
/// Các điểm gãy của đường `v` (Ramer, Douglas, Peucker), trả về vị trí.
fn breaks(v: &[P], eps: f32) -> Vec<usize> {
    fn go(v: &[P], a: usize, b: usize, eps: f32, o: &mut Vec<usize>) {
        let m = (a + 1..b).map(|i| (dist_seg(v[i], v[a], v[b]), i)).max_by(|x, y| x.0.total_cmp(&y.0));
        if let Some((d, i)) = m { if d > eps { go(v, a, i, eps, o); o.push(i); go(v, i, b, eps, o); } }
    }
    let mut o = vec![0]; go(v, 0, v.len() - 1, eps, &mut o); o.push(v.len() - 1); o
}
fn solve<const N: usize>(mut m: [[f64; N]; N], mut r: [f64; N]) -> Option<[f64; N]> {
    for i in 0..N {
        let p = (i..N).max_by(|a, b| m[*a][i].abs().total_cmp(&m[*b][i].abs()))?; m.swap(i, p); r.swap(i, p); if m[i][i].abs() < 1e-11 { return None; }
        for j in 0..N { if j != i { let k = m[j][i] / m[i][i]; for q in i..N { m[j][q] -= k * m[i][q]; } r[j] -= k * r[i]; } }
    }
    let mut o = [0.0; N]; for i in 0..N { o[i] = r[i] / m[i][i]; } Some(o)
}
fn least<const N: usize>(rows: impl Iterator<Item = ([f64; N], f64)>) -> Option<[f64; N]> {
    let (mut m, mut r) = ([[0.0; N]; N], [0.0; N]); for (x, y) in rows { for i in 0..N { r[i] += x[i] * y; for j in 0..N { m[i][j] += x[i] * x[j]; } } } solve(m, r)
}
/// Elip khớp nhất và sai số quân phương so với đường chéo.
fn oval(v: &[P]) -> Option<(P, f32, f32, f32, f32)> {
    let (m, d) = (mean(v), diag(v).max(1.0)); let q: Vec<[f64; 2]> = v.iter().map(|p| [((p[0] - m[0]) / d) as f64, ((p[1] - m[1]) / d) as f64]).collect();
    let [a, b, c, e, f] = least(q.iter().map(|&[x, y]| ([x * x, x * y, y * y, x, y], 1.0)))?; let k = 4.0 * a * c - b * b; if k <= 1e-6 { return None; }
    let (cx, cy) = ((b * f - 2.0 * c * e) / k, (b * e - 2.0 * a * f) / k); let g = 1.0 + a * cx * cx + b * cx * cy + c * cy * cy;
    let t = 0.5 * b.atan2(a - c); let (s, o) = t.sin_cos(); let (l1, l2) = (a * o * o + b * o * s + c * s * s, a * s * s - b * o * s + c * o * o); if g / l1 <= 0.0 || g / l2 <= 0.0 { return None; }
    let (ra, rb) = ((g / l1).sqrt(), (g / l2).sqrt()); if ra > 6.0 || rb > 6.0 { return None; }
    let err = q.iter().map(|&[x, y]| { let f0 = a * x * x + b * x * y + c * y * y + e * x + f * y - 1.0; let (gx, gy) = (2.0 * a * x + b * y + e, b * x + 2.0 * c * y + f); (f0 / gx.hypot(gy).max(1e-6)).powi(2) }).sum::<f64>() / q.len() as f64;
    Some(([m[0] + cx as f32 * d, m[1] + cy as f32 * d], ra as f32 * d, rb as f32 * d, t as f32, err.sqrt() as f32))
}
/// Đường tròn khớp nhất và sai số so với đường chéo.
fn circle(v: &[P]) -> Option<(P, f32, f32)> {
    let (m, d) = (mean(v), diag(v).max(1.0)); let q = v.iter().map(|p| { let (x, y) = (((p[0] - m[0]) / d) as f64, ((p[1] - m[1]) / d) as f64); ([x, y, 1.0], x * x + y * y) });
    let [a, b, c] = least(q)?; let c0 = [m[0] + (a / 2.0) as f32 * d, m[1] + (b / 2.0) as f32 * d]; let r = ((c + (a * a + b * b) / 4.0).max(0.0)).sqrt() as f32 * d; let e = (v.iter().map(|p| (dist(*p, c0) - r).powi(2)).sum::<f32>() / v.len() as f32).sqrt() / d; Some((c0, r, e))
}
fn sweep(v: &[P], ang: impl Fn(P) -> f32) -> (f32, f32) { let t0 = ang(v[0]); let (mut t, mut last) = (0.0, t0); for p in &v[1..] { let q = ang(*p); t += (q - last + PI).rem_euclid(TAU) - PI; last = q; } (t0, t) }
fn worst(v: &[P], c: &[P]) -> f32 { let e = |p: &P| c.windows(2).map(|w| dist_seg(*p, w[0], w[1])).fold(f32::MAX, f32::min); (v.iter().map(|p| e(p).powi(2)).sum::<f32>() / v.len() as f32).sqrt() }

/// Bẻ lại các đỉnh cho đúng: mỗi cạnh khớp thẳng theo các điểm giữa cạnh, đỉnh là giao của hai cạnh kề.
fn corners(v: &[P], at: &[usize], closed: bool) -> Vec<P> {
    let n = at.len() - 1; let side: Vec<Option<(P, P)>> = (0..n).map(|k| { let (a, b) = (at[k], at[k + 1]); let t = (b - a) / 6; let q = &v[a + t..=b - t]; if q.len() < 4 { return None; } let m = mean(q); let (mut xx, mut xy, mut yy) = (0.0, 0.0, 0.0); for p in q { let d = sub(*p, m); xx += d[0] * d[0]; xy += d[0] * d[1]; yy += d[1] * d[1]; } let t = 0.5 * (2.0 * xy).atan2(xx - yy); Some((m, [t.cos(), t.sin()])) }).collect();
    let d = diag(v); let mut o = vec![]; let m = if closed { n } else { n + 1 };
    for k in 0..m {
        let old = v[at[k]]; let (l, r) = (if k > 0 { side[k - 1] } else if closed { side[n - 1] } else { None }, side.get(k).copied().flatten());
        let q = match (l, r) { (Some((a, u)), Some((b, w))) if between(u, w) > 0.3 => add(a, u, cross(sub(b, a), w) / cross(u, w)), _ => old }; o.push(if dist(q, old) < 0.12 * d { q } else { old });
    }
    o
}
/// Hình gần ngang hoặc gần đứng thì xoay cho ngang bằng hẳn.
fn level(v: &mut [P], tol: f32) {
    let n = v.len(); let e = (0..n).map(|i| { let u = sub(v[(i + 1) % n], v[i]); off_axis(u[1].atan2(u[0])) }).min_by(|a, b| a.abs().total_cmp(&b.abs())).unwrap_or(0.0);
    if e.abs() < tol { let c = mean(v); for p in v.iter_mut() { *p = rot(*p, c, -e); } }
}
const DEG: f32 = PI / 180.0;
fn triangle(mut v: Vec<P>) -> Vec<P> {
    level(&mut v, 6.0 * DEG); let l: Vec<f32> = (0..3).map(|i| dist(v[(i + 1) % 3], v[(i + 2) % 3])).collect(); let m = (l[0] + l[1] + l[2]) / 3.0; // l[i] đối diện đỉnh i
    let turn = |v: &[P]| cross(sub(v[1], v[0]), sub(v[2], v[0])).signum(); let ang = |i: usize| { let (a, b) = (unit(sub(v[(i + 1) % 3], v[i])), unit(sub(v[(i + 2) % 3], v[i]))); dot(a, b).clamp(-1.0, 1.0).acos() };
    if l.iter().all(|x| (x - m).abs() < 0.07 * m) { let s = turn(&v); v[2] = rot(v[1], v[0], s * PI / 3.0); level(&mut v, 8.0 * DEG); return v; }
    if let Some(i) = (0..3).find(|&i| (ang(i) - FRAC_PI_2).abs() < 7.0 * DEG) { // góc vuông tại i: giữ cạnh gần ngang hoặc đứng nhất, bẻ cạnh kia
        let (j, k) = ((i + 1) % 3, (i + 2) % 3); let f = |p: P| { let u = sub(p, v[i]); off_axis(u[1].atan2(u[0])).abs() }; let (j, k) = if f(v[j]) <= f(v[k]) { (j, k) } else { (k, j) }; let u = unit(sub(v[j], v[i])); let n = [-u[1], u[0]]; let h = dot(sub(v[k], v[i]), n); let l = l[j]; v[k] = add(v[i], n, l * h.signum()); return v;
    }
    if let Some(i) = (0..3).find(|&i| (l[(i + 1) % 3] - l[(i + 2) % 3]).abs() < 0.05 * m) { let (j, k) = ((i + 1) % 3, (i + 2) % 3); let c = add(v[j], sub(v[k], v[j]), 0.5); let u = unit(sub(v[k], v[j])); let n = [-u[1], u[0]]; v[i] = add(c, n, dot(sub(v[i], c), n)); }
    v
}
fn quad(mut v: Vec<P>) -> Vec<P> {
    let e = |v: &[P], i: usize| sub(v[(i + 1) % 4], v[i % 4]); let c = mean(&v); let right = (0..4).all(|i| (between(e(&v, i), e(&v, i + 1)) - FRAC_PI_2).abs() < 14.0 * DEG); let par = |v: &[P], i: usize| between(e(v, i), e(v, i + 2));
    if right || (par(&v, 0) < 10.0 * DEG && par(&v, 1) < 10.0 * DEG) {
        let half = |i: usize| { let (a, b) = (e(&v, i), e(&v, i + 2)); [(a[0] - b[0]) / 4.0, (a[1] - b[1]) / 4.0] }; let (mut p, mut q) = (half(0), half(1)); let len = |a: P| a[0].hypot(a[1]);
        if right { let s = cross(p, q).signum(); let (lp, lq) = (len(p), len(q)); let up = unit(p); let uq = unit(q); let d = unit([up[0] + uq[1] * s, up[1] - uq[0] * s]); let t = d[1].atan2(d[0]); let o = off_axis(t); let t = if o.abs() < 9.0 * DEG { t - o } else { t }; let (lp, lq) = if (lp - lq).abs() < 0.09 * lp.max(lq) { ((lp + lq) / 2.0, (lp + lq) / 2.0) } else { (lp, lq) }; p = [t.cos() * lp, t.sin() * lp]; q = [-t.sin() * lq * s, t.cos() * lq * s]; }
        else if (len(p) - len(q)).abs() < 0.08 * len(p).max(len(q)) { let l = (len(p) + len(q)) / 2.0; let (a, b) = (unit(p), unit(q)); p = [a[0] * l, a[1] * l]; q = [b[0] * l, b[1] * l]; let d = [p[0] + q[0], p[1] + q[1]]; let o = off_axis(d[1].atan2(d[0])); if o.abs() < 8.0 * DEG { p = rot(p, [0.0; 2], -o); q = rot(q, [0.0; 2], -o); } }
        else { let (a, b) = (off_axis(p[1].atan2(p[0])), off_axis(q[1].atan2(q[0]))); let o = if a.abs() < b.abs() { a } else { b }; if o.abs() < 7.0 * DEG { p = rot(p, [0.0; 2], -o); q = rot(q, [0.0; 2], -o); } }
        return vec![add(add(c, p, -1.0), q, -1.0), add(add(c, p, 1.0), q, -1.0), add(add(c, p, 1.0), q, 1.0), add(add(c, p, -1.0), q, 1.0)];
    }
    if let Some(i) = (0..2).find(|&i| par(&v, i) < 9.0 * DEG) { let (a, b) = (unit(e(&v, i)), unit(e(&v, i + 2))); let d = unit(sub(a, b)); let t = d[1].atan2(d[0]); let o = off_axis(t); let t = if o.abs() < 8.0 * DEG { t - o } else { t }; let d = [t.cos(), t.sin()]; for (j, s) in [(i, 1.0f32), (i + 2, -1.0)] { let m = add(v[j], e(&v, j), 0.5); let l = dist(v[j], v[(j + 1) % 4]) / 2.0; v[j] = add(m, d, -l * s); v[(j + 1) % 4] = add(m, d, l * s); } return v; }
    level(&mut v, 4.0 * DEG); v
}

/// Nhận ra hình trong nét vẽ phác. `None` khi không chắc, để nguyên nét cũ.
pub fn nhan(raw: &[P]) -> Option<Hinh> {
    if raw.len() < 2 { return None; } let l = length(raw); let d = diag(raw); if d < 20.0 { return None; } let v = resample(raw, 120); let (a, b) = (v[0], v[120]); let chord = dist(a, b);
    // đoạn thẳng: lấy hai đầu nét, gần ngang hay gần đứng thì kéo cho ngang bằng
    if l < 1.16 * chord && v.iter().all(|p| dist_seg(*p, a, b) < 0.07 * chord) { return Some(straight(a, b)); }
    if chord < 0.27 * d {
        // bỏ đoạn thừa ở chỗ khép hình
        let (mut i0, mut j0, mut best) = (0, 120, chord); for i in 0..=16 { for j in 104..=120 { let e = dist(v[i], v[j]); if e < best * 0.8 { best = e; i0 = i; j0 = j; } } } let w = resample(&v[i0..=j0], 120); let c = mean(&w);
        let far = (0..120).max_by(|x, y| dist(w[*x], c).total_cmp(&dist(w[*y], c)))?; let mut r: Vec<P> = w[far..120].iter().chain(&w[..far]).copied().collect(); r.push(r[0]);
        let mut at = breaks(&r, 0.055 * d); // bỏ đỉnh gần như thẳng và cạnh quá ngắn
        loop { let n = at.len() - 1; if n < 4 { break; } let p = |k: usize| r[at[k % n]]; let bad = (0..n).map(|k| { let (x, y, z) = (p(k + n - 1), p(k), p(k + 1)); let bend = PI - { let (u, w) = (unit(sub(x, y)), unit(sub(z, y))); dot(u, w).clamp(-1.0, 1.0).acos() }; let short = dist(y, z).min(dist(x, y)) / d; ((if bend < 24.0 * DEG { bend } else if short < 0.13 { 0.5 + bend } else { 9.0 }), k) }).min_by(|x, y| x.0.total_cmp(&y.0))?; if bad.0 >= 9.0 { break; } if bad.1 == 0 { at.pop(); at.remove(0); let s = at[0]; r.pop(); r.rotate_left(s); r.push(r[0]); at = at.iter().map(|i| i - s).collect(); at.push(120); } else { at.remove(bad.1); } }
        let n = at.len() - 1; let el = oval(&w).filter(|e| e.1.min(e.2) > 0.06 * d); let ee = el.map_or(1.0, |e| e.4); let mut pe = 1.0; let mut cs = vec![]; if (3..=6).contains(&n) { cs = corners(&r, &at, true); let mut ring = cs.clone(); ring.push(cs[0]); pe = worst(&r, &ring) / d; }
        if pe < 0.035 && (n <= 4 && pe < ee * 1.05 || n > 4 && pe * 1.7 < ee) { let q = match n { 3 => triangle(cs), 4 => quad(cs), _ => { level(&mut cs, 5.0 * DEG); cs } }; return Some(Poly(q, true)); }
        let (c, mut ra, mut rb, mut t, e) = el?; if e > 0.05 { return None; } if ra.min(rb) > 0.8 * ra.max(rb) { ra = (ra * rb).sqrt(); rb = ra; t = 0.0; } else { let o = off_axis(t); if o.abs() < 13.0 * DEG { t -= o; } }
        let (t0, s) = sweep(&w, |p| { let q = rot(p, c, -t); ((q[1] - c[1]) / rb).atan2((q[0] - c[0]) / ra) }); return Some(Oval { c, a: ra, b: rb, rot: t, t0, sweep: TAU * s.signum() });
    }
    let at = breaks(&v, 0.05 * d); let edge: Vec<f32> = at.windows(2).map(|w| dist(v[w[0]], v[w[1]])).collect();
    // mũi tên vẽ một nét: thân dài rồi mới tới các cạnh ngắn của đầu mũi tên
    if edge.len() >= 3 && edge.len() <= 6 && edge[1..].iter().all(|e| *e < 0.42 * edge[0]) && length(&v[..=at[1]]) < 1.12 * edge[0] && dist(b, v[at[1]]) < 0.5 * edge[0] { if let Line(a, b) = straight(a, v[at[1]]) { return Some(Arrow(a, b)); } }
    let k = edge.len(); let poly = if (2..=5).contains(&k) && edge.iter().all(|e| *e > 0.12 * d) { let c = corners(&v, &at, false); let e = worst(&v, &c) / d * (1.0 + 0.35 * (k as f32 - 1.0)); Some((e, c)) } else { None };
    let arc = circle(&v).and_then(|(c, r, e)| { let (t0, s) = sweep(&v, |p| (p[1] - c[1]).atan2(p[0] - c[0])); (r < 8.0 * d && s.abs() > 0.3 && s.abs() < TAU).then_some((e, Oval { c, a: r, b: r, rot: 0.0, t0, sweep: s })) });
    let up = v.windows(2).filter(|w| w[1][0] > w[0][0]).count(); let par = if !(12..=108).contains(&up) { let m = mean(&v); least(v.iter().map(|p| { let x = ((p[0] - m[0]) / d) as f64; ([x * x, x, 1.0], ((p[1] - m[1]) / d) as f64) })).and_then(|[a, bb, c]| {
        let (a, bb, c) = (a as f32, bb as f32, c as f32); let e = (v.iter().map(|p| { let x = (p[0] - m[0]) / d; let y = (p[1] - m[1]) / d; ((a * x * x + bb * x + c - y) / (2.0 * a * x + bb).hypot(1.0)).powi(2) }).sum::<f32>() / 121.0).sqrt(); if a.abs() < 0.3 { return None; } let x = -bb / (2.0 * a); let vx = m[0] + x * d; let (lo, hi) = (a_min(&v), a_max(&v));
        // đỉnh phải nằm hẳn trong hình, hai nhánh cùng rõ
        (vx > lo + 0.12 * (hi - lo) && vx < hi - 0.12 * (hi - lo)).then_some((e, Parab { v: [vx, m[1] + (c - bb * bb / (4.0 * a)) * d], k: a / d, x0: v[0][0], x1: v[120][0] })) }) } else { None };
    let mut best: Option<(f32, Hinh)> = arc; if let Some(p) = par { if best.as_ref().map_or(true, |b| p.0 < b.0) { best = Some(p); } } if let Some((e, c)) = poly { if best.as_ref().map_or(true, |b| e < b.0) { best = Some((e, Poly(c, false))); } }
    best.filter(|b| b.0 < 0.03).map(|b| b.1)
}
fn a_min(v: &[P]) -> f32 { v.iter().map(|p| p[0]).fold(f32::MAX, f32::min) }
fn a_max(v: &[P]) -> f32 { v.iter().map(|p| p[0]).fold(f32::MIN, f32::max) }
fn straight(a: P, b: P) -> Hinh { let u = sub(b, a); let o = off_axis(u[1].atan2(u[0])); if o.abs() < 4.0 * DEG { let m = add(a, u, 0.5); Line(rot(a, m, -o), rot(b, m, -o)) } else { Line(a, b) } }

impl Hinh {
    pub fn ten(&self) -> &'static str { match self { Line(..) => "đoạn thẳng", Arrow(..) => "mũi tên", Poly(v, true) => match v.len() { 3 => "tam giác", 4 => "tứ giác", _ => "đa giác" }, Poly(..) => "đường gấp khúc", Oval { a, b, sweep, .. } => if sweep.abs() < 6.0 { "cung tròn" } else if a == b { "đường tròn" } else { "elip" }, Parab { .. } => "parabol" } }
    /// Đường đi của ngòi phấn; chỗ cong chia mịn, chỗ thẳng chỉ có hai đầu.
    pub fn path(&self) -> Vec<P> { match self {
        Line(a, b) => vec![*a, *b],
        Arrow(a, b) => { let u = unit(sub(*a, *b)); let k = (dist(*a, *b) * 0.22).clamp(14.0, 34.0); let w = |t: f32| rot(add(*b, u, k), *b, t); vec![*a, *b, w(0.45), *b, w(-0.45)] }
        Poly(v, c) => { let mut v = v.clone(); if *c { v.push(v[0]); } v }
        Oval { c, a, b, rot: r, t0, sweep } => { let n = ((a.max(*b) * sweep.abs()) / 5.0).clamp(16.0, 600.0) as i32; (0..=n).map(|i| { let t = t0 + sweep * i as f32 / n as f32; rot([c[0] + a * t.cos(), c[1] + b * t.sin()], *c, *r) }).collect() }
        Parab { v, k, x0, x1 } => { // chia theo độ dài cung, không theo x, để nhánh dốc vẫn mịn
            let n = 400; let q: Vec<P> = (0..=n).map(|i| { let x = x0 + (x1 - x0) * i as f32 / n as f32; [x, v[1] + k * (x - v[0]).powi(2)] }).collect(); let m = (length(&q) / 5.0).clamp(16.0, 600.0) as usize; resample(&q, m) }
    } }
    pub fn mid(&self) -> P { match self { Oval { c, .. } => *c, Parab { v, .. } => *v, Line(a, b) | Arrow(a, b) => add(*a, sub(*b, *a), 0.5), Poly(v, _) => mean(v) } }
    /// Đang giữ bút mà rê đi: đoạn thẳng thì đầu mút đi theo bút, hình khác thì phóng quanh tâm.
    pub fn keo(&self, from: P, to: P) -> Hinh {
        match self { Line(a, b) => return straight_to(*a, add(*b, sub(to, from), 1.0)), Arrow(a, b) => return match straight_to(*a, add(*b, sub(to, from), 1.0)) { Line(a, b) => Arrow(a, b), h => h }, _ => {} }
        let c = self.mid(); let k = (dist(to, c) / dist(from, c).max(8.0)).clamp(0.15, 8.0); let s = |p: P| add(c, sub(p, c), k);
        match self { Poly(v, o) => Poly(v.iter().map(|p| s(*p)).collect(), *o), Oval { c, a, b, rot, t0, sweep } => Oval { c: *c, a: a * k, b: b * k, rot: *rot, t0: *t0, sweep: *sweep }, Parab { v, k: q, x0, x1 } => Parab { v: *v, k: q / k, x0: v[0] + (x0 - v[0]) * k, x1: v[0] + (x1 - v[0]) * k }, h => h.clone() }
    }
}
/// Giữ đầu a, đầu b hút về phương ngang, đứng.
fn straight_to(a: P, b: P) -> Hinh { let u = sub(b, a); let o = off_axis(u[1].atan2(u[0])); Line(a, if o.abs() < 2.5 * DEG { rot(b, a, -o) } else { b }) }

/// Đường đi của một nét đã vẽ.
pub fn duong(s: &[Seg]) -> Vec<P> { let mut o: Vec<P> = vec![]; for g in s { for p in [g.a, g.b] { if o.last().map_or(true, |q| dist(*q, p) > 0.05) { o.push(p); } } } o }
/// Vẽ lại theo đường mới bằng chính nét phấn cũ: cùng chỗ đậm nhạt, cùng khoảng đứt.
pub fn khoac(old: &[Seg], path: &[P]) -> Vec<Seg> {
    let mut o = vec![]; if old.is_empty() || path.len() < 2 { return o; }
    // các khoảng có phấn, tính theo quãng đường
    let (mut runs, mut at, mut last): (Vec<[f32; 2]>, f32, P) = (vec![], 0.0, old[0].a); let mut mark = vec![]; let mut open = false;
    for g in old { let jump = dist(last, g.a); if jump > 0.6 || !open { at += jump; runs.push([at, at]); open = true; } mark.push((at, g.r[0], g.d[0])); at += dist(g.a, g.b); mark.push((at, g.r[1], g.d[1])); runs.last_mut().unwrap()[1] = at; last = g.b; }
    let total = at.max(1e-3); let bins = 48; let mut prof = vec![[0.0f32; 3]; bins + 1]; for (s, r, d) in &mark { let k = (s / total * bins as f32).round() as usize; prof[k][0] += r; prof[k][1] += d; prof[k][2] += 1.0; }
    let mut q = [mark[0].1, mark[0].2]; for p in &mut prof { if p[2] > 0.0 { q = [p[0] / p[2], p[1] / p[2]]; } p[0] = q[0]; p[1] = q[1]; }
    // san bớt chỗ phình do dừng bút, vẫn chừa lại nhịp đậm nhạt
    let med = |f: usize| { let mut v: Vec<f32> = prof.iter().map(|p| p[f]).collect(); v.sort_by(f32::total_cmp); v[bins / 2] }; let (mr, md) = (med(0), med(1)); let soft: Vec<[f32; 2]> = (0..=bins).map(|i| { let (a, b) = (i.saturating_sub(3), (i + 3).min(bins)); let n = (b - a + 1) as f32; let m = |f: usize| prof[a..=b].iter().map(|p| p[f]).sum::<f32>() / n; [(m(0) * 0.6 + mr * 0.4).clamp(mr * 0.6, mr * 1.45), (m(1) * 0.6 + md * 0.4).clamp(0.3, 1.0)] }).collect();
    let look = |f: f32| { let x = (f * bins as f32).clamp(0.0, bins as f32); let i = (x as usize).min(bins - 1); let t = x - i as f32; [soft[i][0] + (soft[i + 1][0] - soft[i][0]) * t, soft[i][1] + (soft[i + 1][1] - soft[i][1]) * t] };
    let mut len = vec![0.0]; for w in path.windows(2) { len.push(len[len.len() - 1] + dist(w[0], w[1])); } let l = len[len.len() - 1]; if l < 1e-3 { return o; }
    let pos = |s: f32| { let i = len.partition_point(|x| *x <= s).clamp(1, path.len() - 1); let d = (len[i] - len[i - 1]).max(1e-6); add(path[i - 1], sub(path[i], path[i - 1]), ((s - len[i - 1]) / d).clamp(0.0, 1.0)) };
    for r in runs {
        let (s0, s1) = (r[0] / total * l, (r[1] / total * l).max(r[0] / total * l + 0.3).min(l)); let mut stop: Vec<f32> = len.iter().copied().filter(|x| *x > s0 + 0.01 && *x < s1 - 0.01).collect(); stop.push(s1); let mut s = s0;
        for e in stop { let n = ((e - s) / 7.0).ceil().max(1.0) as i32; let from = s; for i in 1..=n { let t = from + (e - from) * i as f32 / n as f32; let (u, v) = (look(s / l), look(t / l)); o.push(Seg { a: pos(s), b: pos(t), r: [u[0], v[0]], d: [u[1], v[1]] }); s = t; } }
    }
    o
}

/// Làm gọn cả một hình gồm nhiều nét: nhận ra từng nét, nối các đầu gần nhau vào một điểm, kéo thẳng ngang dọc.
/// Trả về hình mới của những nét nhận ra được, theo đúng thứ tự `v`.
pub fn gon(v: &[Vec<P>]) -> Vec<Option<Hinh>> {
    let mut h: Vec<Option<Hinh>> = v.iter().map(|p| if diag(p) < 58.0 { None } else { nhan(p) }).collect(); let all: Vec<P> = v.iter().flatten().copied().collect(); let tol = (diag(&all) * 0.05).clamp(12.0, 26.0);
    // mỗi đầu đoạn là một chốt; chốt gần nhau thì gộp
    let mut pt: Vec<P> = vec![]; let mut own: Vec<(usize, usize)> = vec![]; let mut hard: Vec<P> = vec![]; for (i, q) in h.iter().enumerate() { match q { Some(Line(a, b) | Arrow(a, b)) => for (k, p) in [a, b].into_iter().enumerate() { pt.push(*p); own.push((i, k)); }, Some(Poly(c, _)) => hard.extend(c), Some(Oval { c, sweep, .. }) if sweep.abs() > 6.0 => hard.push(*c), _ => {} } }
    let n = pt.len(); fn root(u: &mut [usize], i: usize) -> usize { let mut i = i; while u[i] != i { u[i] = u[u[i]]; i = u[i]; } i }
    let mut un: Vec<usize> = (0..n).collect(); for i in 0..n { for j in i + 1..n { if own[i].0 != own[j].0 && dist(pt[i], pt[j]) < tol { let (a, b) = (root(&mut un, i), root(&mut un, j)); un[a] = b; } } }
    let g: Vec<usize> = (0..n).map(|i| root(&mut un, i)).collect(); let mut fixed = vec![false; n]; let mut node = pt.clone();
    for r in 0..n { if g[r] != r { continue; } let m: Vec<P> = (0..n).filter(|&i| g[i] == r).map(|i| pt[i]).collect(); let c = mean(&m); node[r] = c; if let Some(q) = hard.iter().filter(|q| dist(**q, c) < tol).min_by(|a, b| dist(**a, c).total_cmp(&dist(**b, c))) { node[r] = *q; fixed[r] = true; } }
    // đầu mút chạm vào giữa đoạn hay vào vòng tròn khác thì đặt đúng lên đó
    let flat = |i: usize, ax: usize| -> bool { let (a, b) = (pt[2 * i], pt[2 * i + 1]); (a[1 - ax] - b[1 - ax]).abs() < 0.075 * dist(a, b) };
    // các đoạn ngang bắt hai đầu cùng tung độ, đoạn đứng cùng hoành độ
    for ax in 0..2 { let mut w: Vec<usize> = (0..n).collect(); for i in 0..n / 2 { if flat(i, ax) { let (a, b) = (root(&mut w, g[2 * i]), root(&mut w, g[2 * i + 1])); w[a] = b; } } let k = 1 - ax;
        let gr: Vec<usize> = (0..n).map(|i| root(&mut w, i)).collect(); for r in 0..n { let m: Vec<usize> = (0..n).filter(|&i| g[i] == i && gr[i] == r).collect(); if m.len() < 2 { continue; } let f: Vec<f32> = m.iter().filter(|&&i| fixed[i]).map(|&i| node[i][k]).collect(); if f.windows(2).any(|w| (w[0] - w[1]).abs() > 0.5) { continue; } let y = f.first().copied().unwrap_or(m.iter().map(|&i| node[i][k]).sum::<f32>() / m.len() as f32); for i in m { node[i][k] = y; } } }
    let lone: Vec<bool> = (0..n).map(|i| !fixed[g[i]] && (0..n).filter(|&j| g[j] == g[i]).count() == 1).collect(); let base = node.clone(); let seg = |i: usize| (base[g[2 * i]], base[g[2 * i + 1]]);
    for i in 0..n { if !lone[i] { continue; } let p = base[g[i]]; let me = i / 2; let mut best = tol; let mut to = None; let (a0, b0) = seg(me); let dir = sub(b0, a0);
        for j in 0..n / 2 { if j == me { continue; } let (a, b) = (base[g[2 * j]], base[g[2 * j + 1]]); let e = dist_seg(p, a, b); let u = sub(b, a); if e < best && between(u, dir) > 0.2 { let t = cross(sub(a, p), u) / cross(dir, u); best = e; to = Some(add(p, dir, t)); } }
        for q in h.iter().flatten() { match q { Oval { c, a, b, sweep, .. } if a == b && sweep.abs() > 6.0 => { let e = (dist(p, *c) - a).abs(); if e < best { best = e; to = Some(add(*c, unit(sub(p, *c)), *a)); } } Poly(c, true) => for k in 0..c.len() { let (a, b) = (c[k], c[(k + 1) % c.len()]); let e = dist_seg(p, a, b); let u = sub(b, a); if e < best && between(u, dir) > 0.2 { best = e; to = Some(add(p, dir, cross(sub(a, p), u) / cross(dir, u))); } }, _ => {} } }
        if let Some(q) = to { if dist(p, q) < 2.5 * tol { node[g[i]] = q; } } }
    for (i, (o, k)) in own.iter().enumerate() { if let Some(Line(a, b) | Arrow(a, b)) = &mut h[*o] { *(if *k == 0 { a } else { b }) = node[g[i]]; } } h
}

#[cfg(test)]
mod tests {
    use super::*; use crate::{Rng, Pt, Feel, stroke_from, Builder};
    /// Tay người: rung mịn cộng trôi chậm, biên độ theo cỡ hình.
    fn hand(c: &[P], seed: u32, shake: f32) -> Vec<P> { let mut r = Rng(seed | 1); let d = diag(c); let l = length(c); let n = (l / 6.0).max(12.0) as usize; let f: Vec<f32> = (0..6).map(|_| r.f() * TAU).collect(); resample(c, n).iter().enumerate().map(|(i, p)| { let t = i as f32 / n as f32 * TAU; let w = |k: usize| (t + f[k]).sin() + 0.6 * (2.0 * t + f[k + 1]).sin() + 0.35 * (4.3 * t + f[k + 2]).sin(); [p[0] + d * shake * w(0) + (r.f() - 0.5) * 1.5, p[1] + d * shake * w(3) + (r.f() - 0.5) * 1.5] }).collect() }
    fn ring(v: &[P], over: f32) -> Vec<P> { let mut o = v.to_vec(); o.push(v[0]); o.push(add(v[0], unit(sub(v[1], v[0])), over)); o }
    fn oval_pts(c: P, a: f32, b: f32, t0: f32, s: f32) -> Vec<P> { (0..=80).map(|i| { let t = t0 + s * i as f32 / 80.0; [c[0] + a * t.cos(), c[1] + b * t.sin()] }).collect() }
    fn rate(name: &str, want: impl Fn(&Hinh) -> bool, make: impl Fn(u32) -> Vec<P>) { let mut bad = vec![]; for s in 0..200u32 { let v = make(s * 7919 + 13); match nhan(&v) { Some(h) if want(&h) => {} h => bad.push(format!("{h:?}")) } } assert!(bad.len() <= 8, "{name}: sai {}/200, ví dụ {}", bad.len(), bad[0]); }
    #[test] fn knows_hand_drawn_shapes() {
        let o = [600.0, 600.0]; let s = 0.008;
        rate("đoạn", |h| matches!(h, Line(..)), |k| hand(&[o, [600.0 + 300.0 * (k as f32).cos(), 600.0 + 300.0 * (k as f32).sin()]], k, s));
        rate("tròn", |h| matches!(h, Oval { a, b, .. } if a == b), |k| hand(&oval_pts(o, 150.0, 150.0 * (0.92 + 0.16 * Rng(k | 1).f()), k as f32, TAU * 1.03), k, s));
        rate("elip", |h| matches!(h, Oval { a, b, rot, .. } if a != b && off_axis(*rot).abs() < 0.01), |k| hand(&oval_pts(o, 200.0, 65.0, k as f32, TAU), k, s));
        rate("tam giác", |h| matches!(h, Poly(v, true) if v.len() == 3), |k| hand(&ring(&[[400.0, 700.0], [500.0 + (k % 200) as f32, 420.0], [900.0, 700.0]], 12.0), k, s));
        rate("chữ nhật", |h| matches!(h, Poly(v, true) if v.len() == 4 && v[0][1] == v[1][1] || matches!(h, Poly(v, true) if (v[0][0] - v[1][0]).abs() < 0.01 || (v[0][1] - v[1][1]).abs() < 0.01)), |k| hand(&ring(&[[400.0, 400.0], [800.0, 400.0], [800.0, 640.0], [400.0, 640.0]], 8.0), k, s));
        rate("hình thang", |h| matches!(h, Poly(v, true) if v.len() == 4), |k| hand(&ring(&[[500.0, 400.0], [700.0, 400.0], [850.0, 640.0], [400.0, 640.0]], 8.0), k, s));
        rate("parabol", |h| matches!(h, Parab { .. }), |k| hand(&(0..=60).map(|i| { let x = -1.5 + 3.0 * i as f32 / 60.0; [600.0 + 110.0 * x, 800.0 - 150.0 * x * x] }).collect::<Vec<_>>(), k, 0.005));
        rate("mũi tên", |h| matches!(h, Arrow(..)), |k| hand(&[[300.0, 500.0], [700.0, 420.0], [640.0, 395.0], [700.0, 420.0], [655.0, 470.0]], k, 0.004));
        rate("góc", |h| matches!(h, Poly(v, false) if v.len() == 3), |k| hand(&[[300.0, 300.0], [500.0, 600.0], [800.0, 600.0]], k, 0.006));
        rate("cung", |h| matches!(h, Oval { sweep, .. } if sweep.abs() < 3.0), |k| hand(&oval_pts(o, 200.0, 200.0, 0.4, 1.7), k, 0.003));
    }
    #[test] fn makes_exact_shapes() {
        let sides = |h: &Hinh| if let Poly(v, true) = h { (0..v.len()).map(|i| dist(v[i], v[(i + 1) % v.len()])).collect::<Vec<_>>() } else { panic!("{h:?}") };
        let q = nhan(&hand(&ring(&[[400.0, 400.0], [700.0, 408.0], [695.0, 700.0], [398.0, 696.0]], 5.0), 5, 0.004)).unwrap(); let l = sides(&q); assert!(l.iter().all(|x| (x - l[0]).abs() < 0.01), "vuông {l:?}");
        let t = nhan(&hand(&ring(&[[400.0, 700.0], [555.0, 432.0], [712.0, 698.0]], 5.0), 5, 0.004)).unwrap(); let l = sides(&t); assert!(l.iter().all(|x| (x - l[0]).abs() < 0.05), "đều {l:?}");
        let r = nhan(&hand(&ring(&[[400.0, 700.0], [402.0, 450.0], [800.0, 702.0]], 5.0), 5, 0.004)).unwrap(); let l = sides(&r); let m = l.iter().fold(0.0f32, |a, b| a.max(*b)); let s: f32 = l.iter().map(|x| x * x).sum(); assert!((s - 2.0 * m * m).abs() < 2.0, "vuông góc {l:?}");
        // tam giác thường không bị ép thành cân
        let t = nhan(&hand(&ring(&[[400.0, 700.0], [520.0, 430.0], [860.0, 700.0]], 5.0), 9, 0.004)).unwrap(); let l = sides(&t); assert!((l[0] - l[1]).abs() > 40.0, "{l:?}");
        if let Some(Line(a, b)) = nhan(&hand(&[[300.0, 500.0], [800.0, 512.0]], 3, 0.004)) { assert!((a[1] - b[1]).abs() < 0.01); } else { panic!() }
    }
    #[test] fn scribbles_are_left_alone() { let mut r = Rng(77); let mut hit = 0; for _ in 0..200 { let mut p = [500.0, 500.0]; let mut v = vec![p]; let mut a = r.f() * TAU; for _ in 0..90 { a += (r.f() - 0.5) * 2.2; p = add(p, [a.cos(), a.sin()], 9.0); v.push(p); } hit += nhan(&v).is_some() as i32; } assert!(hit < 24, "{hit}"); }
    #[test] fn new_ink_keeps_the_old_chalk() {
        let v = hand(&[[300.0, 500.0], [800.0, 510.0]], 3, 0.005); let n = v.len(); let f = Feel { contrast: 0.8, direction: false, kind: 0 }; let p: Vec<Pt> = v.iter().enumerate().map(|(i, q)| Pt { x: q[0], y: q[1], p: 0.3 + 0.5 * i as f32 / n as f32 }).collect();
        let old = stroke_from(&p, 4.0, f); let new = khoac(&old, &[[300.0, 505.0], [800.0, 505.0]]); assert_eq!(new[0].a, [300.0, 505.0]); assert!(dist(new.last().unwrap().b, [800.0, 505.0]) < 0.01); for w in new.windows(2) { assert!(dist(w[0].b, w[1].a) < 0.01); } assert!(new.last().unwrap().r[1] > 1.25 * new[0].r[0], "mất thanh đậm");
        // nét đứt vẫn đứt, nét chấm vẫn chấm
        for st in 1..4 { let mut b = Builder::new(3.0, f, p[0]).dashed(st); let mut o = vec![]; for q in &p[1..] { b.push(*q, &mut o); } let new = khoac(&o, &[[300.0, 505.0], [800.0, 505.0]]); let gaps = |s: &[Seg]| s.windows(2).filter(|w| dist(w[0].b, w[1].a) > 3.0).count(); assert!(gaps(&new) as i32 - gaps(&o) as i32 == 0 && gaps(&new) > 5, "{st}: {} {}", gaps(&new), gaps(&o)); }
    }
    #[test] fn tidies_a_whole_figure() {
        // tam giác vẽ 3 nét hở góc, đường cao chưa chạm đáy, một đường tròn
        let l = |a: P, b: P, k: u32| hand(&[a, b], k, 0.004); let v = vec![l([400.0, 704.0], [905.0, 696.0], 1), l([395.0, 698.0], [560.0, 402.0], 2), l([566.0, 410.0], [898.0, 706.0], 3), l([562.0, 398.0], [564.0, 688.0], 4), l([410.0, 390.0], [430.0, 392.0], 5)];
        let h = gon(&v); assert!(h[4].is_none()); let e = |i: usize| if let Some(Line(a, b)) = &h[i] { (*a, *b) } else { panic!("{:?}", h[i]) }; let ((a, b), (a2, c), (c2, b2), (c3, f)) = (e(0), e(1), e(2), e(3));
        for (p, q) in [(a, a2), (b, b2), (c, c2), (c, c3)] { assert!(dist(p, q) < 0.01, "{p:?} {q:?}"); } assert!((a[1] - b[1]).abs() < 0.01 && (c3[0] - f[0]).abs() < 0.01 && (f[1] - a[1]).abs() < 0.01, "{a:?} {b:?} {c3:?} {f:?}");
    }
    #[test] fn pulling_while_holding() { if let Line(a, b) = Line([0.0, 0.0], [100.0, 0.0]).keo([100.0, 0.0], [200.0, 5.0]) { assert_eq!(a, [0.0; 2]); assert!(b[1].abs() < 0.01 && b[0] > 199.0); } else { panic!() } if let Oval { a, .. } = (Oval { c: [0.0; 2], a: 50.0, b: 50.0, rot: 0.0, t0: 0.0, sweep: TAU }).keo([50.0, 0.0], [100.0, 0.0]) { assert!((a - 100.0).abs() < 0.1); } else { panic!() } }
}
