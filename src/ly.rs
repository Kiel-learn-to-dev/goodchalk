//! Hình Lý sống: kéo một điểm thì cả hình tính lại theo công thức.
//! Mỗi hình là một nút `K::Ly`: i = [gốc, ba tay kéo], f = [loại, có ghi số liệu]. Tay kéo là `K::Off` ẩn, nên chọn, dời, phóng, lưu đều dùng chung với hình khác.
use crate::{geo::*, hinhmau::{khung, But}, Seg};
use std::f32::consts::{PI, TAU};
type P = [f32; 2];

/// Tên hình trong bảng chọn, theo số loại.
pub const TEN: [&str; 14] = ["Thấu kính hội tụ", "Thấu kính phân kì", "Gương cầu lõm", "Gương cầu lồi", "Gương phẳng", "Dao động điều hòa", "Vòng tròn lượng giác", "Sóng hình sin", "Sóng dừng", "Giao thoa sóng nước", "Khe Young", "Mạch có biến trở", "Mạch nối tiếp", "Mạch song song"];
/// Vị trí ban đầu của ba tay kéo so với gốc.
const DAU: [[P; 3]; 14] = [[[-330.0, -110.0], [165.0, 0.0], [0.0; 2]], [[-330.0, -165.0], [-165.0, 0.0], [0.0; 2]], [[-440.0, -110.0], [-165.0, 0.0], [0.0; 2]], [[-275.0, -110.0], [165.0, 0.0], [0.0; 2]], [[-220.0, -110.0], [0.0; 2], [0.0; 2]],
    [[0.0, -110.0], [330.0, 0.0], [110.0, 0.0]], [[0.0, -110.0], [330.0, 0.0], [77.0, -77.0]], [[110.0, -82.5], [275.0, 0.0], [0.0; 2]], [[660.0, 0.0], [110.0, -82.5], [0.0; 2]], [[165.0, 0.0], [0.0, -88.0], [165.0, -220.0]], [[605.0, 0.0], [0.0, -55.0], [0.0, -55.0]],
    [[50.0, 0.0], [0.0; 2], [0.0; 2]], [[20.0, 0.0], [35.0, 0.0], [0.0; 2]], [[30.0, 0.0], [60.0, 0.0], [0.0; 2]]];
/// Số tay kéo của từng loại.
const SO: [usize; 14] = [2, 2, 2, 2, 1, 3, 3, 2, 2, 3, 3, 3, 3, 3];

pub fn them(g: &mut Geo, loai: u8, at: P, so: bool, pen: Pen) -> u32 {
    let loai = loai as usize % TEN.len(); let mut an = |k: K, i: u32, f: P| { g.n.push(Node { k, i: [i, 0, 0, 0], f, pen, line: 0, name: 0, item: NONE, vis: false }); g.n.len() as u32 - 1 };
    let o = an(K::Free, 0, at); let mut i = [o; 4]; for k in 0..SO[loai] { i[k + 1] = an(K::Off, o, DAU[loai][k]); }
    g.n.push(Node { k: K::Ly, i, f: [loai as f32, so as u8 as f32], pen, line: 0, name: 0, item: NONE, vis: true }); g.n.len() as u32 - 1
}
fn loai(n: &Node) -> usize { (n.f[0].max(0.0) as usize).min(TEN.len() - 1) }
fn nac(x: f32, b: f32) -> f32 { (x / b).round() * b }
fn kep(x: f32, a: f32, b: f32, buoc: f32) -> f32 { nac(x, buoc).clamp(a, b) }
/// Số đo tay kéo, đơn vị bảng, so với gốc.
fn tay3(g: &Geo, n: &Node) -> [P; 3] { let t = |k: usize| if n.i[k] == n.i[0] { [0.0; 2] } else { g.n[n.i[k] as usize].f }; [t(1), t(2), t(3)] }

