//! Hình Lý kéo được: mỗi hình là một bộ số đo, kéo hay nhập số nào thì cả hình tính lại theo công thức. Phần vẽ ở `ly_ve.rs`.
//! Nút `K::Ly`: i = [gốc, tay kéo đầu, tay kéo cuối, cờ và góc xoay], f = [loại, cỡ phóng]. Tay kéo là `K::Off` ẩn, mỗi tay giữ hai số đo nhân với cỡ phóng.
use crate::{geo::*, hinhmau::khung, ly_ve, Seg};
use std::f32::consts::{PI, TAU};
type P = [f32; 2];

/// Một số đo: khoảng nhập được, khoảng kéo được, bước làm tròn khi kéo. `keo`: 0 không kéo, 1 theo ngang, 2 theo dọc, 3 theo góc, 4 theo ngang và lặp lại.
/// Tên trống thì chỉ kéo, không nhập.
#[derive(Clone, Copy)]
pub struct So { pub ten: &'static str, pub dv: &'static str, pub v: f32, a: f32, b: f32, ka: f32, kb: f32, buoc: f32, keo: u8 }
const fn s(ten: &'static str, dv: &'static str, v: f32, a: f32, b: f32, buoc: f32, keo: u8) -> So { So { ten, dv, v, a, b, ka: a, kb: b, buoc, keo } }
impl So { const fn k(self, ka: f32, kb: f32) -> So { So { ka, kb, ..self } } }
const O: So = s("", "", 0.0, 0.0, 0.0, 1.0, 0);
/// Cứ hai số đo liền nhau là một tay kéo.
pub struct Hinh { pub ten: &'static str, pub so: &'static [So], /// số đo tăng theo thời gian khi bấm Chạy
    pub chay: Option<usize>, /// tên nút thêm bớt vectơ
    pub them: &'static str }
const fn h(ten: &'static str, so: &'static [So]) -> Hinh { Hinh { ten, so, chay: None, them: "" } }
const fn hc(ten: &'static str, chay: usize, so: &'static [So]) -> Hinh { Hinh { ten, so, chay: Some(chay), them: "" } }
impl Hinh { const fn them(self, them: &'static str) -> Hinh { Hinh { them, ..self } } }

const D: So = s("d", "cm", 60.0, 5.0, 160.0, 1.0, 1); const H: So = s("h", "cm", 20.0, -60.0, 60.0, 1.0, 2);
const TT: So = s("T", "s", 3.0, 0.01, 60.0, 0.1, 1).k(1.0, 6.0); const T0: So = s("T", "s", 2.0, 0.001, 60.0, 0.1, 0); const PHI: So = s("φ", "rad", 0.0, -PI, PI, PI / 12.0, 4);
const GIO: So = s("t", "s", 1.0, 0.0, 132.0, 0.05, 1); const LA: So = s("λ", "cm", 50.0, 1.0, 1000.0, 2.0, 1).k(20.0, 100.0); const PHA: So = s("", "", 0.0, 0.0, 1.0, 0.001, 0);
const E: So = s("E", "V", 12.0, 0.5, 48.0, 0.5, 1).k(1.0, 24.0); const RN: So = s("r", "Ω", 1.0, 0.0, 20.0, 0.5, 0); const fn r(ten: &'static str, v: f32) -> So { s(ten, "Ω", v, 0.1, 1000.0, 0.5, 1).k(0.5, 60.0) }
const DAY: [So; 6] = [s("ℓ", "cm", 120.0, 5.0, 1000.0, 5.0, 1).k(60.0, 220.0), O, s("n", "", 3.0, 1.0, 10.0, 1.0, 1), s("", "cm", 3.0, 1.0, 6.0, 0.5, 2), s("f", "Hz", 50.0, 0.1, 10000.0, 1.0, 0), PHA];

const fn so_goc(v: f32, a: f32, b: f32, keo: u8) -> So { s("", "°", v, a, b, 1.0, keo) }
/// Góc xoay ngang và góc ngẩng của phân tử.
const fn goc_xoay(y: f32, u: f32) -> [So; 2] { [So { ten: "xoay", ..so_goc(y, 0.0, 360.0, 4) }, So { ten: "ngẩng", ..so_goc(u, -90.0, 90.0, 2) }] }
/// Từ số này trở đi là các phân tử của phần Hóa.
pub const PHAN_TU: usize = 26;
/// Số thứ tự là số ghi trong file bài: chỉ thêm vào cuối, không đổi chỗ.
pub const HINH: [Hinh; PHAN_TU + 21] = [
    h("Thấu kính hội tụ", &[D, H, s("f", "cm", 30.0, 5.0, 80.0, 1.0, 1).k(10.0, 80.0), O]), h("Thấu kính phân kì", &[D, H, s("f", "cm", -30.0, -80.0, -5.0, 1.0, 1).k(-80.0, -10.0), O]),
    h("Gương cầu lõm", &[So { v: 80.0, ..D }, H, s("f", "cm", 30.0, 5.0, 80.0, 1.0, 1).k(10.0, 80.0), O]), h("Gương cầu lồi", &[So { v: 50.0, ..D }, H, s("f", "cm", -30.0, -80.0, -5.0, 1.0, 1).k(-80.0, -10.0), O]), h("Gương phẳng", &[So { v: 40.0, ..D }, H]),
    hc("Dao động điều hòa", 4, &[PHI, s("A", "cm", 4.0, 0.1, 10.0, 0.5, 2).k(1.0, 10.0), TT, O, GIO, O]), hc("Đường tròn và dao động", 4, &[O, s("A", "cm", 4.0, 0.1, 10.0, 0.5, 2).k(2.0, 8.0), TT, So { keo: 0, ..PHI }, So { keo: 3, v: 0.4, ..GIO }, O]),
    hc("Sóng hình sin", 0, &[So { v: 0.4, keo: 4, ..GIO }, s("A", "cm", 3.0, 0.1, 8.0, 0.5, 2).k(1.0, 8.0), LA, T0]).them("Chiều dao động"), hc("Sóng dừng, hai đầu cố định", 5, &DAY),
    h("Giao thoa sóng nước", &[s("a", "cm", 60.0, 10.0, 120.0, 1.0, 1).k(30.0, 120.0), O, O, s("λ", "cm", 16.0, 2.0, 40.0, 1.0, 2).k(6.0, 40.0), s("", "cm", 30.0, -100.0, 100.0, 0.5, 1), s("", "cm", 40.0, -70.0, 70.0, 0.5, 2)]),
    h("Giao thoa khe Young", &[s("D", "m", 2.0, 0.2, 5.0, 0.1, 1).k(0.5, 3.0), O, O, s("a", "mm", 1.0, 0.1, 5.0, 0.05, 2).k(0.2, 3.0), s("λ", "nm", 600.0, 380.0, 760.0, 10.0, 0), s("x", "mm", 2.4, -6.0, 6.0, 0.05, 2)]),
    h("Mạch có biến trở", &[E, RN, s("R", "Ω", 10.0, 0.0, 1000.0, 0.5, 1).k(0.0, 20.0), O]), h("Mạch nối tiếp", &[E, RN, r("R₁", 4.0), O, r("R₂", 7.0), O]), h("Mạch song song", &[E, RN, r("R₁", 6.0), O, r("R₂", 12.0), O]),
    h("Khúc xạ ánh sáng", &[s("i", "°", 45.0, 0.0, 89.0, 1.0, 3), O, O, s("n₁", "", 1.0, 1.0, 2.5, 0.01, 2), O, s("n₂", "", 1.5, 1.0, 2.5, 0.01, 2)]), h("Lăng kính", &[s("A", "°", 60.0, 5.0, 85.0, 1.0, 1).k(20.0, 75.0), O, s("i", "°", 48.0, 0.0, 89.0, 1.0, 3), O, O, s("n", "", 1.5, 1.0, 2.5, 0.01, 2)]),
    hc("Con lắc lò xo", 0, &[So { keo: 3, ..PHA }, O, s("A", "cm", 4.0, 0.5, 10.0, 0.5, 1).k(1.0, 10.0), O, s("m", "g", 100.0, 1.0, 10000.0, 1.0, 0), s("k", "N/m", 40.0, 0.5, 5000.0, 1.0, 0)]).them("Vectơ F, v"),
    hc("Con lắc đơn", 0, &[So { keo: 3, ..PHA }, O, O, s("ℓ", "m", 1.0, 0.05, 20.0, 0.05, 2).k(0.5, 2.0), s("α₀", "°", 10.0, 1.0, 60.0, 1.0, 3), s("g", "m/s²", 9.8, 1.0, 30.0, 0.1, 0)]).them("Vectơ lực"),
    h("Mạch hỗn hợp", &[E, RN, r("R₁", 4.0), O, r("R₂", 6.0), O, r("R₃", 12.0), O]),
    hc("Đồ thị x, v, a", 4, &[PHI, s("A", "cm", 4.0, 0.1, 100.0, 0.5, 0), TT, O, GIO, O]), h("Động năng, thế năng", &[s("x", "cm", 2.0, -10.0, 10.0, 0.1, 1), O, s("A", "cm", 4.0, 0.5, 10.0, 0.5, 1).k(1.0, 10.0), s("k", "N/m", 100.0, 0.5, 5000.0, 1.0, 0)]),
    hc("Dao động tắt dần", 6, &[O, s("A", "cm", 5.0, 0.1, 10.0, 0.5, 2).k(1.0, 10.0), So { v: 2.0, ..TT }, O, O, s("", "%", 20.0, 2.0, 60.0, 1.0, 2), GIO, O]), hc("Sóng dừng, một đầu tự do", 5, &DAY),
    hc("Sóng dọc", 0, &[So { v: 0.4, keo: 4, ..GIO }, O, LA, T0]), h("Cộng hưởng", &[s("f₀", "Hz", 3.0, 1.0, 8.0, 0.1, 1), s("", "", 0.1, 0.06, 0.3, 0.002, 2), s("f", "Hz", 2.0, 0.0, 10.0, 0.1, 1), O]),
    h("Đồ thị U theo I", &[r("R", 5.0), O, O, s("E", "V", 12.0, 0.5, 24.0, 0.5, 2).k(1.0, 24.0), s("r", "Ω", 1.0, 0.1, 50.0, 0.05, 1).k(0.5, 12.0), O]),
    // phân tử và mạng tinh thể xoay được, vẽ ở `phantu.rs`
    hc("CO₂, đường thẳng", 0, &goc_xoay(20.0, 12.0)), hc("BF₃, tam giác", 0, &goc_xoay(20.0, 35.0)), hc("SO₂, góc", 0, &goc_xoay(0.0, 0.0)).them("Cặp e riêng"), hc("CH₄, tứ diện", 0, &goc_xoay(15.0, 12.0)),
    hc("NH₃, chóp", 0, &goc_xoay(15.0, 12.0)).them("Cặp e riêng"), hc("H₂O, góc", 0, &goc_xoay(25.0, 10.0)).them("Cặp e riêng"), hc("PCl₅, lưỡng chóp", 0, &goc_xoay(20.0, 15.0)), hc("SF₄, bập bênh", 0, &goc_xoay(335.0, 12.0)).them("Cặp e riêng"),
    hc("ClF₃, chữ T", 0, &goc_xoay(330.0, 12.0)).them("Cặp e riêng"), hc("XeF₂, đường thẳng", 0, &goc_xoay(20.0, 15.0)).them("Cặp e riêng"), hc("SF₆, bát diện", 0, &goc_xoay(25.0, 18.0)), hc("BrF₅, chóp vuông", 0, &goc_xoay(25.0, 18.0)).them("Cặp e riêng"),
    hc("XeF₄, vuông", 0, &goc_xoay(25.0, 22.0)).them("Cặp e riêng"), hc("C₂H₆", 0, &goc_xoay(25.0, 12.0)), hc("C₂H₄", 0, &goc_xoay(25.0, 30.0)), hc("C₂H₂", 0, &goc_xoay(15.0, 15.0)),
    hc("Tinh thể NaCl", 0, &goc_xoay(25.0, 18.0)), hc("Lập phương tâm khối", 0, &goc_xoay(25.0, 18.0)), hc("Lập phương tâm diện", 0, &goc_xoay(25.0, 18.0)), hc("Lục phương", 0, &goc_xoay(12.0, 20.0)),
    hc("SO₂, hai nối đôi", 0, &goc_xoay(0.0, 0.0)).them("Cặp e riêng"),
];
/// Thứ tự trong bảng chọn: quang, dao động, sóng, điện.
pub const THU_TU: [u16; 26] = [0, 1, 2, 3, 4, 14, 15, 5, 6, 19, 16, 17, 20, 21, 24, 7, 23, 8, 22, 9, 10, 11, 12, 13, 18, 25];
/// Cờ trong i[3]: ghi số liệu, vẽ vectơ. Từ bit 16 là góc xoay, đơn vị 0,01 độ.
pub const SO_LIEU: u32 = 1; pub const VECTO: u32 = 2;

pub fn loai(n: &Node) -> usize { (n.f[0].max(0.0) as usize).min(HINH.len() - 1) }
fn goc(n: &Node) -> f32 { ((n.i[3] >> 16) as f32 / 100.0).to_radians() }
pub fn mac_dinh(l: usize) -> Vec<f32> { HINH[l].so.iter().map(|s| s.v).collect() }
pub fn gia_tri(g: &Geo, id: u32) -> Vec<f32> {
    let n = &g.n[id as usize]; let l = loai(n); let k = n.f[1].max(1e-3); let mut v: Vec<f32> = (n.i[1]..=n.i[2]).filter_map(|j| g.n.get(j as usize)).flat_map(|q| [q.f[0] / k, q.f[1] / k]).collect(); v.resize(HINH[l].so.len(), 0.0);
    // file hỏng hay sai số khi phóng cũng không ra ngoài khoảng cho phép
    for (x, s) in v.iter_mut().zip(HINH[l].so) { *x = if x.is_finite() { x.clamp(s.a, s.b) } else { s.v }; } v
}
fn dat(g: &mut Geo, id: u32, v: &[f32]) { let n = g.n[id as usize].clone(); let k = n.f[1].max(1e-3); for (j, c) in v.chunks(2).enumerate() { if let Some(q) = g.n.get_mut(n.i[1] as usize + j) { q.f = [c[0] * k, c.get(1).copied().unwrap_or(0.0) * k]; } } }

/// Đặt một hình, gốc tại `at`, phóng `k` lần.
pub fn them(g: &mut Geo, l: usize, at: P, k: f32, co: u32, pen: Pen) -> u32 {
    let l = l.min(HINH.len() - 1); let v = mac_dinh(l); let mut an = |k: K, i: u32, f: P| { g.n.push(Node { k, i: [i, 0, 0, 0], f, pen, line: 0, name: 0, item: NONE, vis: false }); g.n.len() as u32 - 1 };
    let o = an(K::Free, 0, at); for _ in v.chunks(2) { an(K::Off, o, [0.0; 2]); } let id = o + 1 + v.len().div_ceil(2) as u32;
    g.n.push(Node { k: K::Ly, i: [o, o + 1, id - 1, co & 0xffff], f: [l as f32, k], pen, line: 0, name: 0, item: NONE, vis: true }); dat(g, id, &v); id
}
/// Hình đặt giữa khung kéo từ `a` tới `b`; kéo ngắn thì lấy cỡ chuẩn, tâm tại `a`. Trả về gốc và cỡ phóng.
pub fn cho_dat(l: usize, a: P, b: P, pen: Pen, co: u32, rong: f32) -> (P, f32) {
    let mut g = Geo::default(); let id = them(&mut g, l, [0.0; 2], 1.0, co, pen); let mut o = vec![]; build(&g, id, &g.eval(), &mut o); let r = khung(&o); let (w, h) = (r.x1 - r.x0, r.y1 - r.y0); let (dx, dy) = ((b[0] - a[0]).abs(), (b[1] - a[1]).abs());
    let (k, c) = if dx.hypot(dy) < 30.0 { (if l >= PHAN_TU { 1.4 } else { 1.0 }, a) } else { ((dx / w).max(dy / h).clamp(0.4, 2.5), [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0]) }; let k = k.min((rong - 60.0) / w);
    let mut p = [c[0] - (r.x0 + r.x1) / 2.0 * k, c[1] - (r.y0 + r.y1) / 2.0 * k]; p[0] = p[0].max(30.0 - r.x0 * k).min(rong - 30.0 - r.x1 * k); p[1] = p[1].max(20.0 - r.y0 * k); (p, k)
}

// ---- kéo ----
/// Nút `K::Ly` có tay kéo này, và tay thứ mấy.
pub fn cua(g: &Geo, tay: u32) -> Option<(u32, usize)> { (tay as usize..g.n.len()).find(|&j| { let n = &g.n[j]; n.k == K::Ly && n.i[1] <= tay && tay <= n.i[2] }).map(|j| (j as u32, (tay - g.n[j].i[1]) as usize)) }
/// Giữ các số đo hợp với nhau.
fn sua(l: usize, v: &mut [f32]) {
    match l {
        0..=4 => { if v[1].abs() < 5.0 { v[1] = if v[1] < 0.0 { -5.0 } else { 5.0 }; } } 5 | 19 => v[4] = v[4].min(2.2 * v[2]), 6 => v[4] = if v[4] > v[2] { v[4].rem_euclid(v[2]) } else { v[4] }, 7 | 23 => { let t = v[3]; if v[0] >= t { v[0] = v[0].rem_euclid(t); } }
        9 => v[3] = v[3].max(v[0] / 15.0), 20 => v[0] = v[0].clamp(-v[2], v[2]), 21 => v[6] = v[6].min(4.2 * v[2]), _ => {}
    }
}
/// Kéo một tay thêm `d`. Trả về false nếu nút này không thuộc hình Lý.
pub fn keo(g: &mut Geo, tay: u32, d: P) -> bool {
    let Some((id, t)) = cua(g, tay) else { return false }; let n = g.n[id as usize].clone(); let l = loai(&n); let (sn, cs) = (-goc(&n)).sin_cos(); let k = n.f[1].max(1e-3); let d = [(d[0] * cs - d[1] * sn) / k, (d[0] * sn + d[1] * cs) / k];
    let mut v = gia_tri(g, id); let p0 = ly_ve::vt0(l, &v, t); let to = [p0[0] + d[0], p0[1] + d[1]];
    for i in 2 * t..(2 * t + 2).min(v.len()) {
        let q = HINH[l].so[i]; let tron = |x: f32| ((x / q.buoc).round() * q.buoc).clamp(q.ka, q.kb);
        match q.keo {
            0 => {}
            3 => { if let Some(x) = ly_ve::theo_goc(l, &v, i, to) { v[i] = tron(x); } }
            c => {
                // chỗ của tay kéo đổi một chiều theo số đo, nên chia đôi là ra
                let ax = (c == 2) as usize; let chu_ki = if c != 4 { 0.0 } else if l >= PHAN_TU { 360.0 } else if l == 5 || l == 19 { TAU } else { v[3] }; let (mut lo, mut hi) = if c == 4 { (v[i] - 20.0 * chu_ki, v[i] + 20.0 * chu_ki) } else { (q.ka, q.kb) };
                let f = |x: f32| { let mut w = v.clone(); w[i] = x; ly_ve::vt0(l, &w, t)[ax] }; let up = f(hi) > f(lo); for _ in 0..48 { let m = (lo + hi) / 2.0; if (f(m) < to[ax]) == up { lo = m; } else { hi = m; } } let x = (lo + hi) / 2.0;
                v[i] = if c == 4 { let b = if l == 7 || l == 23 { chu_ki / 40.0 } else { q.buoc }; let x = ((x / b).round() * b).rem_euclid(chu_ki); if x >= chu_ki - b * 0.01 { 0.0 } else if chu_ki == TAU && x > PI + 0.01 { x - TAU } else { x } } else { tron(x) };
            }
        }
    }
    sua(l, &mut v); dat(g, id, &v); true
}
/// Thời gian trôi thêm `dt` giây.
pub fn chay(g: &mut Geo, tay: u32, dt: f32) -> bool {
    let Some((id, _)) = cua(g, tay) else { return false }; let l = loai(&g.n[id as usize]); let Some(i) = HINH[l].chay else { return true }; let mut v = gia_tri(g, id);
    let (them, het) = match l { PHAN_TU.. => (dt * 40.0, 360.0), 5 | 19 => (dt * nhip(v[2]), 2.0 * v[2]), 6 => (dt * nhip(v[2]), v[2]), 21 => (dt * nhip(v[2]), 4.0 * v[2]), 7 | 23 => (dt * v[3] / 3.0, v[3]), _ => (dt / 3.0, 1.0) };
    v[i] = (v[i] + them).rem_euclid(het); dat(g, id, &v); true
}
/// Đúng thời gian thật khi chu kì từ 1 s đến 6 s, ngoài khoảng đó thì chỉnh cho nhìn kịp.
fn nhip(t: f32) -> f32 { t / t.clamp(1.0, 6.0) }
pub fn tay_chay(g: &Geo, id: u32) -> Option<u32> { let n = &g.n[id as usize]; HINH[loai(n)].chay.map(|i| n.i[1] + i as u32 / 2) }

/// Từ tọa độ riêng của hình ra tọa độ bảng.
fn ra(n: &Node, o: P, p: P) -> P { let (s, c) = goc(n).sin_cos(); let k = n.f[1]; [o[0] + (p[0] * c - p[1] * s) * k, o[1] + (p[0] * s + p[1] * c) * k] }
/// Các chỗ kéo được trên hình, tọa độ bảng.
pub fn tay(g: &Geo, id: u32, pos: &[P]) -> Vec<(u32, P)> {
    let n = &g.n[id as usize]; let l = loai(n); let v = gia_tri(g, id); let o = pos[n.i[0] as usize];
    HINH[l].so.chunks(2).enumerate().filter(|(_, c)| c.iter().any(|s| s.keo > 0)).map(|(t, _)| (n.i[1] + t as u32, ra(n, o, ly_ve::vt(l, &v, t)))).collect()
}
/// Tay kéo gần chỗ bấm nhất trên mọi hình.
pub fn cam(g: &Geo, pos: &[P], p: P, rad: f32) -> Option<u32> { g.n.iter().enumerate().filter(|(_, n)| n.k == K::Ly && n.vis).flat_map(|(i, _)| tay(g, i as u32, pos)).map(|(id, q)| (dist(q, p), id)).filter(|q| q.0 < rad).min_by(|a, b| a.0.total_cmp(&b.0)).map(|q| q.1) }

pub fn build(g: &Geo, id: u32, pos: &[P], out: &mut Vec<Seg>) {
    let n = &g.n[id as usize]; let k = n.f[1]; let o = pos[n.i[0] as usize]; if !(k.is_finite() && k > 1e-3 && o[0].is_finite()) { return; }
    let v = gia_tri(g, id); let q = ly_ve::ve(loai(n), &v, n.i[3], Pen { base: (n.pen.base / k).min(6.0), ..n.pen });
    out.extend(q.into_iter().map(|s| Seg { a: ra(n, o, s.a), b: ra(n, o, s.b), r: s.r.map(|r| r * k), d: s.d }));
}
/// Xoay hình thêm `a` quanh gốc của nó.
pub fn xoay(n: &mut Node, a: f32) { let g = ((goc(n) + a).to_degrees().rem_euclid(360.0) * 100.0).round() as u32 % 36000; n.i[3] = n.i[3] & 0xffff | g << 16; }

// ---- nhập số ----
pub fn viet(v: f32, n: i32) -> String { let k = 10f64.powi(n); let r = (v as f64 * k).round() / k; let r = if r == 0.0 { 0.0 } else { r }; format!("{r}").replace('.', ",").replace('-', "−") }
/// Số có chừng ba chữ số đáng tin.
pub fn gon(v: f32) -> String { let a = v.abs(); viet(v, if a >= 100.0 { 0 } else if a >= 10.0 { 1 } else if a >= 0.1 || a < 1e-6 { 2 } else { 4 }) }
/// Góc theo π, dạng phân số tối giản mẫu 12.
pub fn theo_pi(a: f32) -> String {
    let q = a / PI * 12.0; if (q - q.round()).abs() > 0.01 { return viet(a, 2); } let k = q.round() as i32; if k == 0 { return "0".into(); } let (mut x, mut y) = (k.abs(), 12); while y != 0 { (x, y) = (y, x % y); } let (t, m) = (k.abs() / x, 12 / x);
    format!("{}{}π{}", if k < 0 { "−" } else { "" }, if t == 1 { String::new() } else { t.to_string() }, if m == 1 { String::new() } else { format!("/{m}") })
}
fn ghi_so(s: &So, v: f32) -> String { if s.dv == "rad" { theo_pi(v) } else { viet(v, 3) }.replace('−', "-") }
/// Các số đo đang có, viết sẵn để sửa.
pub fn ghi(g: &Geo, id: u32) -> String { let v = gia_tri(g, id); HINH[loai(&g.n[id as usize])].so.iter().zip(&v).filter(|(s, _)| !s.ten.is_empty()).map(|(s, v)| format!("{} = {}", s.ten, ghi_so(s, *v))).collect::<Vec<_>>().join("; ") }
fn chuan_ten(t: &str) -> String {
    let t: String = t.chars().filter(|c| !c.is_whitespace() && !matches!(c, '_' | '(' | ')')).map(|c| match c { '₀' => '0', '₁' => '1', '₂' => '2', '₃' => '3', c => c }).collect();
    match t.as_str() { "phi" => "φ".into(), "lamda" | "lambda" => "λ".into(), "l" | "L" => "ℓ".into(), "alpha0" | "anpha0" | "a0" => "α0".into(), _ => t }
}
fn doc_gia_tri(t: &str, s: &So) -> Option<f32> {
    let t = t.trim().replace('−', "-"); let t = t.strip_suffix(s.dv).filter(|_| !s.dv.is_empty()).unwrap_or(&t).trim().trim_end_matches('°').to_string(); if t.is_empty() || t.contains('x') { return None; }
    if let Ok(v) = t.replace(',', ".").parse::<f32>() { return Some(v).filter(|v| v.is_finite()); } let v = crate::dothi::doc(&format!("y = {t}")).ok()?.tai(0.0) as f32; Some(v).filter(|v| v.is_finite())
}
/// Đọc `d = 30; f = 20`. Số nào không ghi thì giữ nguyên.
pub fn nhap(g: &mut Geo, id: u32, t: &str) -> Result<(), String> {
    let l = loai(&g.n[id as usize]); let hinh = &HINH[l]; let mut v = gia_tri(g, id); let ten = || hinh.so.iter().filter(|s| !s.ten.is_empty()).map(|s| s.ten).collect::<Vec<_>>().join(", "); let mut co = false;
    for p in t.split([';', '\n']) {
        if p.trim().is_empty() { continue; } let Some((a, b)) = p.split_once('=') else { return Err(format!("Thiếu dấu = ở \"{}\"", p.trim())) }; let a = chuan_ten(a);
        let i = hinh.so.iter().position(|s| !s.ten.is_empty() && chuan_ten(s.ten) == a).or_else(|| hinh.so.iter().position(|s| !s.ten.is_empty() && chuan_ten(s.ten).to_lowercase() == a.to_lowercase())).ok_or_else(|| format!("Hình này có các số đo: {}", ten()))?;
        let s = &hinh.so[i]; let mut x = doc_gia_tri(b, s).ok_or_else(|| format!("Chưa đọc được số đo {}", s.ten))?; if s.b < 0.0 && x > 0.0 { x = -x; }
        if x < s.a - 1e-4 || x > s.b + 1e-4 { return Err(format!("{} từ {} đến {} {}", s.ten, ghi_so(s, s.a), ghi_so(s, s.b), s.dv).trim_end().into()); } v[i] = if s.ten == "n" && s.b == 10.0 { x.round() } else { x }; co = true;
    }
    if !co { return Err(format!("Nhập số đo: {}", ten())); } sua(l, &mut v); dat(g, id, &v); Ok(())
}
/// Dòng số liệu cho thanh dưới màn hình.
pub fn tom_tat(g: &Geo, id: u32) -> String { ly_ve::so_lieu(loai(&g.n[id as usize]), &gia_tri(g, id)).join(";  ") }

#[cfg(test)]
mod tests {
    use super::*;
    const PEN: Pen = Pen { color: 0, base: 3.0, feel: crate::Feel { contrast: 0.0, direction: false, kind: 0 } };
    fn net(g: &Geo, id: u32) -> Vec<Seg> { let mut o = vec![]; g.build(id, &g.eval(), &mut o); assert!(!o.is_empty() && o.len() < 40000, "{}", o.len()); assert!(o.iter().all(|s| s.a.iter().chain(&s.b).chain(&s.r).all(|c| c.is_finite() && c.abs() < 5000.0))); o }
    #[test] fn hinh_nao_cung_ve_duoc_khi_keo() {
        for l in 0..HINH.len() { let mut g = Geo::default(); let id = them(&mut g, l, [1000.0, 900.0], 1.0, SO_LIEU | VECTO, PEN); let ds = tay(&g, id, &g.eval()); assert!(!ds.is_empty());
            for (t, _) in ds { for d in [[0.0, 0.0], [-9e3, 9e3], [9e3, -9e3], [37.0, 0.0], [-31.0, 13.0], [0.0, -500.0], [165.0, 165.0], [-200.0, -100.0]] { let mut t2 = g.clone(); let r = t2.drag(t, [0.0; 2], d); assert!(t2.affected(&r)[id as usize]); net(&t2, id); } } }
    }
    /// Kéo tay nào thì tay đó đi theo bút, sai không quá một bước làm tròn; kéo 0 thì không đổi gì.
    #[test] fn tay_di_theo_but() {
        for l in 0..HINH.len() { for (k, a) in [(1.0, 0.0), (1.7, 0.6)] { let mut g = Geo::default(); let id = them(&mut g, l, [900.0, 800.0], k, 0, PEN); xoay(&mut g.n[id as usize], a); let (s, c) = a.sin_cos();
            for (t, p) in tay(&g, id, &g.eval()) { let q: &[So] = &HINH[l].so[2 * (t - g.n[id as usize].i[1]) as usize..]; let mut t0 = g.clone(); t0.drag(t, [0.0; 2], [0.0; 2]); for (x, y) in gia_tri(&g, id).iter().zip(gia_tri(&t0, id)) { assert!((x - y).abs() < 0.03 * x.abs().max(1.0), "{l} {t} {x} {y}"); }
                for (o, f) in [(0, [22.0, 0.0]), (1, [0.0, -22.0]), (0, [-22.0, 0.0])] { if q[o].keo as usize != o + 1 && !(o == 0 && q[0].keo == 4) { continue; } let d = [(f[0] * c - f[1] * s) * k, (f[0] * s + f[1] * c) * k]; let mut t1 = g.clone(); t1.drag(t, [0.0; 2], d); let e = tay(&t1, id, &t1.eval()).into_iter().find(|e| e.0 == t).unwrap().1; let m = [(e[0] - p[0]) / k, (e[1] - p[1]) / k]; let m = [m[0] * c + m[1] * s, m[1] * c - m[0] * s]; let chu_ki = if l >= PHAN_TU { 324.0 } else if l == 5 || l == 19 { 330.0 } else { 275.0 };
                    let lech = m[o] - f[o]; let lech = if q[0].keo == 4 && o == 0 { (lech + chu_ki / 2.0).rem_euclid(chu_ki) - chu_ki / 2.0 } else { lech }; let sai = if l == 8 || l == 22 { 80.0 } else { 16.0 }; assert!(lech.abs() < sai || gia_tri(&t1, id).iter().zip(HINH[l].so).any(|(v, s)| s.keo > 0 && (*v == s.ka || *v == s.kb)), "{l} {t} {f:?} {m:?}"); } } } }
    }
    #[test] fn nhap_so_do() {
        let mut g = Geo::default(); let id = them(&mut g, 0, [0.0; 2], 1.0, 0, PEN); assert_eq!(ghi(&g, id), "d = 60; h = 20; f = 30"); nhap(&mut g, id, "d = 30 cm; f = 12,5").unwrap(); let v = gia_tri(&g, id); assert_eq!((v[0], v[2]), (30.0, 12.5)); assert!(tom_tat(&g, id).contains("d' = 21,4 cm"));
        assert!(nhap(&mut g, id, "d = 500").unwrap_err().contains("từ 5 đến 160 cm")); assert!(nhap(&mut g, id, "z = 5").unwrap_err().contains("d, h, f")); assert!(nhap(&mut g, id, "d 5").is_err()); assert!(nhap(&mut g, id, "").is_err()); assert_eq!(gia_tri(&g, id)[0], 30.0);
        let id = them(&mut g, 1, [0.0; 2], 1.0, 0, PEN); nhap(&mut g, id, "f = 20").unwrap(); assert_eq!(gia_tri(&g, id)[2], -20.0);
        let id = them(&mut g, 5, [0.0; 2], 1.0, 0, PEN); for t in ["φ = π/3", "phi = ((π)/(3))", "φ = pi/3"] { nhap(&mut g, id, "φ = 0").unwrap(); nhap(&mut g, id, t).unwrap(); assert!((gia_tri(&g, id)[0] - PI / 3.0).abs() < 1e-4, "{t}"); } nhap(&mut g, id, "φ = -π/2; T = 0,5; t = 0,1").unwrap(); let s = ghi(&g, id); assert!(s.starts_with("φ = -π/2"), "{s}"); nhap(&mut g, id, &s).unwrap();
        let id = them(&mut g, 18, [0.0; 2], 1.0, 0, PEN); nhap(&mut g, id, "E = 24V; R1 = 4; R_(2) = 6 Ω; R₃=12").unwrap(); let v = gia_tri(&g, id); assert_eq!((v[0], v[2], v[4], v[6]), (24.0, 4.0, 6.0, 12.0));
        // ô nhập công thức trả về đúng chuỗi đọc được, cho mọi hình
        for l in 0..HINH.len() { let id = them(&mut g, l, [0.0; 2], 1.0, 0, PEN); let v = gia_tri(&g, id); let t = crate::congthuc::Soan::co_chu(&ghi(&g, id), 1).chuoi(); nhap(&mut g, id, &t).unwrap_or_else(|e| panic!("{t}: {e}")); for (a, b) in v.iter().zip(gia_tri(&g, id)) { assert!((a - b).abs() < 2e-3 * a.abs().max(1.0), "{t}: {a} {b}"); } }
    }
    #[test] fn nhap_so_thi_hinh_ve_lai() { let mut g = Geo::default(); let id = them(&mut g, 0, [0.0; 2], 1.0, 0, PEN); let old = g.clone(); nhap(&mut g, id, "f = 20").unwrap(); let mut d: Vec<bool> = g.n.iter().zip(&old.n).map(|(a, b)| a.f != b.f).collect(); assert!(!d[id as usize]); g.spread(&old, &mut d); assert!(d[id as usize]); }
    #[test] fn phong_to_khong_doi_so_do() {
        for l in 0..HINH.len() { let mut b = crate::Board::default(); let mut g = Geo::default(); let id = them(&mut g, l, [500.0, 500.0], 1.0, SO_LIEU, PEN); let t = tom_tat(&g, id); b.set_geo(g, &[], crate::Op::default()); let it = b.geo.n[id as usize].item; let r = b.strokes[it as usize].bbox;
            let (m, _) = b.transform(&[it], crate::Xf { k: 1.5, d: [10.0, 0.0] }, false, None); assert_eq!(tom_tat(&b.geo, id), t); let q = b.strokes[m[0] as usize].bbox; assert!(((q.x1 - q.x0) / (r.x1 - r.x0) - 1.5).abs() < 0.03, "{l}"); let (m, _) = b.xoay(&m, [500.0, 500.0], 0.7, &[], &[]); assert_eq!(m.len(), 1); assert_eq!(tom_tat(&b.geo, id), t); b.undo(); b.undo(); assert_eq!(b.strokes.iter().filter(|s| s.alive).count(), 1);
            // lưu rồi mở lại
            b.transform(&[it], crate::Xf { k: 0.8, d: [0.0; 2] }, false, None); let mut le = crate::store::Lesson::default(); le.pages[0].1 = b; let (q, _, _) = crate::store::Lesson::parse(&le.full()).unwrap(); let g2 = &q.pages[0].1.geo; assert_eq!(tom_tat(g2, id), t); let mut g3 = (**g2).clone(); let tk = tay(&g3, id, &g3.eval())[0].0; let r = g3.drag(tk, [0.0; 2], [15.0, -15.0]); assert!(g3.affected(&r)[id as usize]); }
    }
    #[test] fn chay_thi_lap_lai() { for l in 0..HINH.len() { let mut g = Geo::default(); let id = them(&mut g, l, [900.0, 800.0], 1.0, 0, PEN); let Some(t) = tay_chay(&g, id) else { continue }; let a = net(&g, id); chay(&mut g, t, 0.35); let b = net(&g, id); assert!(l == PHAN_TU + 9 || a.len() != b.len() || a.iter().zip(&b).any(|(a, b)| a != b), "{l}"); for _ in 0..300 { chay(&mut g, t, 0.05); net(&g, id); } } }
    #[test] fn goc_theo_pi() { assert_eq!(theo_pi(PI / 3.0), "π/3"); assert_eq!(theo_pi(-PI * 5.0 / 6.0), "−5π/6"); assert_eq!(theo_pi(PI), "π"); assert_eq!(theo_pi(0.0), "0"); assert_eq!(theo_pi(1.0), "1"); }
    #[test] fn dat_trong_trang() { for (l, _) in HINH.iter().enumerate() { let (p, k) = cho_dat(l, [10.0, 10.0], [10.0, 10.0], PEN, SO_LIEU, 2500.0); let mut g = Geo::default(); let id = them(&mut g, l, p, k, SO_LIEU, PEN); let r = khung(&net(&g, id)); assert!(r.x0 > 0.0 && r.y0 > 0.0 && r.x1 < 2500.0, "{l} {r:?}"); let mut d = THU_TU; d.sort(); assert!(l >= PHAN_TU || d[l] == l as u16); } }
}
