//! Vẽ các hình Lý kéo được ra ảnh .ppm để soát, không cần Windows: cargo run --release --example soat_ly -- thu-muc
use bangphan::{geo::*, ly, Feel, Seg};
/// Mỗi loại ba cảnh: ban đầu và hai lần nhập số.
const CANH: [[&str; 2]; 26] = [["d = 20", "d = 30"], ["d = 20; h = -25", "f = 50"], ["d = 20", "f = 48"], ["d = 20", "f = 60; h = -15"], ["d = 20", "h = -30"], ["φ = -π/3; A = 6", "T = 2; t = 3"], ["φ = -π/2; t = 2", "T = 1; A = 7"], ["λ = 80; t = 1,2", "A = 1"], ["n = 1", "n = 6; ℓ = 200"], ["λ = 8", "a = 30"], ["D = 1; a = 0,5", "a = 3"], ["R = 0", "R = 100; E = 6"], ["R1 = 200", "E = 1,5"], ["R1 = 0,5", "R2 = 100"],
    ["n1 = 1,5; n2 = 1", "n1 = 1,33; n2 = 1; i = 30"], ["i = 30", "A = 30; n = 1,8"], ["A = 8", "A = 1"], ["α0 = 40", "ℓ = 2"], ["R1 = 1", "R3 = 50"], ["φ = π/2", "T = 1"], ["x = -4", "A = 9; x = 3"], ["T = 1", "A = 2; T = 4"], ["n = 1", "n = 5"], ["λ = 90; t = 1", "λ = 20"], ["f = 3", "f0 = 7"], ["R = 1", "r = 0,5; E = 24"]];
fn main() {
    let d = std::env::args().nth(1).unwrap_or(".".into()); let pen = Pen { color: 0, base: 3.4, feel: Feel { contrast: 0.0, direction: false, kind: 0 } }; let (w, h) = (2100usize, 640usize); let z = 0.55f32;
    for l in 0..ly::HINH.len() { let mut px = vec![[0u8, 110, 52]; w * h]; for c in 0..3 { let mut g = Geo::default(); let co = if c == 2 { ly::SO_LIEU } else { ly::SO_LIEU | ly::VECTO }; let id = ly::them(&mut g, l, [0.0; 2], 1.0, co, pen); if c > 0 { ly::nhap(&mut g, id, CANH[l][c - 1]).unwrap(); } let mut o: Vec<Seg> = vec![]; g.build(id, &g.eval(), &mut o); let r = bangphan::hinhmau::khung(&o); let z = z.min(690.0 / (r.x1 - r.x0)).min(620.0 / (r.y1 - r.y0)); let (x0, y0) = (c as f32 * 700.0 + 5.0 - r.x0 * z, 10.0 - r.y0 * z);
            let mut cham = |x: f32, y: f32, r: f32, m: [u8; 3]| for yy in (y - r) as i32..=(y + r) as i32 { for xx in (x - r) as i32..=(x + r) as i32 { if xx >= 0 && yy >= 0 && (xx as usize) < w && (yy as usize) < h { px[yy as usize * w + xx as usize] = m; } } };
            for s in &o { let n = ((s.b[0] - s.a[0]).hypot(s.b[1] - s.a[1]) / 0.7).ceil().max(1.0) as i32; for i in 0..=n { let t = i as f32 / n as f32; cham((s.a[0] + (s.b[0] - s.a[0]) * t) * z + x0, (s.a[1] + (s.b[1] - s.a[1]) * t) * z + y0, (s.r[0] * z - 0.5).max(0.0), [245, 245, 240]); } }
            for (_, p) in ly::tay(&g, id, &g.eval()) { cham(p[0] * z + x0, p[1] * z + y0, 3.0, [255, 170, 60]); } }
        let mut f = format!("P6\n{w} {h}\n255\n").into_bytes(); f.extend(px.iter().flatten()); std::fs::write(format!("{d}/ly{l:02}.ppm"), f).unwrap(); }
}
