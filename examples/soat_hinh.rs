//! Vẽ cả kho hình mẫu ra ảnh .ppm để soát bằng mắt: cargo run --release --example soat_hinh -- thu-muc
use bangphan::{geo::Pen, hinhmau::*, mau::*, Feel, Seg};
fn to(px: &mut [f32], w: usize, h: usize, s: &[Seg], ox: f32, oy: f32, k: f32) {
    for g in s { let f = |p: [f32; 2]| [(p[0] - ox) * k, (p[1] - oy) * k]; let (a, b) = (f(g.a), f(g.b)); let r = g.r[0].max(g.r[1]) * k; let m = r + 1.5;
        for y in (a[1].min(b[1]) - m).max(0.0) as usize..((a[1].max(b[1]) + m).max(0.0) as usize).min(h) { for x in (a[0].min(b[0]) - m).max(0.0) as usize..((a[0].max(b[0]) + m).max(0.0) as usize).min(w) {
            let d = bangphan::dist_seg([x as f32 + 0.5, y as f32 + 0.5], a, b); let c = (r - d + 0.5).clamp(0.0, 1.0); let q = &mut px[y * w + x]; *q = q.max(c); } } }
}
fn main() {
    let dir = std::env::args().nth(1).unwrap_or(".".into()); let pen = Pen { color: 0, base: 3.0, feel: Feel { contrast: 0.6, direction: false, kind: 0 } };
    for n in 0..NHOM.len() { let v: Vec<&Mau> = MAU.iter().filter(|m| m.nhom as usize == n).collect(); let (cw, ch, col) = (300usize, 260usize, 6usize); let rows = v.len().div_ceil(col); let (w, h) = (cw * col, ch * rows); let mut px = vec![0.0f32; w * h];
        for (i, m) in v.iter().enumerate() { let (cx, cy) = (i % col * cw, i / col * ch); let s = match m.dat { Dat::Khung => dung(m, [0.0; 2], [0.0; 2], pen, true), _ => dung(m, [0.0; 2], [240.0, 0.0], pen, true) }; let r = khung(&s); let k = ((cw - 24) as f32 / (r.x1 - r.x0)).min((ch - 50) as f32 / (r.y1 - r.y0)).min(1.0);
            to(&mut px, w, h, &s, (r.x0 + r.x1) / 2.0 - (cx as f32 + cw as f32 / 2.0) / k, (r.y0 + r.y1) / 2.0 - (cy as f32 + 115.0) / k, k);
            let mut b = But::new(Pen { base: 1.0, ..pen }, true); b.chu([cx as f32 + 150.0, cy as f32 + 244.0], 15.0, m.ten, 1.0); to(&mut px, w, h, &b.out, 0.0, 0.0, 1.0); }
        let mut o = format!("P6 {w} {h} 255\n").into_bytes(); for (i, p) in px.iter().enumerate() { let g = if i % cw == 0 || (i / w) % ch == 0 { 0.25 } else { 0.0 }; let p = p.max(g); for (a, b) in [(3.0, 245.0), (110.0, 247.0), (52.0, 240.0)] { o.push((a + (b - a) * p) as u8); } } std::fs::write(format!("{dir}/nhom{n}.ppm"), o).unwrap(); }
    // hữu cơ, ba kiểu
    use bangphan::{hoa, huuco::*};
    for (n, k) in [Kieu::Khung, Kieu::Gon, Kieu::Du].into_iter().enumerate() { let v = CHAT; let (cw, ch, col) = (230usize, 190usize, 10usize); let rows = v.len().div_ceil(col); let (w, h) = (cw * col, ch * rows); let mut px = vec![0.0f32; w * h];
        for (i, c) in v.iter().enumerate() { let (cx, cy) = (i % col * cw, i / col * ch); let s = ve(c.0, k, n != 0 || i % 2 == 0, pen).unwrap(); let r = khung(&s); let z = ((cw - 16) as f32 / (r.x1 - r.x0)).min((ch - 34) as f32 / (r.y1 - r.y0)).min(0.9); to(&mut px, w, h, &s, r.x1 / 2.0 - (cx as f32 + cw as f32 / 2.0) / z, r.y1 / 2.0 - (cy as f32 + 84.0) / z, z);
            let mut b = But::new(Pen { base: 1.0, ..pen }, true); b.chu([cx as f32 + 115.0, cy as f32 + 178.0], 12.0, c.0, 1.0); to(&mut px, w, h, &b.out, 0.0, 0.0, 1.0); }
        luu(&format!("{dir}/huuco{n}.ppm"), &px, w, h); }
    let (w, h) = (1500usize, 1500usize); let mut px = vec![0.0f32; w * h]; let mut y = 30.0;
    for s in ["Fe + HCl -> FeCl2 + H2^ | bd 0,1 0,3", "KMnO4 + HCl -> KCl + MnCl2 + Cl2^ + H2O | KMnO4=0,1", "N2 + 3H2 <=>[t0, xt, p] 2NH3 | x 3x 2x", "Ba2+ + SO42- -> BaSO4v", "MnO4- + Fe2+ + H+ -> Mn2+ + Fe3+ + H2O", "CH2=CH2 + H2 ->[Ni][t0] CH3-CH3", "FeS2 + O2 ->[t0] Fe2O3 + SO2^ | x", "M CuSO4.5H2O", "e Fe", "e Cl", "CnH2n+2 -> CnH2n + H2", "2Al + 3H2SO4(l) -> Al2(SO4)3 + 3H2^ | 0,2 _ _ 0,3"] {
        let r = hoa::viet_dong(s, [40.0, y], pen).unwrap(); for v in &r.vat { to(&mut px, w, h, v, 0.0, 0.0, 1.0); y = y.max(khung(v).y1); } y += 32.0; }
    luu(&format!("{dir}/hoa.ppm"), &px, w, h);
}
fn luu(f: &str, px: &[f32], w: usize, h: usize) { let mut o = format!("P6 {w} {h} 255\n").into_bytes(); for p in px { for (a, b) in [(3.0, 245.0), (110.0, 247.0), (52.0, 240.0)] { o.push((a + (b - a) * p) as u8); } } std::fs::write(f, o).unwrap(); }
