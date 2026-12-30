//! Hình dạng orbital s, p; sự lai hóa sp, sp², sp³; xen phủ trục, xen phủ bên và liên kết σ, π trong phân tử.
use crate::{geo::{Pen, P}, hinhmau::cung, phanung::*, phantu::{bau, don, xoay, V}};

const NHIN: [f32; 2] = [28.0, 16.0];
fn chieu(v: V) -> V { xoay(v, NHIN[0], NHIN[1]) }

/// Đường bao một bầu orbital: gốc `o`, hướng `u` trên hình, dài `l`, nửa bề rộng `w`.
fn bau_tai(o: P, u: P, l: f32, w: f32) -> Vec<P> { bau(48).into_iter().map(|p| [o[0] + u[0] * p[0] * l - u[1] * p[1] * w, o[1] + u[1] * p[0] * l + u[0] * p[1] * w]).collect() }
/// Hướng trong không gian thành hướng trên hình và độ ngắn lại khi nhìn xiên.
fn huong(v: V) -> (P, f32) { let q = don(v); let f = q[0].hypot(q[1]); if f < 0.05 { ([0.0, 1.0], 0.35) } else { ([q[0] / f, -q[1] / f], f.max(0.35)) } }
fn s_ao(b: &mut Ban, o: P, r: f32) -> Vec<P> { let v = cung(o[0], o[1], r, r, 0.0, 360.0); b.net.net(&v, 0.85, 0); v }
/// Nét mảnh hơn 0,7 thì là nét đứt.
/// Orbital p: hai bầu bằng nhau nằm hai phía hạt nhân.
fn p_ao(b: &mut Ban, o: P, u: P, l: f32, w: f32, dam: f32) -> [Vec<P>; 2] { [1.0f32, -1.0].map(|s| { let v = bau_tai(o, [u[0] * s, u[1] * s], l, w); b.net.net(&v, dam, (dam < 0.7) as u8); v }) }
/// Orbital lai hóa: một bầu lớn, một bầu nhỏ ở phía đối diện.
fn lai_ao(b: &mut Ban, o: P, u: P, l: f32, w: f32, nho: bool) -> Vec<P> { let v = bau_tai(o, u, l, w); b.net.net(&v, 0.85, 0); if nho { let v = bau_tai(o, [-u[0], -u[1]], l * 0.24, w * 0.42); b.net.net(&v, 0.6, 0); } v }
fn trong(v: &[P], p: P) -> bool { let mut c = false; let mut j = v.len() - 1; for i in 0..v.len() { if (v[i][1] > p[1]) != (v[j][1] > p[1]) && p[0] < (v[j][0] - v[i][0]) * (p[1] - v[i][1]) / (v[j][1] - v[i][1]) + v[i][0] { c = !c; } j = i; } c }
/// Gạch chéo phần chung của hai orbital.
fn xen(b: &mut Ban, a: &[P], c: &[P]) {
    let (mut lo, mut hi) = ([f32::MAX; 2], [f32::MIN; 2]); for p in a { for k in 0..2 { lo[k] = lo[k].min(p[k]); hi[k] = hi[k].max(p[k]); } } let (w, h) = (hi[0] - lo[0], hi[1] - lo[1]); let mut d = 0.0;
    while d < w + h { let mut run: Vec<P> = vec![]; let mut t = 0.0; while t <= h { let p = [lo[0] + d - t, lo[1] + t]; if trong(a, p) && trong(c, p) { run.push(p); } else { if run.len() > 2 { let (x, y) = (run[0], run[run.len() - 1]); b.net.net(&[x, y], 0.5, 0); } run.clear(); } t += 1.5; } if run.len() > 2 { let (x, y) = (run[0], run[run.len() - 1]); b.net.net(&[x, y], 0.5, 0); } d += 9.0; }
}
/// Hai chấm electron cách nhau ngang theo `u`.
fn hai_e(b: &mut Ban, p: P, u: P) { for s in [-6.5, 6.5] { b.cham([p[0] - u[1] * s, p[1] + u[0] * s], 3.4); } }