/// Sau khi kéo: đưa tay kéo về trong khoảng cho phép và làm tròn số đo.
pub fn chinh(g: &mut Geo, id: u32) {
    let Some((j, k)) = g.n.iter().enumerate().find_map(|(j, n)| if n.k == K::Ly { (1..4).find(|&k| n.i[k] == id && n.i[0] != id).map(|k| (j, k)) } else { None }) else { return };
    let h = tay3(g, &g.n[j]); let q = h[k - 1]; let cao = |y: f32, a: f32, b: f32| { let y = nac(y, 5.5); if y.abs() < a { if y > 0.0 { a } else { -a } } else { y.clamp(-b, b) } };
    let r = match (loai(&g.n[j]), k) {
        (0..=4, 1) => [kep(q[0], -880.0, -27.5, 5.5), cao(q[1], 27.5, 330.0)], (0 | 3, 2) => [kep(q[0], 55.0, 440.0, 5.5), 0.0], (1 | 2, 2) => [kep(q[0], -440.0, -55.0, 5.5), 0.0],
        (5, 1) => [(nac(q[0] / h[1][0], 1.0 / 24.0) * h[1][0]).clamp(0.0, h[1][0] * 23.0 / 24.0), kep(q[1], -275.0, -27.5, 13.75)],
        (5, 2) => [kep(q[0], 110.0, 660.0, 11.0), 0.0], (5, _) => [q[0].clamp(0.0, 2.2 * h[1][0]), 0.0],
        (6, 1) => [0.0, kep(q[1], -220.0, -55.0, 13.75)], (6, 2) => [kep(q[0], 165.0, 660.0, 11.0), 0.0], (6, _) => { let l = q[0].hypot(q[1]).max(1.0); let r = h[0][1].abs(); [q[0] / l * r, q[1] / l * r] }
        (7, 1) => [q[0].rem_euclid(h[1][0]), kep(q[1], -220.0, -27.5, 13.75)], (7, _) => [kep(q[0], 110.0, 550.0, 11.0), 0.0],
        (8, 1) => [kep(q[0], 330.0, 1210.0, 27.5), 0.0], (8, _) => { let n = (h[0][0] / (2.0 * q[0].max(1.0))).round().clamp(1.0, 8.0); [h[0][0] / (2.0 * n), kep(q[1], -165.0, -27.5, 13.75)] }
        (9, 1) => [kep(q[0], 82.5, 330.0, 5.5), 0.0], (9, 2) => [0.0, kep(q[1], -220.0, -55.0, 5.5)], (9, _) => [q[0].clamp(-550.0, 550.0), q[1].clamp(-385.0, 385.0)],
        (10, 1) => [kep(q[0], 330.0, 990.0, 11.0), 0.0], (10, 2) => [0.0, kep(q[1], -110.0, -33.0, 5.5)], (10, _) => [0.0, q[1].clamp(-260.0, 260.0)],
        (11.., 3) => [kep(q[0], -55.0, 60.0, 5.0), 0.0], (11.., _) => [kep(q[0], 0.0, 100.0, 5.0), 0.0], _ => q,
    };
    g.n[id as usize].f = r;
    // đổi một số đo thì các tay còn lại vẫn nằm đúng trên hình
    let l = loai(&g.n[j]); let i = g.n[j].i; let h = tay3(g, &g.n[j]);
    if l == 5 && k == 2 { g.n[i[1] as usize].f[0] = (nac(h[0][0] / q[0].max(1.0), 1.0 / 24.0) * h[1][0]).clamp(0.0, h[1][0] * 23.0 / 24.0); g.n[i[3] as usize].f[0] = h[2][0].min(2.2 * h[1][0]); }
    if l == 6 && k == 1 { let v = h[2]; let d = v[0].hypot(v[1]).max(1.0); let r = h[0][1].abs(); g.n[i[3] as usize].f = [v[0] / d * r, v[1] / d * r]; }
    if l == 7 && k == 2 { g.n[i[1] as usize].f[0] = h[0][0].rem_euclid(h[1][0]); }
    if l == 8 && k == 1 { let n = (h[0][0] / (2.0 * h[1][0])).round().clamp(1.0, 8.0); g.n[i[2] as usize].f[0] = h[0][0] / (2.0 * n); }
}

/// Chỗ kéo được trên hình, tọa độ bảng. Gốc hình đứng đầu, kéo gốc là dời cả hình.
pub fn tay(g: &Geo, id: u32, pos: &[P]) -> Vec<(u32, P)> {
    let n = &g.n[id as usize]; let o = pos[n.i[0] as usize]; let l = loai(n); let h = tay3(g, n); let k = ti(g, n); let c = |p: P| [o[0] + p[0] * k, o[1] + p[1] * k];
    let goc = match l { 11.. => [0.0, 20.0], 9 => [0.0, 0.0], _ => [0.0, 0.0] }; let mut v = vec![(n.i[0], c(goc))];
    for t in 1..=SO[l] { let q = h[t - 1]; let p = match (l, t) { (5, 3) => [q[0], -h[0][1].abs() * (TAU * (q[0] - h[0][0]) / h[1][0]).cos()], (6, 2) => [vong_x(h) + q[0], 0.0], (10, 3) => [h[0][0], q[1]], (11.., 3) => [q[0], -165.0], (11, 1) => [q[0] - 50.0, 70.0], (12, 1) => [q[0] - 160.0, 70.0], (12, 2) => [q[0] + 60.0, 70.0], (13, 1) => [q[0] - 50.0, 10.0], (13, 2) => [q[0] - 50.0, 120.0], _ => q }; v.push((n.i[t], c(p))); }
    v
}
/// Phóng to cả hình thì tay kéo phóng theo, nên tỉ lệ luôn là 1.
fn ti(_: &Geo, _: &Node) -> f32 { 1.0 }
/// Tay kéo gần chỗ bấm nhất.
pub fn cam(g: &Geo, pos: &[P], p: P, rad: f32) -> Option<u32> {
    let mut v: Vec<(f32, u32)> = vec![]; for (i, n) in g.n.iter().enumerate() { if n.k == K::Ly && n.vis { for (k, (id, q)) in tay(g, i as u32, pos).into_iter().enumerate() { let d = dist(q, p); if d < rad { v.push((d + if k == 0 { rad * 0.3 } else { 0.0 }, id)); } } } }
    v.into_iter().min_by(|a, b| a.0.total_cmp(&b.0)).map(|q| q.1)
}
fn vong_x(h: [P; 3]) -> f32 { h[0][1].abs() + 82.5 }

