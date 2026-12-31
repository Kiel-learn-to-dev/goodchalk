//! Nhận ra hình chóp, hình lăng trụ vẽ từng cạnh bằng nút Đoạn rồi dựng thành khối thật, để cắt thiết diện và xoay được.
//! Các đỉnh giữ nguyên chỗ trên bảng. Hình cũ được ẩn đi, mọi điểm và đoạn dựng trên nó chép sang hình mới.
use crate::{geo::*, khong_gian::*};
use std::collections::HashMap;

/// Hình mới, nút gốc của khối, và số cũ ứng với số mới.
pub struct Khoi { pub g: Geo, pub b: u32, pub doi: HashMap<u32, u32> }
const NGANG: f32 = 0.32;
fn dinh_goc(k: K) -> bool { matches!(k, K::Free | K::Rot | K::Apex | K::Side | K::Sum | K::Par) }
/// Xếp các đỉnh thành đa giác lồi quanh tâm; không lồi thì thôi.
fn vong(v: &[u32], pos: &[P]) -> Option<Vec<u32>> {
    let n = v.len() as f32; let m = v.iter().fold([0.0; 2], |a, i| add(a, pos[*i as usize], 1.0 / n)); let mut v = v.to_vec(); let goc = |i: u32| { let u = sub(pos[i as usize], m); u[1].atan2(u[0]) }; v.sort_by(|a, b| goc(*a).total_cmp(&goc(*b)));
    let p = |k: usize| pos[v[k % v.len()] as usize]; (0..v.len()).all(|k| { let (a, b) = (sub(p(k + 1), p(k)), sub(p(k + 2), p(k + 1))); cross(a, b) > 0.01 * len(a) * len(b) }).then_some(v)
}
struct Dang { day: Vec<u32>, tren: Vec<u32> }
fn dang(v: &[u32], noi: &dyn Fn(u32, u32) -> bool, pos: &[P]) -> Option<Dang> {
    let kin = |v: &[u32]| (0..v.len()).all(|k| noi(v[k], v[(k + 1) % v.len()])); let y = |v: &[u32]| v.iter().map(|i| pos[*i as usize][1]).sum::<f32>() / v.len() as f32;
    // hình chóp: đỉnh nối với mọi đỉnh còn lại, lấy đỉnh cao nhất
    let mut s: Vec<u32> = v.iter().copied().filter(|a| v.iter().all(|b| a == b || noi(*a, *b))).collect(); s.sort_by(|a, b| pos[*a as usize][1].total_cmp(&pos[*b as usize][1]));
    for a in s { let day: Vec<u32> = v.iter().copied().filter(|i| *i != a).collect(); if let Some(day) = vong(&day, pos).filter(|d| kin(d)) { if y(&day) - pos[a as usize][1] > 30.0 { return Some(Dang { day, tren: vec![a] }); } } }
    // hình lăng trụ, hình chóp cụt: hai đáy cùng số cạnh, nối nhau từng đỉnh
    let n = v.len(); if n % 2 != 0 || !(6..=12).contains(&n) { return None; } let mut best: Option<(f32, Dang)> = None;
    for m in 0u32..1 << n { if m.count_ones() as usize != n / 2 { continue; } let (a, b): (Vec<usize>, Vec<usize>) = (0..n).partition(|k| m >> k & 1 == 1); let (a, b): (Vec<u32>, Vec<u32>) = (a.into_iter().map(|k| v[k]).collect(), b.into_iter().map(|k| v[k]).collect()); let cao = y(&a) - y(&b); if cao < 30.0 || best.as_ref().is_some_and(|q| q.0 >= cao) { continue; }
        let (Some(a), Some(b)) = (vong(&a, pos).filter(|q| kin(q)), vong(&b, pos).filter(|q| kin(q))) else { continue }; let h = n / 2; for r in 0..h { if (0..h).all(|k| noi(a[k], b[(k + r) % h])) { best = Some((cao, Dang { tren: (0..h).map(|k| b[(k + r) % h]).collect(), day: a })); break; } } }
    best.map(|b| b.1)
}
/// Tìm khối có chứa mọi điểm `tu`. `xoay`: khối sắp được xoay nên nét liền, nét đứt để tự tính; không thì giữ đúng nét đang có.
pub fn nhan(g0: &Geo, tu: &[u32], xoay: bool) -> Option<Khoi> {
    let pos = g0.eval(); let sp = g0.space(); let ok = |i: u32| { let n = &g0.n[i as usize]; dinh_goc(n.k) && n.vis && sp.base[i as usize] == NONE && pos[i as usize][0].is_finite() };
    let canh: Vec<(u32, u32)> = g0.n.iter().filter(|n| n.k == K::Seg && n.vis && ok(n.i[0]) && ok(n.i[1])).map(|n| (n.i[0], n.i[1])).collect(); let noi = |a: u32, b: u32| canh.iter().any(|c| *c == (a, b) || *c == (b, a));
    // những đỉnh mà các điểm đã chọn dựa vào
    let mut goc: Vec<u32> = vec![]; let mut xet: Vec<u32> = tu.to_vec(); while let Some(i) = xet.pop() { if ok(i) { goc.push(i); } else { let n = g0.n.get(i as usize)?; if !matches!(n.k, K::Mid | K::OnSeg | K::Inter | K::Foot | K::BisFoot | K::Centroid) { return None; } xet.extend(Geo::deps(n)); } }
    let mut v = vec![*goc.first()?]; let mut k = 0; while k < v.len() { for (a, b) in &canh { for (a, b) in [(*a, *b), (*b, *a)] { if a == v[k] && !v.contains(&b) { v.push(b); } } } k += 1; if v.len() > 40 { return None; } }
    // đoạn thò ra ngoài khối thì bỏ dần
    loop { let n = v.len(); let q = v.clone(); v.retain(|a| q.iter().filter(|b| noi(*a, **b)).count() > 2); if v.len() == n { break; } } v.sort_unstable(); if v.len() < 4 || !goc.iter().all(|i| v.contains(i)) { return None; }
    let d = dang(&v, &noi, &pos)?; let (u, w) = NGANG.sin_cos(); let n = d.day.len() as f32; let c = d.day.iter().fold([0.0; 2], |a, i| add(a, pos[*i as usize], 1.0 / n)); let o = |i: u32| sub(pos[i as usize], c);
    let mut cho: Vec<(u32, P, f32, u32)> = d.day.iter().map(|i| { let q = o(*i); (*i, [q[0], -q[1] / u], 0.0, 0) }).collect();
    let cao = if let [s] = d.tren[..] { let q = o(s); // đỉnh thẳng trên một đỉnh đáy thì cạnh bên vuông góc với đáy
        let y = cho.iter().filter(|e| (e.1[0] - q[0]).abs() < 8.0).map(|e| e.1[1]).fold(None, |a: Option<f32>, b| Some(a.map_or(b, |a| a.max(b)))).unwrap_or(0.0); let z = (-q[1] - y * u) / w; cho.push((s, [q[0], y], z, 1)); z }
    else { let h = d.day.iter().zip(&d.tren).map(|(a, b)| pos[*a as usize][1] - pos[*b as usize][1]).sum::<f32>() / n / w; for i in &d.tren { let q = o(*i); cho.push((*i, [q[0], (-q[1] - h * w) / u], h, 1)); } h };
    if !(cao > 30.0) { return None; } let mut g = g0.clone(); let pen = g0.n[v[0] as usize].pen; let mut doi: HashMap<u32, u32> = HashMap::new();
    let t = g.push(K::Free, [0; 4], [c[0], c[1] - cao / 2.0 * w], pen); g.n[t as usize].vis = false; let b = g.push(K::Base, [t, 0, 0, 0], [0.0, NGANG], pen);
    for (i, f, z, how) in cho { let q = g.push(K::P3, [b, (z - cao / 2.0).to_bits(), 0, how], f, g0.n[i as usize].pen); g.n[q as usize].line = TOP; g.n[q as usize].name = g0.n[i as usize].name; doi.insert(i, q); }
    // chép những gì dựng trên các đỉnh cũ
    for i in 0..g0.n.len() as u32 { let n = &g0.n[i as usize]; if doi.contains_key(&i) { continue; } let ds = Geo::deps(n); let co = |i: &u32| doi.contains_key(i); if ds.is_empty() || !ds.iter().any(co) { continue; }
        let mut m = n.clone(); m.item = NONE; for (k, d) in ds.iter().enumerate() { if let Some(q) = doi.get(d) { m.i[k] = *q; } }
        match n.k {
            // đoạn nối ra ngoài khối thì đầu kia vẫn là điểm cũ
            K::Seg => if ds.iter().all(co) { m.line = match n.line { _ if xoay && n.line < 2 => 0, 0 => SOLID, l => l }; }, _ if !ds.iter().all(co) => continue,
            K::Mid | K::OnSeg | K::Inter | K::Par | K::Sum | K::Centroid | K::Right | K::Angle | K::Tick => {}
            K::Foot | K::BisFoot => { let (p, q) = (pos[ds[1] as usize], pos[ds[2] as usize]); let e = sub(q, p); let x = dot(sub(pos[i as usize], p), e) / dot(e, e).max(1e-6); if !x.is_finite() { continue; } m.k = K::OnSeg; m.i = [m.i[1], m.i[2], 0, 0]; m.f = [x, 0.0]; }
            K::To => if n.i[3] != NONE { let Some(t) = g0.tx.get(n.i[3] as usize).and_then(|t| crate::tomau::doi_so(t, &doi)) else { continue }; g.tx.push(t); m.i[3] = g.tx.len() as u32 - 1; }, _ => continue }
        g.n.push(m); doi.insert(i, g.n.len() as u32 - 1); }
    for i in doi.keys() { g.n[*i as usize].vis = false; }
    let p = g.eval(); if v.iter().any(|i| !(dist(p[doi[i] as usize], pos[*i as usize]) < 1.0)) || g.hull(b, &g.space()).empty() { return None; } Some(Khoi { g, b, doi })
}
/// Khối tự vẽ nằm dưới chỗ bấm.
pub fn tai(g: &Geo, w: P) -> Option<Khoi> {
    let pos = g.eval(); let mut v: Vec<(f32, u32)> = g.n.iter().filter(|n| n.k == K::Seg && n.vis).map(|n| (crate::dist_seg(w, pos[n.i[0] as usize], pos[n.i[1] as usize]), n.i[0])).filter(|q| q.0 < 400.0).collect(); v.sort_by(|a, b| a.0.total_cmp(&b.0)); v.dedup_by_key(|q| q.1);
    v.into_iter().take(6).find_map(|q| nhan(g, &[q.1], true).filter(|k| { let r = k.g.eval(); let b = r[k.b as usize]; let s = k.g.space(); let xa = (0..r.len()).filter(|&i| s.base[i] == k.b && k.g.n[i].line == TOP).map(|i| dist(r[i], b)).fold(0.0, f32::max); dist(b, w) <= xa }))
}