// ---- hình dạng orbital ----
pub fn hinh_dang(n: &Nhap, pen: Pen) -> Result<Ra, String> {
    let s = n.dong_dau("Nhập s, px, py, pz")?; n.chi(&[])?; let mut b = Ban::moi(pen); let mut x = 0.0; let mut dem = 0;
    for t in s.split(|c: char| c.is_whitespace() || c == ',').filter(|t| !t.is_empty()) {
        let k = match gon(t).as_str() { "s" => 0, "px" => 1, "py" => 2, "pz" => 3, _ => return Err(format!("Chỉ có s, px, py, pz, không có \"{t}\"")) }; dem += 1; if dem > 6 { return Err("Nhiều nhất 6 orbital".into()); } let o = [x, 0.0]; let l = 135.0;
        // trục z lên trên, y sang phải, x về phía người xem
        let truc = [[-0.62f32, 0.62], [1.0, 0.0], [0.0, -1.0]];
        for (i, (u, t)) in truc.iter().zip(["x", "y", "z"]).enumerate() { let d = if i == 0 { 0.9 } else { 1.0 }; let r0 = if k == 0 { 66.0 } else if k == i + 1 { 112.0 * if i == 0 { 0.86 } else { 1.0 } } else { 8.0 }; b.net.net(&[[o[0] - u[0] * l * d, o[1] - u[1] * l * d], [o[0] - u[0] * r0, o[1] - u[1] * r0]], 0.5, 0); b.net.net(&[[o[0] - u[0] * r0, o[1] - u[1] * r0], [o[0] + u[0] * r0, o[1] + u[1] * r0]], 0.5, 1); b.mui([o[0] + u[0] * r0, o[1] + u[1] * r0], [o[0] + u[0] * l * d, o[1] + u[1] * l * d], 0.5); b.ghi([o[0] + u[0] * (l * d + 18.0), o[1] + u[1] * (l * d + 18.0)], 24.0, t, 0); }
        if k == 0 { s_ao(&mut b, o, 64.0); let v = cung(o[0], o[1], 64.0, 18.0, 0.0, 180.0); b.manh(&v); let v = cung(o[0], o[1], 64.0, 18.0, 180.0, 360.0); b.dut(&v); }
        else { let u = truc[k - 1]; let m = u[0].hypot(u[1]); let u = [u[0] / m, u[1] / m]; let l = if k == 1 { 96.0 } else { 110.0 }; p_ao(&mut b, o, u, l, 34.0, 0.9); for s in [-1.0f32, 1.0] { let c = [o[0] + u[0] * l * 0.62 * s, o[1] + u[1] * l * 0.62 * s]; let f = |a0: f32, a1: f32| -> Vec<P> { cung(0.0, 0.0, 10.0, 33.0, a0, a1).into_iter().map(|p| [c[0] + u[0] * p[0] - u[1] * p[1], c[1] + u[1] * p[0] + u[0] * p[1]]).collect() }; b.manh(&f(-90.0, 90.0)); b.dut(&f(90.0, 270.0)); } }
        b.ghi([o[0], 195.0], 32.0, ["AO s", "AO p_{x}", "AO p_{y}", "AO p_{z}"][k], 0); x += 350.0;
    }
    if dem == 0 { return Err("Nhập s, px, py, pz".into()); } Ok(b.xong(""))
}
/// Mô hình Rutherford - Bohr và mô hình hiện đại của nguyên tử hydrogen.
pub fn mo_hinh(n: &Nhap, pen: Pen) -> Result<Ra, String> {
    n.chi(&[])?; let mut b = Ban::moi(pen); let (a, c) = ([0.0, 0.0], [430.0, 0.0]);
    let v = cung(a[0], a[1], 120.0, 120.0, 0.0, 360.0); b.ke(&v); b.cham(a, 9.0); b.cham([a[0] + 85.0, a[1] - 85.0], 6.0); b.ghi([a[0], a[1] + 28.0], 26.0, "+1", 0); b.ghi([a[0] + 102.0, a[1] - 98.0], 26.0, "e", -1);
    // chấm rải theo mật độ xác suất của orbital 1s; vòng nét đứt chứa khoảng 90% xác suất
    let mut r = 20260u32; let mut rnd = || { r = r.wrapping_mul(1664525).wrapping_add(1013904223); (r >> 8) as f32 / (1u32 << 24) as f32 }; let a0 = 120.0 / 2.66; let mut k = 0;
    while k < 420 { let q = -(rnd().max(1e-6).ln() + rnd().max(1e-6).ln() + rnd().max(1e-6).ln()) * a0 / 2.0; let z = 2.0 * rnd() - 1.0; let t = std::f32::consts::TAU * rnd(); let d = q * (1.0 - z * z).sqrt(); if d > 150.0 { continue; } k += 1; if d < 11.0 { continue; } b.cham([c[0] + d * t.cos(), c[1] + d * t.sin()], 1.7); }
    let v = cung(c[0], c[1], 120.0, 120.0, 0.0, 360.0); b.dut(&v); b.cham(c, 7.0);
    b.ghi([a[0], 172.0], 28.0, "Mô hình Rutherford - Bohr", 0); b.ghi([c[0], 172.0], 28.0, "Mô hình hiện đại", 0); b.y = 220.0;
    b.loi(-170.0, "Bohr: electron chuyển động trên quỹ đạo xác định quanh hạt nhân."); b.loi(-170.0, "Hiện đại: electron chuyển động rất nhanh, không theo quỹ đạo xác định, tạo thành đám mây electron."); b.loi(-170.0, "Orbital nguyên tử (AO): khu vực quanh hạt nhân có xác suất tìm thấy electron lớn nhất (khoảng 90%).");
    Ok(b.xong(""))
}

