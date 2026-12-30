//! Vẽ thử hình khối có đường, mặt phẳng thêm vào, và các bài mẫu Oxyz ra ảnh .ppm: cargo run --release --example soat_xyz -- thu-muc
use bangphan::{geo::*, *};
const PEN: Pen = Pen { color: 0, base: 2.6, feel: Feel { contrast: 0.3, direction: false, kind: 0 } };
fn anh(f: &str, s: &[(Vec<Seg>, [u8; 3])], w: usize, h: usize) {
    let mut px = vec![[3u8, 110, 52]; w * h]; for (v, c) in s { for g in v { let r = (g.r[0] + g.r[1]) / 2.0; let m = r + 1.5;
        for y in (g.a[1].min(g.b[1]) - m).max(0.0) as usize..((g.a[1].max(g.b[1]) + m).max(0.0) as usize).min(h) { for x in (g.a[0].min(g.b[0]) - m).max(0.0) as usize..((g.a[0].max(g.b[0]) + m).max(0.0) as usize).min(w) {
            let k = (r - dist_seg([x as f32 + 0.5, y as f32 + 0.5], g.a, g.b) + 0.5).clamp(0.0, 1.0); let q = &mut px[y * w + x]; for i in 0..3 { q[i] = q[i].max((q[i] as f32 + (c[i] as f32 - q[i] as f32) * k) as u8); } } } } }
    let mut o = format!("P6 {w} {h} 255\n").into_bytes(); for p in px { o.extend(p); } std::fs::write(f, o).unwrap();
}
fn net(g: &Geo) -> Vec<(Vec<Seg>, [u8; 3])> { let pos = g.eval(); let mut o = vec![]; for i in 0..g.n.len() { let mut v = vec![]; g.build(i as u32, &pos, &mut v); o.push((v, if g.n[i].pen.color == YELLOW { [255, 230, 60] } else { [245, 247, 240] })); } o }
fn main() {
    set_auto_name(true);
    let d = std::env::args().nth(1).unwrap_or(".".into()); let y = Pen { color: YELLOW, ..PEN }; let free = |p: [f32; 2]| Snap::New(K::Free, [0; 4], p);
    let mut tat = vec![]; let mut o = [0.0f32, 0.0];
    for (k, t) in [T::Pyr4, T::Cube, T::Pyr3P, T::Cone, T::Cyl, T::Ball, T::Cube, T::Prism].into_iter().enumerate() {
        let mut g = Geo::default(); make(&mut g, t, free([150.0, 130.0]), free([500.0, 480.0]), 0, PEN); let pos = g.eval(); let id = |g: &Geo, c: u8| g.n.iter().position(|n| n.name == c && n.vis).unwrap() as u32;
        if k < 3 { let (a, c) = (id(&g, b'A'), id(&g, b'C')); let m = g.push(K::Mid, [a, c, 0, 0], [0.0; 2], y); let q = g.eval()[m as usize];
            for e in [[60.0, 60.0], [330.0, 40.0], [620.0, 300.0], [q[0] - 60.0, 590.0]] { make(&mut g, T::Seg, Snap::At(m), free(e), 0, y); } }
        else if k < 6 { let c = g.n.iter().rposition(|n| n.k == K::P3).unwrap() as u32; for e in [[60.0, 200.0], [330.0, 40.0], [600.0, 420.0]] { make(&mut g, T::Seg, Snap::At(c), free(e), 0, y); } }
        else { let mut got = vec![]; let p = |c: u8| pos[id(&g, c) as usize]; let mid = |a: [f32; 2], b: [f32; 2], t: f32| [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]; let q = [mid(p(b'A'), p(b'A' | 0x80), 0.5), mid(p(b'B'), p(b'B' | 0x80), 0.7), mid(p(b'C'), p(b'C' | 0x80), 0.4)]; for q in q { assert!(tap(&mut g, T::Plane, q, 14.0, 0, y, &mut got)); } }
        for (mut v, c) in net(&g) { for s in &mut v { for i in 0..2 { s.a[i] += o[i]; s.b[i] += o[i]; } } tat.push((v, c)); } o[0] += 640.0; if o[0] > 2000.0 { o = [0.0, 640.0]; }
    }
    anh(&format!("{d}/khoi.ppm"), &tat, 2560, 1280);
    for (t, b) in oxyz_lenh::BAI.chunks(6).enumerate() { let mut v = vec![]; for (k, (n, s)) in b.iter().enumerate() {
        let mut g = Geo::default(); let (ax, l) = oxyz_lenh::chay(&mut g, None, [0.0; 2], s, PEN).unwrap_or_else(|e| panic!("{n}: {e}")); oxyz_lenh::vua(&mut g, ax, [520.0, 500.0], true); let r = oxyz::khung(&g, ax); let o = [(k % 2) as f32 * 1300.0 + 30.0, (k / 2) as f32 * 560.0 + 30.0];
        let mut dat = |mut q: Vec<Seg>, c: [u8; 3], d: [f32; 2]| { for s in &mut q { for i in 0..2 { s.a[i] += d[i]; s.b[i] += d[i]; } } v.push((q, c)); };
        for (q, c) in net(&g) { dat(q, c, [o[0] - r[0], o[1] - r[1]]); } for q in oxyz_lenh::viet(&l, 34.0, PEN).0 { dat(q, [245, 247, 240], [o[0] + 560.0, o[1]]); }
    } anh(&format!("{d}/bai{t}.ppm"), &v, 2600, 1690); }
}