#[cfg(test)]
mod tests {
    use super::*; use crate::Feel; const PEN: Pen = Pen { color: 13, base: 3.0, feel: Feel { contrast: 0.6, direction: false, kind: 0 } };
    fn ve(v: &[P], c: &[(usize, usize)]) -> Geo { set_auto_name(false); let mut g = Geo::default(); for (a, b) in c { let pos = g.eval(); let f = |p: P| (0..g.n.len()).find(|i| g.n[*i].k == K::Free && dist(pos[*i], p) < 1.0).map_or(Snap::New(K::Free, [0; 4], p), |i| Snap::At(i as u32)); let (a, b) = (f(v[*a]), f(v[*b])); make(&mut g, T::Seg, a, b, 0, PEN); } g }
    fn lay(g: &Geo, p: P) -> u32 { let q = g.eval(); (0..q.len()).find(|i| g.n[*i].vis && g.n[*i].k.is_point() && dist(q[*i], p) < 1.0).unwrap() as u32 }
    const CHOP: [P; 5] = [[500.0, 200.0], [300.0, 600.0], [220.0, 760.0], [700.0, 760.0], [780.0, 600.0]]; const CANH: [(usize, usize); 8] = [(0, 1), (0, 2), (0, 3), (0, 4), (1, 2), (2, 3), (3, 4), (4, 1)];
    fn giua(a: P, b: P) -> P { [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0] }
    #[test] fn a_hand_drawn_pyramid_can_be_cut_and_keeps_its_picture() {
        let mut g = ve(&CHOP, &CANH); let mut got = vec![]; let g0 = g.clone(); for (a, b) in [(0, 1), (0, 3), (1, 2)] { assert!(tap(&mut g, T::Cut, giua(CHOP[a], CHOP[b]), 12.0, 0, PEN, &mut got), "{a}{b} {}", loi()); }
        assert!(got.is_empty()); let c = g.n.iter().position(|n| n.k == K::Cut && n.vis).unwrap() as u32; let p = g.eval(); let mut o = vec![]; g.build(c, &p, &mut o); assert!(!o.is_empty()); for v in CHOP { lay(&g, v); }
        assert!(g0.n.iter().enumerate().all(|(i, n)| n.k != K::Seg || !g.n[i].vis)); assert_eq!(g.n.iter().filter(|n| n.k == K::Seg && n.vis).count(), 8);
        let b = g.n.iter().position(|n| n.k == K::Base).unwrap() as u32; let d = g.drag(b, [0.0; 2], [90.0, 20.0]); let m = g.affected(&d); assert!(m[c as usize]); assert!(g.eval().iter().zip(&g.n).all(|(p, n)| !n.vis || !n.k.is_point() || n.k == K::CutPt || p[0].is_finite()));
    }
    #[test] fn boxes_prisms_diagonals_and_extra_lines_are_recognised() {
        let d = [[300.0, 600.0], [220.0, 740.0], [640.0, 740.0], [720.0, 600.0]]; let mut v: Vec<P> = d.to_vec(); v.extend(d.map(|p| [p[0], p[1] - 330.0])); let mut c: Vec<(usize, usize)> = vec![]; for k in 0..4 { c.extend([(k, (k + 1) % 4), (k + 4, (k + 1) % 4 + 4), (k, k + 4)]); }
        let g = ve(&v, &c); let k = nhan(&g, &[lay(&g, v[0])], true).unwrap(); let s = k.g.space(); let z = |p: P| f32::from_bits(k.g.n[lay(&k.g, p) as usize].i[1]); assert!(s.base.iter().filter(|b| **b == k.b).count() >= 8); assert!((0..4).all(|i| z(v[i + 4]) > z(v[i]) + 300.0));
        // thêm hai đường chéo đáy và một đoạn thò ra ngoài
        let mut v = CHOP.to_vec(); v.push([900.0, 300.0]); let mut c = CANH.to_vec(); c.extend([(1, 3), (2, 4), (0, 5)]); let g = ve(&v, &c); assert!(nhan(&g, &[lay(&g, v[1])], true).is_some()); assert!(tai(&g, [500.0, 550.0]).is_some()); assert!(tai(&g, [1500.0, 550.0]).is_none());
        // hình phẳng thì không nhận
        let g = ve(&CHOP[1..], &[(0, 1), (1, 2), (2, 3), (3, 0), (0, 2)]); assert!(nhan(&g, &[0], true).is_none());
    }
}
