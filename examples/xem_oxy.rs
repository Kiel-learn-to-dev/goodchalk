//! Xem thử phần tọa độ phẳng, không cần Windows: ghi ra SVG. `cargo run --example xem_oxy -- thu-muc`
use bangphan::{geo::*, oxy, oxy_doc, *};
const F: Feel = Feel { contrast: 0.6, direction: false, kind: 0 };
fn main() {
    let d = std::env::args().nth(1).unwrap_or(".".into()); let trang = Pen { color: 0, base: 3.0, feel: F };
    let v = ["A(1; 2)\nB(5; 4)\nd: qua A, B\nvtcp d\nvtpt d\nM(-1; 6)\nd(M, d)", "u(4; 1)\nv(1; 3)\nw = u + v\ngóc(u, v)", "d: x - 2y + 2 = 0\ne: 3x + y - 8 = 0\ngóc(d, e)\nvị trí(d, e)", "(C): (x-1)^2 + (y-1)^2 = 9\nM(7; 3)\ntiếp tuyến (C) qua M",
        "(E): x^2/25 + y^2/9 = 1\ntiêu điểm (E)\nđường chuẩn (E)", "(H): x^2/9 - y^2/4 = 1\ntiêu điểm (H)", "(P): y^2 = 4x\ntiêu điểm (P)\nđường chuẩn (P)", "A(-2; 1)\nB(4; 3)\nC(1; -3)\ntam giác ABC\n(C): qua A, B, C", "d: x = 1 + 2t; y = 3 - t\nA(1;3)\nu(2;-1) tại A\n(C): x^2 + y^2 = 5\nvị trí(d, C)"];
    let mut o = String::new(); let (mut x, mut y, mut hang) = (0.0, 0.0f32, 0.0f32); let mut w = 0.0f32;
    for (i, t) in v.iter().enumerate() {
        let (k, s) = oxy_doc::khung(t).unwrap(); let k = k.map(|x| x as f32 * 55.0); if i % 3 == 0 { x = 0.0; y += hang + 60.0; hang = 0.0; } let mut g = Geo::default(); let ax = axes_at(&mut g, Snap::New(K::Free, [0; 4], [x - k[0], y + k[3]]), [k[0], -k[3]], [k[1], -k[2]], 55.0, [s[0] as f32, s[1] as f32], trang); let n0 = g.n.len(); oxy_doc::doc(&mut g, ax, t, trang).unwrap();
        let pos = g.eval(); for id in 0..g.n.len() { let mut q = vec![]; g.build(id as u32, &pos, &mut q); let c = if id < n0 { "#f5f7f0" } else if g.n[id].k == K::Nhan { "#ffe600" } else if g.n[id].k == K::Oxy { "#ff9ec4" } else { "#8fd8ff" }; for g in q { o += &format!("<path d='M{:.1} {:.1}L{:.1} {:.1}' stroke='{c}' stroke-width='{:.1}' stroke-linecap='round'/>", g.a[0], g.a[1], g.b[0] + 0.01, g.b[1], g.r[0] + g.r[1]); } } let _ = oxy::tay_cam(&g, ax);
        hang = hang.max(k[3] - k[2]); x += k[1] - k[0] + 60.0; w = w.max(x);
    }
    std::fs::write(format!("{d}/oxy.svg"), format!("<svg xmlns='http://www.w3.org/2000/svg' viewBox='-30 30 {w} {}' width='{w}'><rect x='-30' y='30' width='{w}' height='{}' fill='#036e34'/>{o}</svg>", y + hang, y + hang)).unwrap();
}