// ---- nét ----
struct Ve { b: But, o: P }
impl Ve {
    fn c(&self, p: P) -> P { [p[0] + self.o[0], p[1] + self.o[1]] }
    fn net(&mut self, v: &[P], w: f32, dut: u8) { let v: Vec<P> = v.iter().map(|p| self.c(*p)).collect(); self.b.net(&v, w, dut); }
    fn dau(&mut self, a: P, b: P, w: f32, l: f32) { let d = dist(a, b).max(1e-3); let u = [(a[0] - b[0]) / d * l, (a[1] - b[1]) / d * l]; for s in [0.42f32, -0.42] { let (y, x) = s.sin_cos(); self.net(&[b, [b[0] + u[0] * x - u[1] * y, b[1] + u[0] * y + u[1] * x]], w, 0); } }
    fn mui(&mut self, a: P, b: P, w: f32, dut: u8) { self.net(&[a, b], w, dut); self.dau(a, b, w, 15.0f32.min(dist(a, b) * 0.45)); }
    /// Tia sáng: mũi tên ở giữa.
    fn tia(&mut self, a: P, b: P) { self.net(&[a, b], 0.7, 0); if dist(a, b) > 45.0 { let m = [a[0] + (b[0] - a[0]) * 0.55, a[1] + (b[1] - a[1]) * 0.55]; self.dau(a, m, 0.7, 12.0); } }
    fn chu(&mut self, p: P, t: &str, h: f32) { let p = self.c(p); self.b.chu(p, h, t, 0.75); }
    /// Chữ căn theo mép trái.
    fn trai(&mut self, p: P, t: &str, h: f32) { let w = crate::hinhmau::chu_net(t, h).1; self.chu([p[0] + w / 2.0, p[1]], t, h); }
    fn cham(&mut self, p: P) { let r = self.b.pen.base * 1.1 + 1.2; let p = self.c(p); self.b.cham(p, r); }
    fn tron(&mut self, c: P, r: f32, w: f32, dut: u8) { let v: Vec<P> = (0..=72).map(|i| { let t = i as f32 / 72.0 * TAU; [c[0] + r * t.cos(), c[1] + r * t.sin()] }).collect(); self.net(&v, w, dut); }
}
fn viet(v: f32, n: i32) -> String { let k = 10f32.powi(n); let r = (v * k).round() / k; let r = if r == 0.0 { 0.0 } else { r }; format!("{r}").replace('.', ",").replace('-', "−") }
/// Góc theo π, dạng phân số tối giản mẫu 12.
fn theo_pi(a: f32) -> String {
    let k = (a / PI * 12.0).round() as i32; if k == 0 { return "0".into(); } let (mut x, mut y) = (k.abs(), 12); while y != 0 { (x, y) = (y, x % y); } let (t, m) = (k.abs() / x, 12 / x);
    format!("{}{}π{}", if k < 0 { "−" } else { "" }, if t == 1 { String::new() } else { t.to_string() }, if m == 1 { String::new() } else { format!("/{m}") })
}

pub fn build(g: &Geo, id: u32, pos: &[P], out: &mut Vec<Seg>) {
    let n = &g.n[id as usize]; let l = loai(n); let h = tay3(g, n); let so = n.f[1] > 0.5; let mut v = Ve { b: But::new(Pen { base: n.pen.base.min(6.0), ..n.pen }, true), o: pos[n.i[0] as usize] };
    if h.iter().flatten().any(|x| !x.is_finite()) { return; }
    match l { 0..=4 => quang(&mut v, l, h, so), 5 => dao_dong(&mut v, h, so), 6 => vong(&mut v, h, so), 7 => song(&mut v, h, so), 8 => dung(&mut v, h, so), 9 => giao_thoa(&mut v, h, so), 10 => young(&mut v, h, so), _ => mach(&mut v, l, h) }
    out.append(&mut v.b.out);
}