// ---- lai hóa ----
/// chất, nguyên tử xét, lớp ngoài cùng, electron s, p lúc đầu, số AO lai hóa, electron trong từng AO lai hóa, số AO p còn lại
struct Lai { chat: &'static str, nt: &'static str, lop: u8, p: u8, m: usize, e: [u8; 4] }
const fn l(chat: &'static str, nt: &'static str, lop: u8, p: u8, m: usize, e: [u8; 4]) -> Lai { Lai { chat, nt, lop, p, m, e } }
const LAI: [Lai; 15] = [
    l("BeH2", "Be", 2, 0, 2, [1, 1, 0, 0]), l("BeCl2", "Be", 2, 0, 2, [1, 1, 0, 0]), l("CO2", "C", 2, 2, 2, [1, 1, 0, 0]), l("C2H2", "C", 2, 2, 2, [1, 1, 0, 0]),
    l("BF3", "B", 2, 1, 3, [1, 1, 1, 0]), l("BCl3", "B", 2, 1, 3, [1, 1, 1, 0]), l("C2H4", "C", 2, 2, 3, [1, 1, 1, 0]), l("C6H6", "C", 2, 2, 3, [1, 1, 1, 0]), l("HCHO", "C", 2, 2, 3, [1, 1, 1, 0]),
    l("CH4", "C", 2, 2, 4, [1, 1, 1, 1]), l("C2H6", "C", 2, 2, 4, [1, 1, 1, 1]), l("CCl4", "C", 2, 2, 4, [1, 1, 1, 1]), l("SiH4", "Si", 3, 2, 4, [1, 1, 1, 1]), l("NH3", "N", 2, 3, 4, [2, 1, 1, 1]), l("H2O", "O", 2, 4, 4, [2, 2, 1, 1]),
];
const TEN_LAI: [&str; 5] = ["", "", "sp", "sp^{2}", "sp^{3}"];
fn cac_huong(m: usize) -> Vec<V> { match m { 2 => vec![[-1.0, 0.0, 0.0], [1.0, 0.0, 0.0]], 3 => (0..3).map(|i| { let (s, c) = (90.0 + 120.0 * i as f32).to_radians().sin_cos(); [c, s, 0.0] }).collect(), _ => { let mut v = vec![[0.0, 1.0, 0.0]]; v.extend((0..3).map(|i| { let (s, c) = (100.0 + 120.0 * i as f32).to_radians().sin_cos(); [0.943 * c, -0.333, 0.943 * s] })); v } } }
/// Một hàng ô orbital, mỗi ô tối đa hai electron ngược chiều. `e` là số electron từng ô.
fn o_ao(b: &mut Ban, x: f32, y: f32, e: &[u8], ten: &str) -> f32 {
    let c = 40.0; for (i, k) in e.iter().enumerate() { let a = x + i as f32 * c; b.net.net(&[[a, y], [a + c, y], [a + c, y + c], [a, y + c], [a, y]], 0.75, 0); for j in 0..*k { let q = a + c * if *k == 1 { 0.5 } else if j == 0 { 0.33 } else { 0.67 }; let (p, r) = if j == 0 { (y + c - 7.0, y + 7.0) } else { (y + 7.0, y + c - 7.0) }; b.net.net(&[[q, p], [q, r]], 0.65, 0); let s = if j == 0 { 8.0 } else { -8.0 }; b.net.net(&[[q - 5.0, r + s], [q, r], [q + 5.0, r + s]], 0.65, 0); } }
    let w = e.len() as f32 * c; b.ghi([x + w / 2.0, y + c + 20.0], 26.0, ten, 0); w
}
fn trai_p(n: u8) -> [u8; 3] { let mut o = [0; 3]; for i in 0..n as usize { o[i % 3] += 1; } o }
pub fn lai_hoa(n: &Nhap, pen: Pen) -> Result<Ra, String> {
    let s = n.dong_dau("Nhập một chất, ví dụ CH4")?.replace(' ', ""); n.chi(&["ve"])?; let ve = n.lay(&["ve"]).map_or("cahai".into(), gon); let (hinh, o) = match ve.as_str() { "cahai" | "ca2" => (true, true), "hinh" | "hinhorbital" => (true, false), "o" | "oorbital" => (false, true), _ => return Err("Vẽ: hình, ô hoặc cả hai".into()) };
    let q = LAI.iter().find(|q| q.chat == s).ok_or_else(|| format!("Có các chất: {}", LAI.map(|q| q.chat).join(", ")))?; let (m, ten) = (q.m, TEN_LAI[q.m]); let con = 4 - m; let mut b = Ban::moi(pen); let mut y = 0.0;
    if hinh {
        // trước: một AO s và các AO p tham gia; sau: các AO lai hóa cùng gốc, kèm AO p không tham gia
        let co = 78.0; let ps: Vec<(V, &str)> = [([1.0, 0.0, 0.0], "p_{x}"), ([0.0, 1.0, 0.0], "p_{y}"), ([0.0, 0.0, 1.0], "p_{z}")].into_iter().take(m - 1).collect(); let mut x = 0.0; s_ao(&mut b, [x, y], 36.0); b.cham([x, y], 3.5); b.ghi([x, y + 118.0], 28.0, "s", 0);
        for (u, t) in &ps { x += 62.0; b.ghi([x, y], 34.0, "+", 0); x += 100.0; let (d, f) = huong(chieu(*u)); p_ao(&mut b, [x, y], d, co * f.max(0.55), 25.0, 0.85); b.cham([x, y], 3.5); b.ghi([x, y + 118.0], 28.0, t, 0); x += if *t == "p_{x}" { 36.0 } else { 0.0 }; }
        x += 70.0; b.mui([x, y], [x + 130.0, y], 0.85); b.ghi([x + 60.0, y - 24.0], 25.0, "lai hóa", 0); let x1 = x + 330.0; let o = [x1, y]; let nh = |v: V| if m == 3 { xoay(v, 18.0, 38.0) } else { chieu(v) };
        let v: Vec<V> = if m == 2 { vec![[-1.0, 0.0, 0.0], [1.0, 0.0, 0.0]] } else if m == 3 { (0..3).map(|i| { let (s, c) = (90.0 + 120.0 * i as f32).to_radians().sin_cos(); [c, 0.0, s] }).collect() } else { cac_huong(4) };
        for u in v { let (d, f) = huong(if m == 4 { xoay(u, 0.0, 12.0) } else { nh(u) }); lai_ao(&mut b, o, d, 118.0 * f.max(0.5), 30.0, m == 2); } b.cham(o, 4.0); b.ghi([x1, y + 150.0], 28.0, &format!("{m} AO lai hóa {ten}"), 0);
        if con > 0 { let x2 = x1 + 250.0; b.ghi([x1 + 165.0, y], 34.0, "+", 0); let us: Vec<V> = if m == 2 { vec![[0.0, 1.0, 0.0], [0.0, 0.0, 1.0]] } else { vec![[0.0, 1.0, 0.0]] }; for u in us { let (d, f) = huong(chieu(u)); p_ao(&mut b, [x2, y], d, co * f.max(0.55), 25.0, 0.85); } b.cham([x2, y], 3.5); b.ghi([x2, y + 150.0], 28.0, &format!("{con} AO p còn lại"), 0); }
        y += 215.0;
    }
    if o {
        let kich = q.p < 3; let l = q.lop; let mut x = 0.0; let day = y + 95.0; let p0 = trai_p(q.p); b.ghi([x, y - 2.0], 28.0, &format!("{}:", q.nt), -1); x += 62.0;
        let mut cot = |b: &mut Ban, x: f32, s: u8, p: [u8; 3]| -> f32 { let w = o_ao(b, x, day, &[s], &format!("{l}s")); x + w + 14.0 + o_ao(b, x + w + 14.0, day - 62.0, &p, &format!("{l}p")) }; x = cot(&mut b, x, 2, p0);
        if kich { b.mui([x + 24.0, y + 60.0], [x + 144.0, y + 60.0], 0.85); b.ghi([x + 80.0, y + 38.0], 24.0, "kích thích", 0); x += 170.0; x = cot(&mut b, x, 1, trai_p(q.p + 1)); }
        b.mui([x + 24.0, y + 60.0], [x + 144.0, y + 60.0], 0.85); b.ghi([x + 80.0, y + 36.0], 24.0, &format!("lai hóa {ten}"), 0); x += 170.0; x += o_ao(&mut b, x, day - 38.0, &q.e[..m], ten) + 14.0; if con > 0 { let e = if q.p + 2 > m as u8 { vec![1u8; con] } else { vec![0; con] }; o_ao(&mut b, x, day - 62.0, &e, &format!("{l}p")); }
        y += 215.0;
    }
    b.y = y; let (goc, dang) = [("", ""), ("", ""), ("180°", "nằm trên một đường thẳng"), ("120°", "hướng về 3 đỉnh của tam giác đều"), ("109,5°", "hướng về 4 đỉnh của hình tứ diện đều")][m];
    b.loi(0.0, &format!("1 AO s và {} AO p lai hóa tạo {m} AO lai hóa {ten}, {dang}, góc {goc}.", m - 1)); let r = q.e.iter().filter(|e| **e == 2).count(); if r > 0 { b.loi(0.0, &format!("Trong ‹{}›: {r} AO lai hóa chứa cặp electron riêng nên góc liên kết chỉ còn {}.", q.chat, if q.nt == "N" { "107°" } else { "104,5°" })); }
    if con > 0 && q.p + 2 > m as u8 { b.loi(0.0, &format!("{con} AO p không lai hóa của {} xen phủ bên tạo {}.", q.nt, if q.chat == "C6H6" { "hệ liên kết π chung của vòng" } else if con == 1 { "liên kết π" } else { "2 liên kết π" })); }
    Ok(b.xong(""))
}

