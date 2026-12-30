//! Xem thử hình lượng giác, tích phân, thống kê, không cần Windows: ghi ra SVG. `cargo run --example xem_thpt -- thu-muc`
use bangphan::{bieudo as bd, dothi, geo::*, lg, tichphan as tp, *};
const F: Feel = Feel { contrast: 0.6, direction: false, kind: 0 };
const MAU: [&str; 4] = ["#f5f7f0", "#ffe600", "#ff9ec4", "#8fd8ff"];
fn ghi(d: &str, ten: &str, g: &Geo, w: f32, h: f32) {
    let pos = g.eval(); let mut o = String::new(); for id in 0..g.n.len() { let mut q = vec![]; g.build(id as u32, &pos, &mut q); let c = MAU[g.n[id].pen.color as usize % 4]; for s in q { o += &format!("<path d='M{:.1} {:.1}L{:.1} {:.1}' stroke='{c}' stroke-width='{:.1}' stroke-linecap='round'/>", s.a[0], s.a[1], s.b[0] + 0.01, s.b[1], s.r[0] + s.r[1]); } }
    std::fs::write(format!("{d}/{ten}.svg"), format!("<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 {w} {h}' width='{w}'><rect width='{w}' height='{h}' fill='#036e34'/>{o}</svg>")).unwrap();
}
fn but(c: u8) -> Pen { Pen { color: c, base: 3.0, feel: F } }
fn main() {
    let d = std::env::args().nth(1).unwrap_or(".".into());
    // đường tròn lượng giác
    let mut g = Geo::default(); let v = lg::vong(&mut g, [420.0, 420.0], 250.0, but(0)); g.n[v as usize].i[3] |= lg::TAN | lg::COT; let a = lg::them(&mut g, v, v, lg::GOC, 60.0, None, but(1)); lg::them(&mut g, v, a, lg::BU, 0.0, None, but(3));
    let v = lg::vong(&mut g, [1420.0, 420.0], 250.0, but(0)); g.n[v as usize].i[3] |= lg::DAC; lg::them(&mut g, v, v, lg::GOC, 405.0, None, but(1));
    let v = lg::vong(&mut g, [420.0, 1150.0], 220.0, but(0)); for (l, x, t) in lg::doc("sin x = 1/2").unwrap() { lg::them(&mut g, v, v, l, x, Some(&t), but(1)); } let v = lg::vong(&mut g, [1420.0, 1150.0], 220.0, but(0)); for (l, x, t) in lg::doc("cos x = -0.3\ntan x = 1").unwrap() { lg::them(&mut g, v, v, l, x, Some(&t), but(1 + (l % 2) as u8 * 2)); } g.n[v as usize].i[3] |= lg::TAN; ghi(&d, "luonggiac", &g, 1980.0, 1550.0);
    // tích phân
    let mut g = Geo::default(); let (mut x, mut y, mut hang) = (40.0f32, 40.0f32, 0.0f32); for (t, l) in [("y = x^2\ny = x + 2", tp::DT), ("y = x^3 - x", tp::DT), ("sin x [0; 2π]", tp::DT), ("sin x\ncos x\nx = π/4\nx = 5π/4", tp::DT), ("√x\nx = 0\nx = 4", tp::XOAY), ("x^2\ny = x", tp::XOAY), ("x^2/4+1\ny=x/2\nx=0\nx=2", tp::XOAY)] {
        let q = tp::doc(t).unwrap_or_else(|e| panic!("{t}: {e}")); let (k, s, u) = tp::truc(&q, l); let (w, h) = (k[1] - k[0], k[3] - k[2]); if x + w + 420.0 > 1920.0 { x = 40.0; y += hang + 40.0; hang = 0.0; }
        let ax = axes_at(&mut g, Snap::New(K::Free, [0; 4], [x - k[0], y + k[3]]), [k[0], -k[3]], [k[1], -k[2]], u, s, but(0)); let i = tp::dat(&mut g, ax, t, l, 0, but(1)).unwrap(); g.n[i as usize].f[1] = 1.0; hang = hang.max(h); x += w + 460.0; } let _ = dothi::doc("x"); ghi(&d, "tichphan", &g, 2000.0, y + hang + 60.0);
    // biểu đồ
    for (ten, v) in [("thongke", &[(bd::COT, "Số học sinh\nXếp loại\nTốt: 12\nKhá: 18\nĐạt: 9\nChưa đạt: 1"), (bd::COT, "Môn: Lý; Hóa\n10A: 12; 7,5\n10B: 9; 20\n10C: 14; 11"), (bd::NHOM, "[0; 20): 5\n[20; 40): 9\n[40; 60): 12\n[60; 80): 10\n[80; 100): 6"), (bd::HOP, "0 13 14 15 16 18 20 20 34"), (bd::HOP, "10A: 5 6 7 8 9 9 10\n10B: 1 5 5 6 6 7 8")][..]), ("cay-ven", &[(bd::CAY, "P(A) = 0,3\nP(B|A) = 0,6\nP(B|A') = 0,2"), (bd::CAY, "P(A) = 1/3\nP(B|A) = 1/4\nP(B|A') = 1/2"), (bd::CAY, "S; N\nS; N\nS; N"), (bd::CAY, "Áo trắng; Áo xanh\nQuần đen; Quần nâu; Quần be"), (bd::VEN, "U: 40\nA: 20\nB: 15\nA ∩ B: 7\nA hợp B: ?"), (bd::VEN, "A = {1; 2; 3; 6}\nB = {2; 3; 5; 7}\nA \\ B"), (bd::VEN, "U\nA; B; C\n(A ∪ B) \\ C"), (bd::VEN, "A ⊂ B\nB \\ A")][..])] {
        let mut g = Geo::default(); let (mut x, mut y, mut hang) = (40.0f32, 40.0f32, 0.0f32); for (i, (l, t)) in v.iter().enumerate() { bd::thu(*l, t).unwrap(); let z = bd::kho_ca(*l, t, but(0)); if x + z[0] > 1900.0 && x > 50.0 { x = 40.0; y += hang + 60.0; hang = 0.0; } bd::dat(&mut g, *l, t, [x, y], but([0, 1, 3][i % 3])); x += z[0] + 70.0; hang = hang.max(z[1]); } ghi(&d, ten, &g, 1920.0, y + hang + 40.0); }
}
