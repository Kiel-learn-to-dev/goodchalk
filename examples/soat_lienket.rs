//! Vẽ các hình Nguyên tử, liên kết ra ảnh .ppm để soát bằng mắt: cargo run --example soat_lienket -- thu-muc [số bài, chữ nhập với \n]
use bangphan::{geo::Pen, hinhmau::khung, lienket::BAI, ly, ly_ve, phanung, Feel, Seg};
fn anh(ten: &str, v: &[Seg]) {
    let q = khung(v); let (w, h) = ((q.x1 - q.x0) as usize + 40, (q.y1 - q.y0) as usize + 40); let mut px = vec![0.0f32; w * h];
    for g in v { let f = |p: [f32; 2]| [p[0] + 20.0 - q.x0, p[1] + 20.0 - q.y0]; let (a, b) = (f(g.a), f(g.b)); let z = g.r[0].max(g.r[1]); let m = z + 1.5; let l2 = (b[0] - a[0]).powi(2) + (b[1] - a[1]).powi(2);
        for y in (a[1].min(b[1]) - m).max(0.0) as usize..((a[1].max(b[1]) + m).max(0.0) as usize).min(h) { for x in (a[0].min(b[0]) - m).max(0.0) as usize..((a[0].max(b[0]) + m).max(0.0) as usize).min(w) { let p = [x as f32 + 0.5, y as f32 + 0.5]; let t = if l2 > 0.0 { (((p[0] - a[0]) * (b[0] - a[0]) + (p[1] - a[1]) * (b[1] - a[1])) / l2).clamp(0.0, 1.0) } else { 0.0 }; let r = g.r[0] + (g.r[1] - g.r[0]) * t; let q = &mut px[y * w + x]; *q = q.max((r - bangphan::dist_seg(p, a, b) + 0.5).clamp(0.0, 1.0)); } } }
    let mut o = format!("P6 {w} {h} 255\n").into_bytes(); for p in px { for (a, b) in [(3.0, 245.0), (110.0, 247.0), (52.0, 240.0)] { o.push((a + (b - a) * p) as u8); } } std::fs::write(ten, o).unwrap();
}
fn main() {
    let d = std::env::args().nth(1).unwrap_or(".".into()); let pen = Pen { color: 0, base: 3.4, feel: Feel { contrast: 0.6, direction: false, kind: 0 } };
    let v: Vec<String> = std::env::args().skip(2).collect(); let bai: Vec<(usize, String)> = if v.is_empty() { BAI.iter().enumerate().map(|b| (b.0, b.1.mau.into())).collect() } else { v.chunks_exact(2).map(|c| (c[0].parse().unwrap(), c[1].replace("\\n", "\n"))).collect() };
    for (i, (k, t)) in bai.iter().enumerate() { match phanung::dung(phanung::LIEN_KET + k, t, pen) { Ok(r) => anh(&format!("{d}/bai{i:02}.ppm"), &r.vat.concat()), Err(e) => println!("{i}: {e}") } } if !v.is_empty() { return; }
    for l in ly::PHAN_TU..ly::HINH.len() { let mut o = vec![]; for (i, x) in [0.0f32, 40.0, 115.0].into_iter().enumerate() { let mut v = ly::mac_dinh(l); v[0] = (v[0] + x) % 360.0; for mut g in ly_ve::ve(l, &v, 3, pen) { g.a[0] += 420.0 * i as f32; g.b[0] += 420.0 * i as f32; o.push(g); } } anh(&format!("{d}/xoay{:02}.ppm", l - ly::PHAN_TU), &o); }
}
