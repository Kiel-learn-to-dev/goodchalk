//! Vẽ các bài Năng lượng, điện hóa ra ảnh .ppm để soát bằng mắt: cargo run --release --example soat_phanung -- thu-muc [số bài, chữ nhập với \n]
use bangphan::{geo::Pen, hinhmau::khung, phanung::*, Feel};
fn main() {
    let v: Vec<String> = std::env::args().collect(); let dir = v.get(1).cloned().unwrap_or(".".into()); let pen = Pen { color: 0, base: 3.4, feel: Feel { contrast: 0.6, direction: false, kind: 0 } };
    let bai: Vec<(usize, String)> = if v.len() > 3 { v[2..].chunks_exact(2).map(|c| (c[0].parse().unwrap(), c[1].replace("\\n", "\n"))).collect() } else { BAI.iter().enumerate().map(|b| (b.0, b.1.mau.into())).collect() };
    for (i, (k, t)) in bai.iter().enumerate() {
        let r = match dung(*k, t, pen) { Ok(r) => r, Err(e) => { println!("{i}: {e}"); continue } }; if !r.nhac.is_empty() { println!("{i}: {}", r.nhac); } let q = r.vat.iter().filter(|v| !v.is_empty()).map(|v| khung(v)).reduce(|mut a, b| { a.join(&b); a }).unwrap(); let (w, h) = (q.x1 as usize + 40, q.y1 as usize + 40); let mut px = vec![0.0f32; w * h];
        for g in r.vat.iter().flatten() { let f = |p: [f32; 2]| [p[0] + 20.0, p[1] + 20.0]; let (a, b) = (f(g.a), f(g.b)); let z = g.r[0].max(g.r[1]); let m = z + 1.5; for y in (a[1].min(b[1]) - m).max(0.0) as usize..((a[1].max(b[1]) + m).max(0.0) as usize).min(h) { for x in (a[0].min(b[0]) - m).max(0.0) as usize..((a[0].max(b[0]) + m).max(0.0) as usize).min(w) { let d = bangphan::dist_seg([x as f32 + 0.5, y as f32 + 0.5], a, b); let q = &mut px[y * w + x]; *q = q.max((z - d + 0.5).clamp(0.0, 1.0)); } } }
        let mut o = format!("P6 {w} {h} 255\n").into_bytes(); for p in px { for (a, b) in [(3.0, 245.0), (110.0, 247.0), (52.0, 240.0)] { o.push((a + (b - a) * p) as u8); } } std::fs::write(format!("{dir}/pu{i:02}.ppm"), o).unwrap();
    }
}