// ---- xen phủ ----
/// Hai AO xen phủ trục: 0 là s, 1 là p. Trả về nửa bề rộng.
fn xen_truc(b: &mut Ban, o: P, a: u8, c: u8) {
    let ve = |b: &mut Ban, x: f32, k: u8, s: f32| -> Vec<P> { if k == 0 { let v = s_ao(b, [x, o[1]], 44.0); b.cham([x, o[1]], 3.5); v } else { let v = p_ao(b, [x, o[1]], [s, 0.0], 92.0, 28.0, 0.85); b.cham([x, o[1]], 3.5); v.into_iter().next().unwrap() } };
    let t = |k: u8| if k == 0 { 44.0 } else { 92.0 }; let g = t(a) + t(c) - if a == 0 && c == 0 { 30.0 } else { 36.0 }; let v = ve(b, o[0] - g / 2.0, a, 1.0); let w = ve(b, o[0] + g / 2.0, c, -1.0); xen(b, &v, &w);
}
fn rieng(b: &mut Ban, o: P, k: u8, s: f32) { if k == 0 { s_ao(b, o, 44.0); } else { p_ao(b, o, [s, 0.0], 92.0, 28.0, 0.85); } b.cham(o, 3.5); }
pub fn xen_phu(n: &Nhap, pen: Pen) -> Result<Ra, String> {
    let s = n.dong_dau("Nhập các kiểu: s-s, s-p, p-p, bên")?; n.chi(&[])?; let mut b = Ban::moi(pen); let mut y = 0.0; let mut co = [false; 2]; let mut dem = 0;
    for t in s.split(',').map(gon).filter(|t| !t.is_empty()) {
        dem += 1; if dem > 6 { return Err("Nhiều nhất 6 kiểu".into()); } let ab = match t.replace('−', "-").as_str() { "s-s" => (0, 0), "s-p" | "p-s" => (0, 1), "p-p" | "p-ptruc" => (1, 1), "ben" | "p-pben" => (2, 2), _ => return Err(format!("Chưa có kiểu \"{t}\". Có: s-s, s-p, p-p, bên")) };
        if ab.0 < 2 { co[0] = true; let w = |k: u8| if k == 0 { 44.0 } else { 92.0 }; let mut x = 0.0; x += w(ab.0); rieng(&mut b, [x, y], ab.0, 1.0); x += w(ab.0) + 26.0; b.ghi([x, y], 34.0, "+", 0); x += 26.0 + w(ab.1); rieng(&mut b, [x, y], ab.1, 1.0); let _ = x; b.mui([470.0, y], [570.0, y], 0.85); xen_truc(&mut b, [780.0, y], ab.0, ab.1); let t = ["s - s", "s - p", "p - p"][(ab.0 + ab.1) as usize]; b.ghi([1010.0, y - 20.0], 30.0, &format!("Xen phủ trục {t}"), -1); b.ghi([1010.0, y + 22.0], 30.0, &format!("liên kết σ, ví dụ {}", ["‹H2›", "‹HCl›", "‹Cl2›"][(ab.0 + ab.1) as usize]), -1); y += if ab == (0, 0) { 130.0 } else { 120.0 }; }
        else { co[1] = true; y += 50.0; let o = |x: f32| [x, y]; for x in [92.0, 288.0] { p_ao(&mut b, o(x), [0.0, -1.0], 92.0, 28.0, 0.85); b.cham(o(x), 3.5); } b.ghi(o(190.0), 34.0, "+", 0); b.mui([470.0, y], [570.0, y], 0.85); pi(&mut b, [745.0, y], [815.0, y], [0.0, -1.0], 92.0, 0.75); b.dut(&[[690.0, y], [870.0, y]]); b.ghi([1010.0, y - 20.0], 30.0, "Xen phủ bên p - p", -1); b.ghi([1010.0, y + 22.0], 30.0, "liên kết π, ví dụ ‹C2H4›, ‹N2›", -1); y += 180.0; }
    }
    if dem == 0 { return Err("Nhập các kiểu: s-s, s-p, p-p, bên".into()); } b.y = y - 30.0;
    if co[0] { b.loi(0.0, "Xen phủ trục: vùng xen phủ nằm trên đường nối tâm hai nguyên tử, tạo liên kết σ."); } if co[1] { b.loi(0.0, "Xen phủ bên: trục của hai AO song song nhau và vuông góc với đường nối tâm, tạo liên kết π."); } if co == [true, true] { b.loi(0.0, "Vùng xen phủ của liên kết π nhỏ hơn nên liên kết π kém bền hơn liên kết σ."); }
    Ok(b.xong(""))
}
/// `dam` dưới 0,7 thì vẽ nét đứt, dùng cho cặp AO p thứ hai.
/// Hai AO p song song đặt tại `a`, `c`, xen phủ hai phía của trục.
fn pi(b: &mut Ban, a: P, c: P, u: P, l: f32, dam: f32) { let r = ((c[0] - a[0]).hypot(c[1] - a[1]) / 2.0 + 9.0).min(46.0); let v = p_ao(b, a, u, l, r, dam); let w = p_ao(b, c, u, l, r, dam); for k in 0..2 { xen(b, &v[k], &w[k]); } b.cham(a, 3.5); b.cham(c, 3.5); }