/// Một ô bảng 55 đơn vị ứng với 10 cm.
const CM: f32 = 5.5;
fn quang(v: &mut Ve, l: usize, h: [P; 3], so: bool) {
    let guong = l >= 2; let d = -h[0][0]; let y = h[0][1]; let f = match l { 0 | 2 => h[1][0].abs(), 1 | 3 => -h[1][0].abs(), _ => f32::INFINITY };
    let vo = l != 4 && (d - f).abs() < 1.0; let d2 = if l == 4 { -d } else if vo { f32::INFINITY } else { d * f / (d - f) }; let k = if l == 4 { 1.0 } else { -d2 / d }; let s = if guong { -1.0 } else { 1.0 };
    let xa = vo || d2.abs() > 1320.0; let (ax, ay) = (s * d2, y * k); let that = d2 > 0.0;
    // nửa chiều cao thấu kính, gương: đủ cho hai tia
    let cao = (y.abs() + 45.0).max(120.0); let xf = if xa { 700.0 } else if that { d2 * 1.12 + 30.0 } else { 330.0f32.max(d * 0.9) }; let (mut tr, mut ph) = (-d - 60.0, if guong { 90.0 } else { xf.min(1450.0) });
    if l != 4 { tr = tr.min(-2.0 * f.abs() - 30.0); if !guong { ph = ph.max(2.0 * f.abs() + 30.0); } } if guong && that && !xa { tr = tr.min(-d2 - 60.0); } if guong && !that && !xa { ph = ph.max(-d2 + 50.0); }
    if l != 4 { v.net(&[[tr, 0.0], [ph, 0.0]], 0.55, 0); }
    if !guong { v.net(&[[0.0, -cao], [0.0, cao]], 0.9, 0); for e in [-cao, cao] { let t = if l == 0 { -14.0 } else { 14.0 } * e.signum(); for x in [-12.0, 12.0] { v.net(&[[0.0, e], [x, e + t]], 0.9, 0); } } }
    else { let c = match l { 2 => -22.0, 3 => 22.0, _ => 0.0 }; let mut q = vec![[0.0, -cao], [0.0, cao]]; if c != 0.0 { q.insert(0, [c, -cao - 20.0]); q.push([c, cao + 20.0]); } v.net(&q, 0.95, 0); let n = (cao / 11.0) as i32; for i in -n + 1..=n { let t = i as f32 * 11.0; v.net(&[[0.0, t], [11.0, t - 11.0]], 0.45, 0); } }
    // tiêu điểm và điểm cách 2f đánh vạch
    if l != 4 { let mut m = vec![(-f.abs(), 9.0), (-2.0 * f.abs(), 5.0)]; if !guong { m.extend([(f.abs(), 9.0), (2.0 * f.abs(), 5.0)]); } else if l == 3 { m = vec![(f.abs(), 9.0)]; } for (x, t) in m { if x < ph { v.net(&[[x, -t], [x, t]], 0.7, 0); } } }
    let den = |p: P, q: P, x: f32| { let t = (x - p[0]) / (q[0] - p[0]); [x, p[1] + (q[1] - p[1]) * t] }; let b = [-d, y]; v.mui([-d, 0.0], b, 1.0, 0);
    // hai tia tới, và điểm mà tia ló đi tới hay có vẻ xuất phát từ đó
    let dat = if l == 4 { [[0.0, 0.0], [0.0, -y * 0.7]] } else { [[0.0, y], [0.0, 0.0]] }; let duoi = if !guong { ph } else if l == 4 { -(d + 60.0) } else { tr };
    for (i, m) in dat.iter().enumerate() {
        v.tia(b, *m); let huong = if i == 1 && !guong { [100.0, -y / d * -100.0] } else if xa { [s * 100.0, m[1] - y / d * 100.0 + if i == 0 { 0.0 } else { 0.0 }] } else { [ax, ay] }; let huong = if i == 1 && !guong { [100.0, -y * 100.0 / d * 1.0] } else { huong };
        let r = if xa { if guong { [-100.0, m[1] - y / d * 100.0] } else { [100.0, m[1] - y / d * 100.0] } } else { huong }; let mut c = den(*m, r, duoi); if (c[1] - m[1]).abs() > 420.0 { let t = 420.0 / (c[1] - m[1]).abs(); c = [m[0] + (c[0] - m[0]) * t, m[1] + (c[1] - m[1]) * t]; }
        v.tia(*m, c); if !that && !xa { v.net(&[*m, [ax, ay]], 0.55, 1); }
    }
    if !xa { v.mui([ax, 0.0], [ax, ay], 1.0, if that { 0 } else { 1 }); }
    if l == 4 { v.net(&[[-d, 0.0], [d, 0.0]], 0.45, 1); }
    if so { let r = khung(&v.b.out); let y0 = r.y1 - v.o[1] + 40.0; let x0 = -d; let c = |x: f32| viet(x / CM, 1); let mut t = vec![]; if l != 4 { t.push(format!("f = {} cm", c(f))); } t.push(format!("d = {} cm", c(d))); if xa && vo { t.push("ảnh ở vô cực".into()); } else { t.push(format!("d' = {} cm", c(d2))); t.push(format!("k = {}", viet(k, 2))); }
        v.trai([x0, y0], &t.join(";  "), 27.0); if !vo { let lon = if (k.abs() - 1.0).abs() < 0.005 { "bằng vật" } else if k.abs() > 1.0 { "lớn hơn vật" } else { "nhỏ hơn vật" }; v.trai([x0, y0 + 42.0], &format!("Ảnh {}, {} chiều, {}", if that { "thật" } else { "ảo" }, if k > 0.0 { "cùng" } else { "ngược" }, lon), 27.0); } }
}

