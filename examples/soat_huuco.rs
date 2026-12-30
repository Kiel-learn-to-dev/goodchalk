//! Vẽ các chất hữu cơ, polymer, phức chất, đồng phân ra ảnh .ppm để soát bằng mắt: cargo run --release --example soat_huuco -- thu-muc [công thức phân tử]
use bangphan::{dongphan, geo::Pen, hinhmau::*, hopchat::*, huuco::Kieu, phuc::PHUC, Feel, Seg};
fn to(px: &mut [f32], w: usize, h: usize, s: &[Seg], ox: f32, oy: f32, k: f32) {
    for g in s { let f = |p: [f32; 2]| [(p[0] - ox) * k, (p[1] - oy) * k]; let (a, b) = (f(g.a), f(g.b)); let r = g.r[0].max(g.r[1]) * k; let m = r + 1.5;
        for y in (a[1].min(b[1]) - m).max(0.0) as usize..((a[1].max(b[1]) + m).max(0.0) as usize).min(h) { for x in (a[0].min(b[0]) - m).max(0.0) as usize..((a[0].max(b[0]) + m).max(0.0) as usize).min(w) { let d = bangphan::dist_seg([x as f32 + 0.5, y as f32 + 0.5], a, b); let q = &mut px[y * w + x]; *q = q.max((r - d + 0.5).clamp(0.0, 1.0)); } } }
}
/// Mỗi mục: tên ghi dưới, chuỗi để vẽ.
fn bang(f: &str, v: &[(String, String)], c: Cach, cw: usize, ch: usize, col: usize) {
    let pen = Pen { color: 0, base: 3.0, feel: Feel { contrast: 0.6, direction: false, kind: 0 } }; let (w, h) = (cw * col, ch * v.len().div_ceil(col)); let mut px = vec![0.0f32; w * h];
    for (i, (t, s)) in v.iter().enumerate() { let (cx, cy) = ((i % col * cw) as f32, (i / col * ch) as f32); let g = ve(s, c, pen).unwrap_or_else(|e| panic!("{t}: {e}")); let r = khung(&g); let k = ((cw - 16) as f32 / r.x1).min((ch - 34) as f32 / r.y1).min(0.9); to(&mut px, w, h, &g, r.x1 / 2.0 - (cx + cw as f32 / 2.0) / k, r.y1 / 2.0 - (cy + (ch - 24) as f32 / 2.0) / k, k); let mut b = But::new(Pen { base: 1.0, ..pen }, true); b.chu([cx + cw as f32 / 2.0, cy + ch as f32 - 13.0], 12.0, t, 1.0); to(&mut px, w, h, &b.out, 0.0, 0.0, 1.0); }
    let mut o = format!("P6 {w} {h} 255\n").into_bytes(); for (i, p) in px.iter().enumerate() { let p = p.max(if i % cw == 0 || (i / w) % ch == 0 { 0.2 } else { 0.0 }); for (a, b) in [(3.0, 245.0), (110.0, 247.0), (52.0, 240.0)] { o.push((a + (b - a) * p) as u8); } } std::fs::write(f, o).unwrap();
}
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect(); let dir = a.first().cloned().unwrap_or(".".into()); let c = |kieu, pt| Cach { kieu, vong: true, pt }; let hai = |s: &str| (s.to_string(), s.to_string());
    for (n, k) in [Kieu::Khung, Kieu::Gon, Kieu::Du].into_iter().enumerate() { for l in 0..LOP.len() { let v: Vec<_> = cua_lop(l).into_iter().map(hai).collect(); bang(&format!("{dir}/lop{l}_{n}.ppm"), &v, c(k, false), 260, 200, 7); } }
    let v: Vec<_> = POLYMER.iter().map(|p| hai(p.0)).collect(); bang(&format!("{dir}/polymer0.ppm"), &v, c(Kieu::Gon, false), 420, 180, 4); bang(&format!("{dir}/polymer1.ppm"), &v, c(Kieu::Gon, true), 1000, 190, 2);
    let v: Vec<_> = PHUC.iter().map(|p| (format!("{} {}", p.1, p.0.split('#').next().unwrap()), p.0.to_string())).collect(); bang(&format!("{dir}/phuc.ppm"), &v, c(Kieu::Gon, false), 300, 250, 6);
    let v: Vec<_> = ["Gly-Ala", "Ala-Gly-Val", "Glu-Lys-Tyr", "Gly-Gly-Phe-Ala"].into_iter().map(hai).collect(); bang(&format!("{dir}/peptide.ppm"), &v, c(Kieu::Gon, false), 900, 170, 2);
    for f in a.iter().skip(1) { let v: Vec<_> = dongphan::tim(f).unwrap().into_iter().flat_map(|l| l.ds).map(|d| (d.ten, d.smiles)).collect(); for (n, k) in [Kieu::Khung, Kieu::Gon, Kieu::Du].into_iter().enumerate() { bang(&format!("{dir}/dp_{f}_{n}.ppm"), &v, c(k, false), 260, 200, 6); } }
}