const LK: [&str; 14] = ["H2", "HF", "HCl", "HBr", "F2", "Cl2", "Br2", "O2", "N2", "CH4", "NH3", "H2O", "C2H4", "C2H2"];
/// Sơ đồ xen phủ orbital và số liên kết σ, π trong một phân tử.
pub fn trong_phan_tu(n: &Nhap, pen: Pen) -> Result<Ra, String> {
    let s = n.dong_dau("Nhập một chất, ví dụ C2H4")?.replace(' ', ""); n.chi(&[])?; if !LK.contains(&s.as_str()) { return Err(format!("Có các chất: {}", LK.join(", "))); } let mut b = Ban::moi(pen); let chu = |b: &mut Ban, p: P, t: &str| b.ghi(p, 28.0, t, 0);
    // kí hiệu nguyên tử và σ ghi dưới hình để không đè lên orbital
    let duoi = |b: &mut Ban, g: f32, x: &str| { let y = crate::hinhmau::khung(&b.net.out).y1 + 26.0; for s in [-g, g] { b.ghi([s, y], 28.0, x, 0); } b.manh(&[[0.0, 0.0], [0.0, y - 20.0]]); b.ghi([0.0, y], 28.0, "σ", 0); };
    let (sig, pii, loi): (u8, u8, String) = match s.as_str() {
        "H2" => { xen_truc(&mut b, [0.0, 0.0], 0, 0); chu(&mut b, [-29.0, 68.0], "H"); chu(&mut b, [29.0, 68.0], "H"); chu(&mut b, [0.0, -66.0], "σ"); (1, 0, "AO 1s của hai nguyên tử H xen phủ trục.".into()) }
        "HF" | "HCl" | "HBr" => { let (x, p) = match s.as_str() { "HF" => ("F", "2p"), "HCl" => ("Cl", "3p"), _ => ("Br", "4p") }; xen_truc(&mut b, [0.0, 0.0], 0, 1); chu(&mut b, [-50.0, 68.0], "H"); chu(&mut b, [50.0, 68.0], x); chu(&mut b, [-20.0, -66.0], "σ"); (1, 0, format!("AO 1s của H xen phủ trục với AO {p} của {x}.")) }
        "F2" | "Cl2" | "Br2" => { let (x, p) = match s.as_str() { "F2" => ("F", "2p"), "Cl2" => ("Cl", "3p"), _ => ("Br", "4p") }; xen_truc(&mut b, [0.0, 0.0], 1, 1); chu(&mut b, [-74.0, 56.0], x); chu(&mut b, [74.0, 56.0], x); chu(&mut b, [0.0, -46.0], "σ"); (1, 0, format!("AO {p} của hai nguyên tử {x} xen phủ trục.")) }
        "O2" | "N2" => { let x = if s == "O2" { "O" } else { "N" }; let g = 74.0; xen_truc(&mut b, [0.0, 0.0], 1, 1); pi(&mut b, [-g, 0.0], [g, 0.0], [0.0, -1.0], 150.0, 0.75); if s == "N2" { pi(&mut b, [-g, 0.0], [g, 0.0], [-0.78, 0.63], 128.0, 0.6); } duoi(&mut b, g, x);
            chu(&mut b, [0.0, -172.0], "π"); if s == "N2" { chu(&mut b, [-g - 120.0, 120.0], "π"); (1, 2, "Mỗi N góp 3 AO 2p: một AO xen phủ trục, hai AO xen phủ bên.".into()) } else { (1, 1, "Mỗi O góp 2 AO 2p: một AO xen phủ trục, một AO xen phủ bên.".into()) } }
        "CH4" | "NH3" | "H2O" => { let (x, h) = match s.as_str() { "CH4" => ("C", 4), "NH3" => ("N", 3), _ => ("O", 2) }; let v = cac_huong(4);
            for (i, u) in v.iter().enumerate() { let (d, f) = huong(xoay(*u, 0.0, 12.0)); let l = 128.0 * f.max(0.55); let e = lai_ao(&mut b, [0.0, 0.0], d, l, 30.0, false); if i >= 4 - h { let o = [d[0] * (l + 14.0), d[1] * (l + 14.0)]; let w = s_ao(&mut b, o, 34.0); xen(&mut b, &e, &w); let k = l + 72.0; chu(&mut b, [d[0] * k, d[1] * k], "H"); } else { hai_e(&mut b, [d[0] * l * 0.68, d[1] * l * 0.68], d); } }
            b.cham([0.0, 0.0], 4.0); chu(&mut b, [-34.0, -30.0], x); (h as u8, 0, match h { 4 => "4 AO lai hóa sp^{3} của C xen phủ trục với AO 1s của 4 nguyên tử H.", 3 => "3 AO lai hóa sp^{3} của N xen phủ trục với AO 1s của H, AO còn lại chứa cặp electron riêng.", _ => "2 AO lai hóa sp^{3} của O xen phủ trục với AO 1s của H, 2 AO còn lại chứa cặp electron riêng." }.into()) }
        _ => { let bon = s == "C2H4"; let g = 100.0; for k in [-1.0f32, 1.0] { let o = [g * k, 0.0]; let ds: Vec<P> = if bon { vec![[0.78 * k, -0.62], [0.78 * k, 0.62]] } else { vec![[k, 0.0]] }; for d in ds { let e = lai_ao(&mut b, o, d, 122.0, 27.0, false); let h = [o[0] + d[0] * 136.0, o[1] + d[1] * 136.0]; let w = s_ao(&mut b, h, 32.0); xen(&mut b, &e, &w); chu(&mut b, [o[0] + d[0] * 190.0, o[1] + d[1] * 190.0], "H"); } }
            let v = lai_ao(&mut b, [-g, 0.0], [1.0, 0.0], 122.0, 27.0, false); let w = lai_ao(&mut b, [g, 0.0], [-1.0, 0.0], 122.0, 27.0, false); xen(&mut b, &v, &w); pi(&mut b, [-g, 0.0], [g, 0.0], [0.0, -1.0], 165.0, 0.75); if !bon { pi(&mut b, [-g, 0.0], [g, 0.0], [-0.72, 0.69], 135.0, 0.6); chu(&mut b, [-g - 122.0, 122.0], "π"); }
            // hai bầu p ở xa nhau nên nối bằng nét đứt để chỉ chỗ xen phủ bên
            for s in [-1.0, 1.0] { b.dut(&[[-g + 40.0, 118.0 * s], [g - 40.0, 118.0 * s]]); } duoi(&mut b, g, "C"); chu(&mut b, [0.0, -147.0], "π");
            if bon { (5, 1, "C lai hóa sp^{2}: 1 liên kết σ giữa hai C, 4 liên kết σ C-H. AO p còn lại của hai C xen phủ bên tạo liên kết π.".into()) } else { (3, 2, "C lai hóa sp: 1 liên kết σ giữa hai C, 2 liên kết σ C-H. Hai AO p còn lại của mỗi C xen phủ bên tạo 2 liên kết π.".into()) } }
    };
    let r = crate::hinhmau::khung(&b.net.out); b.y = r.y1.max(68.0) + 62.0; let x = r.x0; b.loi(x, &loi); b.loi(x, &format!("‹{s}› có {sig} liên kết σ{}.", if pii > 0 { format!(", {pii} liên kết π") } else { ", không có liên kết π".into() })); Ok(b.xong(""))
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Số electron trước và sau lai hóa bằng nhau, đúng với electron hóa trị của nguyên tố.
    #[test] fn du_electron() { for q in &LAI { let sau: u8 = q.e.iter().sum::<u8>() + if q.p + 2 > q.m as u8 && q.m < 4 { 4 - q.m as u8 } else { 0 }; assert_eq!(sau, q.p + 2, "{}", q.chat); let z = crate::nguyento::tim(q.nt).unwrap(); let v: u8 = crate::nguyento::phan_lop(z).iter().filter(|t| t.0 == q.lop).map(|t| t.2).sum(); assert_eq!(v, q.p + 2, "{}", q.nt); assert!(q.e.iter().filter(|e| **e > 0).count() == q.m, "{}", q.chat); } }
    #[test] fn huong_lai_hoa() { for (m, g) in [(2, 180.0), (3, 120.0), (4, 109.47)] { let v = cac_huong(m); for i in 0..m { for j in i + 1..m { assert!((crate::phantu::goc(v[i], v[j]) - g).abs() < 0.1); } } } }
}