/// Li độ 27,5 đơn vị ứng với 1 cm, thời gian 110 đơn vị ứng với 1 s.
const LI: f32 = 27.5; const GIAY: f32 = 110.0;
fn truc(v: &mut Ve, x0: f32, x1: f32, y: f32, ngang: &str, doc: &str) { v.mui([x0 - 25.0, 0.0], [x1, 0.0], 0.6, 0); v.mui([x0, y], [x0, -y], 0.6, 0); v.chu([x1 - 6.0, 25.0], ngang, 27.0); v.chu([x0 - 22.0, -y + 8.0], doc, 27.0); }
fn cong(v: &mut Ve, a: f32, b: f32, w: f32, dut: u8, f: impl Fn(f32) -> f32) { let n = ((b - a).abs() / 5.0).ceil().max(2.0) as i32; let q: Vec<P> = (0..=n).map(|i| { let x = a + (b - a) * i as f32 / n as f32; [x, f(x)] }).collect(); v.net(&q, w, dut); }
fn dao_dong(v: &mut Ve, h: [P; 3], so: bool) {
    let (a, t0, tt, t) = (h[0][1].abs(), h[0][0], h[1][0], h[2][0]); let x = |s: f32| -a * (TAU * (s - t0) / tt).cos(); let e = 2.2 * tt; truc(v, 0.0, e + 55.0, a + 55.0, "t", "x"); cong(v, 0.0, e, 1.0, 0, x);
    for y in [-a, a] { v.net(&[[0.0, y], [e, y]], 0.45, 1); } v.chu([-24.0, -a], "A", 25.0); v.chu([-32.0, a], "−A", 25.0); v.net(&[[tt, -8.0], [tt, 8.0]], 0.7, 0); v.chu([tt, 27.0], "T", 25.0);
    let m = [t, x(t)]; v.net(&[[t, 0.0], m], 0.5, 1); v.net(&[m, [0.0, m[1]]], 0.5, 1); v.cham(m);
    if so { let mut p = -TAU * t0 / tt; if p <= -PI - 0.01 { p += TAU; } ghi_dao_dong(v, a, tt, p, Some(t), -m[1], 0.0, a + 100.0); }
}
fn ghi_dao_dong(v: &mut Ve, a: f32, tt: f32, p: f32, t: Option<f32>, x: f32, x0: f32, y0: f32) {
    let w = 2.0 * GIAY / tt; let w = if (w - 1.0).abs() < 0.005 { "π".into() } else { format!("{}π", viet(w, 2)) }; let q = theo_pi(p); let q = if q == "0" { String::new() } else if let Some(r) = q.strip_prefix('−') { format!(" − {r}") } else { format!(" + {q}") };
    v.trai([x0, y0], &format!("x = {}cos({w}t{q}) (cm)", viet(a / LI, 1)), 28.0); v.trai([x0, y0 + 43.0], &format!("A = {} cm;  T = {} s;  {}x = {} cm", viet(a / LI, 1), viet(tt / GIAY, 1), t.map_or(String::new(), |t| format!("t = {} s;  ", viet(t / GIAY, 2))), viet(x / LI, 1)), 27.0);
}
fn vong(v: &mut Ve, h: [P; 3], so: bool) {
    let (r, tt, m) = (h[0][1].abs(), h[1][0], h[2]); let g = vong_x(h);
    // trục x hướng lên, pha tính từ trục x, ngược chiều kim đồng hồ
    let p = (-m[0]).atan2(-m[1]).rem_euclid(TAU); let e = g + 1.6 * tt; v.tron([0.0, 0.0], r, 0.8, 0); v.mui([0.0, r + 35.0], [0.0, -r - 50.0], 0.6, 0); v.chu([-22.0, -r - 42.0], "x", 27.0); v.net(&[[-r - 20.0, 0.0], [r + 20.0, 0.0]], 0.5, 0); v.mui([0.0, 0.0], m, 1.0, 0);
    let q: Vec<P> = (0..=24).map(|i| { let t = p * i as f32 / 24.0; [-r * 0.28 * t.sin(), -r * 0.28 * t.cos()] }).collect(); if p > 0.15 { v.net(&q, 0.6, 0); }
    truc(v, g, e + 45.0, r + 45.0, "t", "x"); cong(v, g, e, 1.0, 0, |x| -r * (TAU * (x - g) / tt).cos()); let c = [g + p / TAU * tt, m[1]]; v.net(&[m, c], 0.5, 1); v.net(&[c, [c[0], 0.0]], 0.5, 1); v.cham(m); v.cham(c); v.net(&[[g + tt, -8.0], [g + tt, 8.0]], 0.7, 0); v.chu([g + tt, 27.0], "T", 25.0);
    if so { ghi_dao_dong(v, r, tt, 0.0, Some(p / TAU * tt), -m[1], g, r + 90.0); v.chu([0.0, r + 70.0], &format!("ωt = {} rad", viet(p, 2)), 27.0); }
}
fn song(v: &mut Ve, h: [P; 3], so: bool) {
    let (a, x0, la) = (h[0][1].abs(), h[0][0], h[1][0]); let e = (2.4 * la).max(660.0); truc(v, 0.0, e + 55.0, a + 60.0, "x", "u"); cong(v, 0.0, e, 1.0, 0, |x| -a * (TAU * (x - x0) / la).cos());
    // hai đỉnh liên tiếp cách nhau một bước sóng
    let y = -a - 30.0; for x in [x0, x0 + la] { v.net(&[[x, -a + 4.0 - 10.0], [x, y - 8.0]], 0.45, 0); } v.mui([x0 + la / 2.0, y], [x0, y], 0.55, 0); v.mui([x0 + la / 2.0, y], [x0 + la, y], 0.55, 0); v.chu([x0 + la / 2.0, y - 24.0], "λ", 28.0);
    let d = x0 + la / 2.0; v.mui([d, 0.0], [d, a], 0.55, 0); v.chu([d + 20.0, a * 0.5], "A", 25.0); v.mui([e - 60.0, -a - 34.0], [e + 40.0, -a - 34.0], 0.8, 0); v.chu([e - 10.0, -a - 60.0], "v", 27.0);
    if so { v.trai([0.0, a + 95.0], &format!("A = {} cm;  λ = {} cm", viet(a / LI, 1), viet(la / CM, 0)), 27.0); }
}
fn dung(v: &mut Ve, h: [P; 3], so: bool) {
    let (l, a) = (h[0][0], h[1][1].abs()); let n = (l / (2.0 * h[1][0])).round().clamp(1.0, 8.0) as i32; let f = |x: f32| a * (PI * n as f32 * x / l).sin(); cong(v, 0.0, l, 1.0, 0, |x| -f(x)); cong(v, 0.0, l, 0.7, 1, f); v.net(&[[0.0, 0.0], [l, 0.0]], 0.4, 1);
    for (x, s) in [(0.0, -1.0f32), (l, 1.0)] { v.net(&[[x, -45.0], [x, 45.0]], 0.9, 0); for i in -3..=4 { let t = i as f32 * 11.0; v.net(&[[x, t], [x + s * 11.0, t - 9.0]], 0.45, 0); } } for i in 1..n { v.cham([l * i as f32 / n as f32, 0.0]); }
    let c = l / n as f32; let y = a + 32.0; v.mui([c / 2.0, y], [0.0, y], 0.55, 0); v.mui([c / 2.0, y], [c, y], 0.55, 0); v.chu([c / 2.0, y + 26.0], "λ/2", 26.0);
    if so { v.trai([c + 40.0, y + 26.0], &format!("{n} bụng, {} nút;  ℓ = {} cm;  λ = {} cm", n + 1, viet(l / CM, 0), viet(2.0 * c / CM, 1)), 27.0); }
}
fn giao_thoa(v: &mut Ve, h: [P; 3], so: bool) {
    let (c, la, m) = (h[0][0], h[1][1].abs(), h[2]); let (w, t) = (550.0, 385.0); v.net(&[[-c, 0.0], [c, 0.0]], 0.45, 1); v.net(&[[0.0, -t], [0.0, t]], 0.9, 0);
    // vân cực đại nét liền, vân cực tiểu nét đứt: |d2 - d1| = kλ và (k + 1/2)λ
    for i in 1..40 { let a = i as f32 * la / 4.0; if a >= c - 0.5 { break; } let b = (c * c - a * a).sqrt(); let y1 = t.min(b * ((w / a).powi(2) - 1.0).max(0.0).sqrt()); for s in [-1.0, 1.0] { let q: Vec<P> = (0..=60).map(|j| { let y = -y1 + 2.0 * y1 * j as f32 / 60.0; [s * a * (1.0 + (y / b).powi(2)).sqrt(), y] }).collect(); v.net(&q, if i % 2 == 0 { 0.75 } else { 0.55 }, (i % 2) as u8); } }
    v.cham([-c, 0.0]); v.cham([c, 0.0]); v.net(&[[-c, 0.0], m, [c, 0.0]], 0.7, 0); v.cham(m);
    // độ dài một bước sóng để so sánh
    let x = -w; v.net(&[[x, 0.0], [x, -la]], 0.6, 0); for y in [0.0, -la] { v.net(&[[x - 8.0, y], [x + 8.0, y]], 0.6, 0); } v.chu([x - 24.0, -la / 2.0], "λ", 28.0);
    if so { let (d1, d2) = (dist(m, [-c, 0.0]), dist(m, [c, 0.0])); let k = (d2 - d1) / la; let r = k.abs().fract(); let loai = if r < 0.04 || r > 0.96 { ": cực đại" } else if (r - 0.5).abs() < 0.04 { ": cực tiểu" } else { "" }; v.trai([-w, t + 40.0], &format!("d₁ = {} cm;  d₂ = {} cm;  λ = {} cm;  d₂ − d₁ = {}λ{loai}", viet(d1 / CM, 1), viet(d2 / CM, 1), viet(la / CM, 1), viet(k, 2)), 27.0); }
}
fn young(v: &mut Ve, h: [P; 3], so: bool) {
    let (l, a, y) = (h[0][0], h[1][1].abs(), h[2][1]); let t = 275.0; let i = (5.0 * l / (2.0 * a) * 1.2).clamp(12.0, 200.0); let e = 7.0; v.net(&[[0.0, -t * 0.7], [0.0, -a - e]], 1.0, 0); v.net(&[[0.0, -a + e], [0.0, a - e]], 1.0, 0); v.net(&[[0.0, a + e], [0.0, t * 0.7]], 1.0, 0); v.net(&[[l, -t], [l, t]], 1.0, 0); v.net(&[[0.0, 0.0], [l, 0.0]], 0.45, 1);
    v.cham([-150.0, 0.0]); for s in [-a, a] { v.tia([-150.0, 0.0], [0.0, s]); v.tia([0.0, s], [l, y]); } v.cham([l, y]);
    // cường độ sáng trên màn, vân sáng là chỗ nhô ra
    let q: Vec<P> = (0..=220).map(|j| { let s = -t + 2.0 * t * j as f32 / 220.0; [l + 18.0 + 60.0 * (PI * s / i).cos().powi(2), s] }).collect(); v.net(&q, 0.7, 0); let x = l + 105.0; if i < 2.0 * t { v.net(&[[x - 20.0, 0.0], [x + 8.0, 0.0]], 0.5, 0); v.net(&[[x - 20.0, -i], [x + 8.0, -i]], 0.5, 0); v.net(&[[x, 0.0], [x, -i]], 0.6, 0); v.chu([x + 22.0, -i / 2.0], "i", 28.0); }
    let y1 = t * 0.7 + 35.0; v.mui([l / 2.0, y1], [0.0, y1], 0.5, 0); v.mui([l / 2.0, y1], [l, y1], 0.5, 0); v.chu([l / 2.0, y1 + 25.0], "D", 26.0); v.mui([-26.0, 0.0], [-26.0, -a], 0.5, 0); v.mui([-26.0, 0.0], [-26.0, a], 0.5, 0); v.chu([-46.0, 0.0], "a", 26.0);
    // λ cố định; tỉ lệ i theo D và a đúng, còn độ lớn vẽ phóng to
    if so { let k = -y / i; let r = k.abs().fract(); let loai = if r < 0.05 || r > 0.95 { format!(": vân sáng bậc {}", k.abs().round()) } else if (r - 0.5).abs() < 0.05 { format!(": vân tối thứ {}", (k.abs() + 0.5).round()) } else { String::new() }; v.trai([0.0, t + 45.0], &format!("i = λD/a;  x = {}i{loai}", viet(k, 2)), 28.0); }
}

/// Điện trở 5 đơn vị ứng với 1 Ω. Nguồn 5 đơn vị ứng với 1 V, giữa thang là 12 V, r = 1 Ω.
fn mach(v: &mut Ve, l: usize, h: [P; 3]) {
    let (r1, r2, e) = (h[0][0] / 5.0, h[1][0] / 5.0, h[2][0] / 5.0 + 12.0); let rn = match l { 11 => r1, 12 => r1 + r2, _ => if r1 + r2 > 0.0 { r1 * r2 / (r1 + r2) } else { 0.0 } }; let i = e / (rn + 1.0); let u = i * rn; let (x, t, d) = (275.0, -110.0, if l == 13 { 150.0 } else { 100.0 });
    // biến trở con chạy: phần từ đầu trái tới con chạy là phần có dòng điện
    let tro = |v: &mut Ve, c: P, r: f32, ten: &str, so: String| { let (a, b) = (c[0] - 50.0, c[0] + 50.0); v.net(&[[a, c[1] - 12.0], [b, c[1] - 12.0], [b, c[1] + 12.0], [a, c[1] + 12.0], [a, c[1] - 12.0]], 0.9, 0); let p = a + r * 5.0; v.net(&[[b, c[1]], [b + 14.0, c[1]], [b + 14.0, c[1] - 34.0], [p, c[1] - 34.0]], 0.7, 0); v.mui([p, c[1] - 34.0], [p, c[1] - 13.0], 0.7, 0); v.chu([c[0], c[1] + 33.0], &format!("{ten} = {} Ω", viet(r, 0)), 25.0); if !so.is_empty() { v.chu([c[0], c[1] + 66.0], &so, 25.0); } };
    v.net(&[[-6.0, t], [-x, t], [-x, -22.0]], 0.8, 0); v.net(&[[6.0, t], [x, t]], 0.8, 0); v.net(&[[-6.0, t - 26.0], [-6.0, t + 26.0]], 0.8, 0); v.net(&[[6.0, t - 13.0], [6.0, t + 13.0]], 1.5, 0); v.chu([-22.0, t - 24.0], "+", 22.0); v.chu([22.0, t - 24.0], "−", 22.0); v.chu([0.0, t + 45.0], &format!("E = {} V, r = 1 Ω", viet(e, 0)), 25.0);
    v.tron([-x, 0.0], 22.0, 0.9, 0); v.chu([-x, 0.0], "A", 25.0); v.chu([-x - 85.0, 0.0], &format!("{} A", viet(i, 2)), 27.0);
    match l {
        11 => { v.net(&[[-x, 22.0], [-x, d], [-50.0, d]], 0.8, 0); v.net(&[[64.0, d], [x, d], [x, t]], 0.8, 0); tro(v, [0.0, d], r1, "R", String::new()); v.net(&[[-110.0, d], [-110.0, d + 90.0], [-22.0, d + 90.0]], 0.7, 0); v.net(&[[22.0, d + 90.0], [110.0, d + 90.0], [110.0, d]], 0.7, 0); v.tron([0.0, d + 90.0], 22.0, 0.9, 0); v.chu([0.0, d + 90.0], "V", 25.0); v.chu([0.0, d + 135.0], &format!("U = {} V", viet(u, 2)), 27.0); }
        12 => { v.net(&[[-x, 22.0], [-x, d], [-160.0, d]], 0.8, 0); v.net(&[[-46.0, d], [60.0, d]], 0.8, 0); v.net(&[[174.0, d], [x, d], [x, t]], 0.8, 0); tro(v, [-110.0, d], r1, "R₁", format!("U₁ = {} V", viet(i * r1, 2))); tro(v, [110.0, d], r2, "R₂", format!("U₂ = {} V", viet(i * r2, 2))); }
        _ => { let (a, b) = (40.0, 150.0); v.net(&[[-x, 22.0], [-x, 95.0], [-150.0, 95.0]], 0.8, 0); v.net(&[[-50.0, a], [-150.0, a], [-150.0, b], [-50.0, b]], 0.8, 0); v.net(&[[64.0, a], [150.0, a], [150.0, b], [64.0, b]], 0.8, 0); v.net(&[[150.0, 95.0], [x, 95.0], [x, t]], 0.8, 0); v.cham([-150.0, 95.0]); v.cham([150.0, 95.0]);
            // một nhánh bằng 0 thì dòng chỉ qua nhánh đó
            let c = |r: f32, q: f32| if r > 0.0 { u / r } else if q > 0.0 { i } else { i / 2.0 }; tro(v, [0.0, a], r1, "R₁", String::new()); tro(v, [0.0, b], r2, "R₂", String::new()); v.trai([165.0, a], &format!("I₁ = {} A", viet(c(r1, r2), 2)), 24.0); v.trai([165.0, b], &format!("I₂ = {} A", viet(c(r2, r1), 2)), 24.0); v.chu([0.0, b + 72.0], &format!("U = {} V", viet(u, 2)), 27.0); }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const PEN: Pen = Pen { color: 0, base: 3.0, feel: crate::Feel { contrast: 0.0, direction: false, kind: 0 } };
    #[test] fn hinh_nao_cung_ve_duoc_khi_keo() {
        for l in 0..TEN.len() as u8 { let mut g = Geo::default(); let id = them(&mut g, l, [1000.0, 900.0], true, PEN);
            for k in 0..=SO[l as usize] { for (x, y) in [(0.0, 0.0), (-9e3, 9e3), (9e3, -9e3), (37.0, 0.0), (-31.0, 13.0), (0.0, -500.0), (165.0, 165.0)] { let mut t = g.clone(); let q = t.n[id as usize].i[k]; if k > 0 { t.drag(q, [0.0; 2], [x, y]); } let pos = t.eval(); let mut o = vec![]; t.build(id, &pos, &mut o); assert!(!o.is_empty() && o.len() < 40000, "{l} {k} {}", o.len()); assert!(o.iter().all(|s| s.a.iter().chain(&s.b).all(|c| c.is_finite() && c.abs() < 4000.0)), "{l} {k} {x} {y}"); assert_eq!(tay(&t, id, &pos).len(), SO[l as usize] + 1); } } }
    }
    #[test] fn keo_vat_qua_tieu_diem_thi_anh_doi() { let mut g = Geo::default(); let id = them(&mut g, 0, [0.0; 2], true, PEN); let v = g.n[id as usize].i[1]; g.drag(v, [0.0; 2], [165.0, 0.0]); assert_eq!(g.n[v as usize].f, [-165.0, -110.0]); g.drag(v, [0.0; 2], [55.0, 0.0]); assert_eq!(g.n[v as usize].f[0], -110.0); }
    #[test] fn goc_theo_pi() { assert_eq!(theo_pi(PI / 3.0), "π/3"); assert_eq!(theo_pi(-PI * 5.0 / 6.0), "−5π/6"); assert_eq!(theo_pi(PI), "π"); assert_eq!(theo_pi(0.0), "0"); }
    #[test] fn du_chu() { for c in "λωπφΩℓ₁₂'−;:()/ảnh thật ngược chiều cực đại vân sáng bậc cùng nhỏ hơn ảo vô".chars() { assert!(c == ' ' || crate::chu::has(crate::hinhmau::chi_so(c).0), "{c}"); } }
}
