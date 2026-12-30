//! Phần vẽ của các hình Lý kéo được. Mọi thứ tính theo tọa độ riêng của hình (gốc ở 0, y hướng xuống); `ly.rs` lo phóng, xoay, dời.
use crate::{geo::*, hinhmau::{chu_net, khung, But}, ly::*, Seg};
use std::f32::consts::{PI, TAU};
type P = [f32; 2];

/// Quang và sóng: 1 cm là 5,5 đơn vị. Li độ: 1 cm là 27,5. Thời gian: 1 s là 110.
const CM: f32 = 5.5; const LI: f32 = 27.5; const GIAY: f32 = 110.0;
/// Bề rộng một chu kì, một bước sóng trên hình.
fn rt(t: f32) -> f32 { GIAY * t.clamp(1.0, 6.0) }
fn rl(l: f32) -> f32 { CM * l.clamp(20.0, 100.0) }
/// Bề dài sợi dây; số phần tư bước sóng trên dây.
fn day(l: f32) -> f32 { CM * l.clamp(60.0, 220.0) }
fn phan(l: usize, n: f32) -> f32 { if l == 22 { 2.0 * n - 1.0 } else { 2.0 * n } }
fn vong_x(a: f32) -> f32 { a * LI + 82.5 }
/// Khe Young: chỗ màn, nửa khoảng cách hai khe, và số đơn vị ứng với 1 mm trên màn.
fn yd(d: f32) -> f32 { 120.0 + 220.0 * d.clamp(0.2, 5.0) }
fn ya(a: f32) -> f32 { 18.0 + 25.0 * a }
fn khoang_van(v: &[f32]) -> f32 { v[4] * v[0] / v[3] / 1000.0 }
fn ymm(v: &[f32]) -> f32 { (45.0f32).max(9.0 / khoang_van(v)) }
/// Con chạy và vạch kéo trên điện trở dài 100 đơn vị.
fn con(r: f32) -> f32 { r.min(20.0) * 5.0 }
fn vach(r: f32) -> f32 { 100.0 * r / (r + 10.0) }
fn day_don(l: f32) -> f32 { 160.0 + 170.0 * l.clamp(0.5, 2.0) }
/// Cộng hưởng: cao nhất đúng tại f = f₀.
fn bien(f: f32, f0: f32, z: f32) -> f32 { 45.0 / (4.0 * z * z + ((f / f0).powi(2) - 1.0).powi(2)).sqrt() }
const HZ: f32 = 80.0; const VON: f32 = 16.0; const AMPE: f32 = 40.0;
/// Các điện trở trong mạch, chỗ đặt giữa.
fn cho_r(l: usize) -> &'static [P] { match l { 11 => &[[0.0, 100.0]], 12 => &[[-110.0, 100.0], [110.0, 100.0]], 13 => &[[0.0, 40.0], [0.0, 150.0]], _ => &[[-140.0, 95.0], [110.0, 40.0], [110.0, 150.0]] } }
/// Lăng kính: đỉnh, nửa đáy, điểm tới, pháp tuyến ngoài và chiều từ đỉnh xuống của mặt bên trái.
fn lang(a: f32) -> (P, f32, P, P, P) { let (s, c) = (a.to_radians() / 2.0).sin_cos(); let dinh = [0.0, -170.0]; let w = 300.0 * s / c; let d = [-s, c]; let m = 300.0 / c * 0.5; (dinh, w, [d[0] * m, dinh[1] + d[1] * m], [-c, -s], d) }

/// Chỗ của tay kéo `t`. Số đo lặp lại (pha, thời điểm của sóng) thì chưa đưa về chu kì đầu.
pub fn vt0(l: usize, v: &[f32], t: usize) -> P {
    if l >= PHAN_TU { return crate::phantu::tay(v); }
    match (l, t) {
        (0..=4, 0) => [-v[0] * CM, -v[1] * CM], (0 | 1, _) => [v[2] * CM, 0.0], (2 | 3, _) => [-v[2] * CM, 0.0],
        (5, 0) => [-v[0] / TAU * rt(v[2]), -v[1] * LI], (19, 0) => [-v[0] / TAU * rt(v[2]), -70.0], (5 | 19, 1) => [rt(v[2]), 0.0], (5, _) => { let (x, y) = diem(v); [x, y] } (19, _) => [diem(v).0, -70.0 * goc_pha(v).cos()],
        (6, 0) => [0.0, -v[1] * LI], (6, 1) => [vong_x(v[1]) + rt(v[2]), 0.0], (6, _) => { let q = goc_pha6(v); [-v[1] * LI * q.sin(), -v[1] * LI * q.cos()] }
        (7, 0) => [rl(v[2]) * v[0] / v[3], -v[1] * LI], (7, _) => [rl(v[2]) * ((v[0] / v[3]).rem_euclid(1.0) + 1.0), -v[1] * LI],
        (23, 0) => [rl(v[2]) * (v[0] / v[3] + 0.25), -75.0], (23, _) => [rl(v[2]) * ((v[0] / v[3] + 0.25).rem_euclid(1.0) + 1.0), -75.0],
        (8 | 22, 0) => [day(v[0]), 0.0], (8 | 22, 1) => [day(v[0]) / phan(l, v[2]), -v[3] * LI],
        (9, 0) => [v[0] * CM / 2.0, 0.0], (9, 1) => [-590.0, -v[3] * CM], (9, _) => [v[4] * CM, -v[5] * CM],
        (10, 0) => [yd(v[0]), 275.0], (10, 1) => [0.0, -ya(v[3])], (10, _) => [yd(v[0]), (-v[5] * ymm(v)).clamp(-275.0, 275.0)],
        (11..=13 | 18, 0) => [(v[0].min(24.0) - 12.0) * 5.0, -165.0], (11, _) => [con(v[2]) - 50.0, 66.0], (12 | 13 | 18, t) => { let c = cho_r(l)[t - 1]; [c[0] - 50.0 + vach(v[2 * t]), c[1]] }
        (14, 0) => { let (s, c) = v[0].to_radians().sin_cos(); [-230.0 * s, -230.0 * c] } (14, 1) => [232.0, -60.0 - (v[3] - 1.0) * 80.0], (14, _) => [232.0, 60.0 + (v[5] - 1.0) * 80.0],
        (15, 0) => [lang(v[0]).1, 130.0], (15, 1) => { let (_, _, p, n, d) = lang(v[0]); let (s, c) = v[2].to_radians().sin_cos(); [p[0] + 250.0 * (n[0] * c + d[0] * s), p[1] + 250.0 * (n[1] * c + d[1] * s)] } (15, _) => [0.0, 45.0 - (v[5] - 1.5) * 60.0],
        (16, 0) => [v[2] * LI * (TAU * v[0]).cos(), 0.0], (16, _) => [v[2] * LI, 62.0],
        (17, 0) => { let (s, c) = (v[4].to_radians() * (TAU * v[0]).cos()).sin_cos(); let r = day_don(v[3]); [r * s, r * c] } (17, 1) => [0.0, day_don(v[3])], (17, _) => { let (s, c) = v[4].to_radians().sin_cos(); let r = day_don(v[3]); [-r * s, r * c] }
        (20, 0) => [v[0] * LI, -200.0 * (v[0] / v[2]).powi(2)], (20, _) => [v[2] * LI, 0.0],
        (21, 0) => [0.0, -v[1] * LI], (21, 1) => [rt(v[2]), 0.0], (21, 2) => [rt(v[2]), -v[1] * LI * (1.0 - v[5] / 100.0)], (21, _) => { let x = v[6] / v[2] * rt(v[2]); [x, tat(v, x)] }
        (24, 0) => [v[0] * HZ, -45.0 / (2.0 * v[1])], (24, _) => [v[2] * HZ, -bien(v[2], v[0], v[1])],
        (25, 0) => { let i = v[3] / (v[0] + v[4]); [i * AMPE, -v[0] * i * VON] } (25, 1) => [0.0, -v[3] * VON], (25, _) => [(v[3] / v[4] * AMPE).min(600.0), 0.0],
        _ => [0.0; 2],
    }
}
pub fn vt(l: usize, v: &[f32], t: usize) -> P {
    let p = vt0(l, v, t); if t != 0 { return p; }
    // tay kéo nằm ở đỉnh đầu tiên bên phải gốc; phần nguyên chu kì chỉ bỏ đi khi số đo đang trong khoảng thường
    let w = match l { 5 | 19 if v[0].abs() <= PI + 0.01 => rt(v[2]), 7 | 23 if v[0] >= 0.0 && v[0] <= v[3] => rl(v[2]), _ => return p }; [p[0].rem_euclid(w), p[1]]
}
/// Số đo theo góc của tay kéo khi bút ở `p`.
pub fn theo_goc(l: usize, v: &[f32], i: usize, p: P) -> Option<f32> {
    Some(match (l, i) {
        (6, _) => ((-p[0]).atan2(-p[1]) - v[3]).rem_euclid(TAU) / TAU * v[2], (14, _) => (-p[0]).atan2(-p[1]).to_degrees().clamp(0.0, 89.0),
        (15, _) => { let (_, _, q, n, d) = lang(v[0]); let e = [p[0] - q[0], p[1] - q[1]]; (e[0] * d[0] + e[1] * d[1]).atan2(e[0] * n[0] + e[1] * n[1]).to_degrees().clamp(0.0, 89.0) }
        (16, _) => { let q = (p[0] / (v[2] * LI)).clamp(-1.0, 1.0).acos() / TAU; if v[0] > 0.5 { 1.0 - q } else { q } }
        (17, 0) => { let a = p[0].atan2(p[1]).to_degrees() / v[4]; let q = a.clamp(-1.0, 1.0).acos() / TAU; if v[0] > 0.5 { 1.0 - q } else { q } } (17, _) => (-p[0]).atan2(p[1]).to_degrees(),
        _ => return None,
    })
}
/// Pha ωt + φ tại thời điểm đang xét.
fn goc_pha(v: &[f32]) -> f32 { TAU * v[4] / v[2] + v[0] }
fn goc_pha6(v: &[f32]) -> f32 { TAU * v[4] / v[2] + v[3] }
fn diem(v: &[f32]) -> (f32, f32) { (v[4] / v[2] * rt(v[2]), -v[1] * LI * goc_pha(v).cos()) }
fn tat(v: &[f32], x: f32) -> f32 { let q = x / rt(v[2]); -v[1] * LI * (1.0 - v[5] / 100.0).powf(q) * (TAU * q).cos() }

// ---- tính ----
/// Ảnh qua thấu kính, gương: d', k. Vật ở tiêu diện thì d' vô cực.
pub fn anh(l: usize, d: f32, f: f32) -> (f32, f32) { if l == 4 { (-d, 1.0) } else if (d - f).abs() < 1e-3 { (f32::INFINITY, f32::INFINITY) } else { let q = d * f / (d - f); (q, -q / d) } }
/// Mạch điện: cường độ mạch chính, hiệu điện thế mạch ngoài, rồi (U, I) của từng điện trở.
pub fn mach(l: usize, v: &[f32]) -> Option<(f32, f32, Vec<P>)> {
    let ss = |a: f32, b: f32| a * b / (a + b); let r: Vec<f32> = v[2..].iter().step_by(2).copied().collect(); let rn = match l { 11 => r[0], 12 => r[0] + r[1], 13 => ss(r[0], r[1]), _ => r[0] + ss(r[1], r[2]) };
    if rn + v[1] < 1e-3 { return None; } let i = v[0] / (rn + v[1]); let u = i * rn;
    let t = match l { 11 => vec![[u, i]], 12 => r.iter().map(|r| [i * r, i]).collect(), 13 => r.iter().map(|r| [u, u / r]).collect(), _ => { let w = u - i * r[0]; vec![[i * r[0], i], [w, w / r[1]], [w, w / r[2]]] } }; Some((i, u, t))
}
/// Góc khúc xạ; None là phản xạ toàn phần.
pub fn khuc_xa(n1: f32, n2: f32, i: f32) -> Option<f32> { let s = n1 * i.sin() / n2; (s <= 1.0).then(|| s.asin()) }
/// Lăng kính: góc khúc xạ ở mặt thứ nhất, góc tới và góc ló ở mặt thứ hai.
pub fn lang_kinh(a: f32, i: f32, n: f32) -> (f32, f32, Option<f32>) { let r1 = (i.sin() / n).asin(); let r2 = a - r1; (r1, r2, khuc_xa(n, 1.0, r2)) }

/// Các dòng số liệu của hình.
pub fn so_lieu(l: usize, v: &[f32]) -> Vec<String> {
    if l >= PHAN_TU { return crate::phantu::so_lieu(l - PHAN_TU); }
    let c = |x: f32| viet(x, 1); let g = |x: f32| gon(x);
    match l {
        0..=4 => { let (q, k) = anh(l, v[0], if l == 4 { 0.0 } else { v[2] }); let mut t = if l == 4 { vec![] } else { vec![format!("f = {} cm", c(v[2]))] }; t.push(format!("d = {} cm", c(v[0]))); if q.is_infinite() { t.push("ảnh ở vô cực".into()); return vec![t.join(";  ")]; } t.push(format!("d' = {} cm", c(q))); t.push(format!("k = {}", viet(k, 2)));
            let lon = if (k.abs() - 1.0).abs() < 0.005 { "bằng vật" } else if k.abs() > 1.0 { "lớn hơn vật" } else { "nhỏ hơn vật" }; vec![t.join(";  "), format!("Ảnh {}, {} chiều, {lon}", if q > 0.0 { "thật" } else { "ảo" }, if k > 0.0 { "cùng" } else { "ngược" })] }
        5 | 6 | 19 => { let (a, t, p) = (v[1], v[2], if l == 6 { v[3] } else { v[0] }); let q = TAU * v[4] / t + p; let om = TAU / t; let mut o = vec![format!("x = {}cos({}{}) (cm)", g(a), omega(t), pha(p)), format!("T = {} s;  t = {} s;  x = {} cm", g(t), viet(v[4], 2), viet(a * q.cos(), 2))];
            if l == 6 { o[1] = format!("T = {} s;  t = {} s;  ωt + φ = {} rad;  x = {} cm", g(t), viet(v[4], 2), viet(q, 2), viet(a * q.cos(), 2)); } if l == 19 { o.push(format!("v = {} cm/s;  a = {} cm/s²", g(-om * a * q.sin()), g(-om * om * a * q.cos()))); } o }
        7 | 23 => { let mut o = vec![format!("λ = {} cm;  T = {} s;  v = λ/T = {} cm/s", g(v[2]), viet(v[3], 3), g(v[2] / v[3]))]; if l == 7 { o[0] = format!("A = {} cm;  {}", g(v[1]), o[0]); } o }
        8 | 22 => { let la = 4.0 * v[0] / phan(l, v[2]); vec![format!("ℓ = {} cm;  {} bụng, {} nút", g(v[0]), v[2].round(), if l == 8 { v[2].round() + 1.0 } else { v[2].round() }), format!("λ = {} cm;  f = {} Hz;  v = λf = {} m/s", g(la), g(v[4]), g(la * v[4] / 100.0))] }
        9 => { let (d1, d2) = ((v[4] + v[0] / 2.0).hypot(v[5]), (v[4] - v[0] / 2.0).hypot(v[5])); let k = (d2 - d1) / v[3]; let r = (k - k.round()).abs(); let (dau, so, loai) = if r < 0.04 { (if r < 0.005 { '=' } else { '≈' }, k.round(), ": cực đại") } else if r > 0.46 { (if r > 0.495 { '=' } else { '≈' }, k.floor() + 0.5, ": cực tiểu") } else { ('=', k, "") }; vec![format!("λ = {} cm;  d₁ = {} cm;  d₂ = {} cm;  d₂ − d₁ {dau} {}λ{loai}", g(v[3]), c(d1), c(d2), viet(so, 2))] }
        10 => { let i = khoang_van(v); let k = v[5].abs() / i; let r = (k - k.round()).abs(); let loai = if r < 0.04 { if k < 0.5 { ": vân sáng trung tâm".into() } else { format!(": vân sáng bậc {}", k.round()) } } else if r > 0.46 { format!(": vân tối thứ {}", (k + 0.5).round()) } else { String::new() };
            vec![format!("λ = {} nm;  a = {} mm;  D = {} m", g(v[4]), viet(v[3], 2), viet(v[0], 2)), format!("i = λD/a = {} mm;  x = {} mm = {}i{loai}", viet(i, 2), viet(v[5], 2), viet(v[5] / i, 2))] }
        11..=13 | 18 => match mach(l, v) { None => vec!["Đoản mạch".into()], Some((i, u, t)) => { let mut o = vec![format!("I = {} A;  U = {} V;  P = UI = {} W", g(i), g(u), g(u * i))]; if l != 11 { o.push(t.iter().enumerate().map(|(k, q)| if l == 12 { format!("U{} = {} V", duoi(k), g(q[0])) } else if l == 13 || k > 0 { format!("I{} = {} A", duoi(k), g(q[1])) } else { format!("U₁ = {} V", g(q[0])) }).collect::<Vec<_>>().join(";  ")); } o } },
        14 => { let i = v[0].to_radians(); let mut o = match khuc_xa(v[3], v[5], i) { Some(r) => vec![format!("i = {}°;  r = {}°", c(v[0]), c(r.to_degrees()))], None => vec![format!("i = {}°: phản xạ toàn phần", c(v[0]))] }; if v[3] > v[5] { o.push(format!("Góc tới hạn: {}°", c((v[5] / v[3]).asin().to_degrees()))); } o }
        15 => { let (r1, r2, i2) = lang_kinh(v[0].to_radians(), v[2].to_radians(), v[5]); let d = |x: f32| c(x.to_degrees()); let mut o = vec![format!("A = {}°;  n = {};  i₁ = {}°", c(v[0]), viet(v[5], 2), c(v[2])), format!("r₁ = {}°;  r₂ = {}°", d(r1), d(r2))]; if !toi_mat(v) { o[1] = format!("r₁ = {}°;  tia sáng tới mặt đáy", d(r1)); } else if let Some(q) = i2 { o[1] += &format!(";  i₂ = {}°;  D = {}°", d(q), d(v[2].to_radians() + q - v[0].to_radians())); } else { o[1] += ";  phản xạ toàn phần"; } o }
        16 => { let w = (v[5] / (v[4] / 1000.0)).sqrt(); let q = TAU * v[0]; let x = v[2] * q.cos(); let (wt, tong) = (0.5 * v[5] * (x / 100.0).powi(2), 0.5 * v[5] * (v[2] / 100.0).powi(2)); vec![format!("x = {} cm;  v = {} cm/s;  F = −kx = {} N", viet(x, 2), g(-w * v[2] * q.sin()), g(-v[5] * x / 100.0)), format!("T = {} s;  Wđ = {} mJ;  Wt = {} mJ;  W = {} mJ", g(TAU / w), nl(tong - wt, tong), nl(wt, tong), nl(tong, tong))] }
        17 => { let mut o = vec![format!("α = {}°;  α₀ = {}°;  ℓ = {} m", c(v[4] * (TAU * v[0]).cos()), c(v[4]), viet(v[3], 2))]; if v[4] <= 10.0 { o.push(format!("T = 2π√(ℓ/g) = {} s", g(TAU * (v[3] / v[5]).sqrt()))); } o }
        20 => { let (t, w) = (0.5 * v[3] * (v[0] / 100.0).powi(2), 0.5 * v[3] * (v[2] / 100.0).powi(2)); vec![format!("x = {} cm;  Wđ = {} mJ;  Wt = {} mJ;  W = {} mJ", viet(v[0], 2), nl(w - t, w), nl(t, w), nl(w, w))] }
        21 => vec![format!("A = {} cm;  T = {} s;  sau mỗi chu kì biên độ giảm {}%", g(v[1]), g(v[2]), viet(v[5], 0))],
        24 => vec![format!("f₀ = {} Hz;  f = {} Hz{}", c(v[0]), c(v[2]), if (v[2] - v[0]).abs() < 0.05 { ": cộng hưởng" } else { "" })],
        _ => { let i = v[3] / (v[0] + v[4]); vec![format!("U = E − Ir = {} V;  I = E/(R + r) = {} A", g(v[0] * i), g(i)), format!("E = {} V;  r = {} Ω;  R = {} Ω", viet(v[3], 2), viet(v[4], 2), viet(v[0], 2))] }
    }
}
/// Năng lượng ra mJ; động năng, thế năng, cơ năng làm tròn như nhau.
fn nl(x: f32, tong: f32) -> String { let t = tong * 1000.0; viet(x * 1000.0, if t >= 100.0 { 0 } else if t >= 10.0 { 1 } else { 2 }) }
fn duoi(k: usize) -> char { ['₁', '₂', '₃'][k.min(2)] }
/// ωt viết theo π: 4πt, 2πt/3, πt/2.
fn omega(t: f32) -> String { let w = 2.0 / t; let n = t.round(); if (w - 1.0).abs() < 0.005 { "πt".into() } else if (t - n).abs() < 1e-3 && n > 2.0 { if n as i32 % 2 == 0 { format!("πt/{}", n / 2.0) } else { format!("2πt/{n}") } } else { format!("{}πt", gon(w)) } }
fn pha(p: f32) -> String { let q = theo_pi(p); if q == "0" { String::new() } else if let Some(r) = q.strip_prefix('−') { format!(" − {r}") } else { format!(" + {q}") } }
/// Tia trong lăng kính có tới mặt bên kia không, hay gặp đáy trước.
fn toi_mat(v: &[f32]) -> bool { duong_lang(v).2 }
/// Hướng tia trong lăng kính, điểm nó gặp mặt tiếp theo, và có phải mặt bên không.
fn duong_lang(v: &[f32]) -> (P, P, bool) {
    let (o, _, p, n, d) = lang(v[0]); let r = (v[2].to_radians().sin() / v[5]).asin(); let (s, c) = r.sin_cos(); let u = [-(n[0] * c + d[0] * s), -(n[1] * c + d[1] * s)]; let e = [-d[0], d[1]];
    let k = u[0] * e[1] - u[1] * e[0]; let t = if k.abs() < 1e-5 { f32::INFINITY } else { ((o[0] - p[0]) * e[1] - (o[1] - p[1]) * e[0]) / k }; let q = [p[0] + u[0] * t, p[1] + u[1] * t]; if t.is_finite() && t > 0.0 && q[1] <= 130.0 && q[1] >= o[1] { return (u, q, true); }
    let t = (130.0 - p[1]) / u[1].max(1e-4); (u, [p[0] + u[0] * t, 130.0], false)
}

// ---- nét ----
struct Ve { b: But }
impl Ve {
    fn net(&mut self, v: &[P], w: f32, dut: u8) { self.b.net(v, w, dut); }
    fn dau(&mut self, a: P, b: P, w: f32, l: f32) { let d = dist(a, b).max(1e-3); let u = [(a[0] - b[0]) / d * l, (a[1] - b[1]) / d * l]; for s in [0.42f32, -0.42] { let (y, x) = s.sin_cos(); self.net(&[b, [b[0] + u[0] * x - u[1] * y, b[1] + u[0] * y + u[1] * x]], w, 0); } }
    fn mui(&mut self, a: P, b: P, w: f32, dut: u8) { if dist(a, b) < 2.0 { return; } self.net(&[a, b], w, dut); self.dau(a, b, w, 17.0f32.min(dist(a, b) * 0.45)); }
    /// Tia sáng: mũi tên ở giữa.
    fn tia(&mut self, a: P, b: P, w: f32) { self.net(&[a, b], w, 0); if dist(a, b) > 45.0 { let m = [a[0] + (b[0] - a[0]) * 0.55, a[1] + (b[1] - a[1]) * 0.55]; self.dau(a, m, w, 18.0); } }
    fn hai_dau(&mut self, a: P, b: P) { let m = [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0]; self.mui(m, a, 0.55, 0); self.mui(m, b, 0.55, 0); }
    fn chu(&mut self, p: P, t: &str, h: f32) { self.b.chu(p, h, t, 0.75); }
    /// Chữ căn theo mép trái.
    fn trai(&mut self, p: P, t: &str, h: f32) { let w = chu_net(t, h).1; self.chu([p[0] + w / 2.0, p[1]], t, h); }
    fn cham(&mut self, p: P) { let r = self.b.pen.base * 1.1 + 1.2; self.b.cham(p, r); }
    fn cung(&mut self, c: P, r: f32, a0: f32, a1: f32, w: f32, dut: u8) { let n = ((r * (a1 - a0).abs() / 5.0).ceil() as i32).clamp(6, 120); let v: Vec<P> = (0..=n).map(|i| { let t = a0 + (a1 - a0) * i as f32 / n as f32; [c[0] + r * t.cos(), c[1] + r * t.sin()] }).collect(); self.net(&v, w, dut); }
    fn tron(&mut self, c: P, r: f32, w: f32) { self.cung(c, r, 0.0, TAU, w, 0); }
    fn cong(&mut self, a: f32, b: f32, w: f32, dut: u8, f: impl Fn(f32) -> f32) { let n = ((b - a).abs() / 5.0).ceil().clamp(2.0, 400.0) as i32; let q: Vec<P> = (0..=n).map(|i| { let x = a + (b - a) * i as f32 / n as f32; [x, f(x)] }).collect(); self.net(&q, w, dut); }
    fn truc(&mut self, x0: f32, x1: f32, y0: f32, y: f32, ngang: &str, doc: &str) { self.mui([x0 - 25.0, y0], [x1, y0], 0.6, 0); self.mui([x0, y0 + y], [x0, y0 - y], 0.6, 0); self.chu([x1 - 6.0, y0 + 26.0], ngang, 28.0); self.chu([x0 - 24.0, y0 - y + 8.0], doc, 28.0); }
    /// Gạch chéo phía sau một mặt đứng (dx = 1, 0) hay nằm (0, 1).
    fn gach(&mut self, a: P, b: P, s: P) { let n = (dist(a, b) / 12.0).floor().max(1.0) as i32; for i in 0..n { let t = (i as f32 + 0.5) / n as f32; let q = [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]; self.net(&[q, [q[0] + s[0], q[1] + s[1]]], 0.45, 0); } }
}

pub fn ve(l: usize, v: &[f32], co: u32, pen: Pen) -> Vec<Seg> {
    if l >= PHAN_TU { return crate::phantu::ve(l - PHAN_TU, v, co & SO_LIEU != 0, co & VECTO != 0, pen); }
    let mut w = Ve { b: But::new(pen, true) }; let vec = co & VECTO != 0;
    match l { 0..=4 => quang(&mut w, l, v), 5 => dao_dong(&mut w, v), 6 => vong(&mut w, v), 7 => song(&mut w, v, vec), 8 | 22 => dung(&mut w, l, v), 9 => giao_thoa(&mut w, v), 10 => young(&mut w, v), 11..=13 | 18 => dien(&mut w, l, v, co & SO_LIEU != 0), 14 => khuc(&mut w, v), 15 => lang_ve(&mut w, v),
        16 => lo_xo(&mut w, v, vec), 17 => con_don(&mut w, v, vec), 19 => ba_do_thi(&mut w, v), 20 => nang_luong(&mut w, v), 21 => tat_dan(&mut w, v), 23 => song_doc(&mut w, v), 24 => cong_huong(&mut w, v), _ => dac_tuyen(&mut w, v) }
    if co & SO_LIEU != 0 { let r = khung(&w.b.out); for (i, t) in so_lieu(l, v).iter().enumerate() { w.trai([r.x0.max(-700.0) + 4.0, r.y1 + 32.0 + 44.0 * i as f32], t, 28.0); } }
    w.b.out
}

fn quang(w: &mut Ve, l: usize, v: &[f32]) {
    let guong = l >= 2; let (d, y) = (v[0] * CM, -v[1] * CM); let f = if l == 4 { f32::INFINITY } else { v[2] * CM }; let (d2, k) = anh(l, v[0], if l == 4 { 0.0 } else { v[2] }); let d2 = d2 * CM; let s = if guong { -1.0 } else { 1.0 };
    let xa = !(d2.abs() <= 1320.0); let (ax, ay) = (s * d2, y * k); let that = d2 > 0.0;
    // nửa chiều cao thấu kính, gương: đủ cho hai tia
    let cao = (y.abs() + 45.0).max(120.0); let xf = if xa { 700.0 } else if that { d2 * 1.12 + 30.0 } else { 330.0f32.max(d * 0.9) }; let (mut tr, mut ph) = (-d - 60.0, if guong { 90.0 } else { xf.min(1450.0) });
    if l != 4 { tr = tr.min(-2.0 * f.abs() - 30.0); if !guong { ph = ph.max(2.0 * f.abs() + 30.0); } } if guong && that && !xa { tr = tr.min(-d2 - 60.0); } if guong && !that && !xa { ph = ph.max(-d2 + 50.0); } if l == 3 { ph = ph.max(f.abs() + 40.0); }
    if l != 4 { w.net(&[[tr, 0.0], [ph, 0.0]], 0.55, 0); }
    // mặt gương cầu cong nhẹ, tia sáng gặp đúng trên mặt cong
    let sau = 20.0; let mat = |y: f32| match l { 2 => -sau * (y / cao).powi(2), 3 => sau * (y / cao).powi(2), _ => 0.0 };
    if !guong { w.net(&[[0.0, -cao], [0.0, cao]], 0.9, 0); for e in [-cao, cao] { let t = if l == 0 { -16.0 } else { 16.0 } * e.signum(); for x in [-14.0, 14.0] { w.net(&[[0.0, e], [x, e + t]], 0.9, 0); } } }
    else { let q: Vec<P> = (0..=24).map(|i| { let y = -cao + cao * i as f32 / 12.0; [mat(y), y] }).collect(); w.net(&q, 0.95, 0); let n = (cao / 12.0) as i32; for i in -n + 1..=n { let t = i as f32 * 12.0; w.net(&[[mat(t), t], [mat(t) + 11.0, t - 11.0]], 0.45, 0); } }
    // tiêu điểm và điểm cách 2f đánh vạch
    if l != 4 { let mut m = vec![(-f.abs(), 9.0), (-2.0 * f.abs(), 5.0)]; if !guong { m.extend([(f.abs(), 9.0), (2.0 * f.abs(), 5.0)]); } else if l == 3 { m = vec![(f.abs(), 9.0)]; } for (x, t) in m { if x < ph { w.net(&[[x, -t], [x, t]], 0.7, 0); } } }
    let b = [-d, y]; w.mui([-d, 0.0], b, 1.0, 0); let duoi = if !guong { ph } else if l == 4 { -(d + 60.0) } else { tr };
    let dat = if l == 4 { [[0.0, 0.0], [0.0, -y * 0.7]] } else { [[mat(y), y], [0.0, 0.0]] };
    for (i, m) in dat.iter().enumerate() {
        w.tia(b, *m, 0.7);
        // hướng tia đi tiếp: qua quang tâm thì truyền thẳng; còn lại hướng tới ảnh thật hoặc kéo dài về ảnh ảo; ảnh ở xa thì hai tia song song
        let u = if i == 1 && !guong { [d, -y] } else if xa { if guong { [-d, -y] } else { [d, -y] } } else if that { [ax - m[0], ay - m[1]] } else { [m[0] - ax, m[1] - ay] }; if u[0].abs() < 1e-3 { continue; }
        let t = ((duoi - m[0]) / u[0]).max(0.0); let mut c = [m[0] + u[0] * t, m[1] + u[1] * t]; if (c[1] - m[1]).abs() > 420.0 { let t = 420.0 / (c[1] - m[1]).abs(); c = [m[0] + (c[0] - m[0]) * t, m[1] + (c[1] - m[1]) * t]; }
        w.tia(*m, c, 0.7); if !that && !xa { w.net(&[*m, [ax, ay]], 0.55, 1); }
    }
    if !xa { w.mui([ax, 0.0], [ax, ay], 1.0, if that { 0 } else { 1 }); } if l == 4 { w.net(&[[-d, 0.0], [d, 0.0]], 0.45, 1); }
}

fn dao_dong(w: &mut Ve, v: &[f32]) {
    let (a, tt) = (v[1] * LI, rt(v[2])); let e = 2.2 * tt; w.truc(0.0, e + 55.0, 0.0, a + 55.0, "t", "x"); w.cong(0.0, e, 1.0, 0, |s| -a * (TAU * s / tt + v[0]).cos());
    for y in [-a, a] { w.net(&[[0.0, y], [e, y]], 0.45, 1); } w.chu([-24.0, -a], "A", 26.0); w.chu([-34.0, a], "−A", 26.0); chu_ki(w, 0.0, 0.0, tt); let m = diem(v); let m = [m.0, m.1]; w.net(&[[m[0], 0.0], m], 0.5, 1); w.net(&[m, [0.0, m[1]]], 0.5, 1); w.cham(m);
}
fn chu_ki(w: &mut Ve, g: f32, y: f32, tt: f32) { w.net(&[[g + tt, y - 8.0], [g + tt, y + 8.0]], 0.7, 0); w.chu([g + tt, y + 28.0], "T", 26.0); }
fn vong(w: &mut Ve, v: &[f32]) {
    // trục x hướng lên, pha tính từ trục x, ngược chiều kim đồng hồ
    let (r, tt) = (v[1] * LI, rt(v[2])); let g = vong_x(v[1]); let q = goc_pha6(v); let m = [-r * q.sin(), -r * q.cos()]; let e = g + 1.6 * tt; w.tron([0.0; 2], r, 0.8); w.mui([0.0, r + 35.0], [0.0, -r - 50.0], 0.6, 0); w.chu([-24.0, -r - 42.0], "x", 28.0); w.net(&[[-r - 20.0, 0.0], [r + 20.0, 0.0]], 0.5, 0); w.mui([0.0; 2], m, 1.0, 0);
    let p = q.rem_euclid(TAU); if p > 0.15 { w.cung([0.0; 2], r * 0.28, -PI / 2.0, -PI / 2.0 - p, 0.6, 0); }
    w.truc(g, e + 45.0, 0.0, r + 45.0, "t", "x"); w.cong(g, e, 1.0, 0, |x| -r * (TAU * (x - g) / tt + v[3]).cos()); let c = [g + v[4] / v[2] * tt, m[1]]; w.net(&[m, c], 0.5, 1); w.net(&[c, [c[0], 0.0]], 0.5, 1); w.cham(m); w.cham(c); chu_ki(w, g, 0.0, tt);
}
fn ba_do_thi(w: &mut Ve, v: &[f32]) {
    let tt = rt(v[2]); let e = 2.2 * tt; let a = 70.0; let x = diem(v).0;
    for (i, (ten, dinh)) in [("x", "A"), ("v", "ωA"), ("a", "ω²A")].into_iter().enumerate() { let y0 = 215.0 * i as f32; let lech = PI / 2.0 * i as f32; let f = |s: f32| y0 - a * (TAU * s / tt + v[0] + lech).cos(); w.truc(0.0, e + 55.0, y0, a + 30.0, "t", ten); w.cong(0.0, e, 1.0, 0, f); w.net(&[[0.0, y0 - a], [e, y0 - a]], 0.45, 1); let d = chu_net(dinh, 24.0).1; w.chu([-14.0 - d / 2.0, y0 - a + 18.0], dinh, 24.0); w.cham([x, f(x)]); if i == 2 { chu_ki(w, 0.0, y0, tt); } }
    w.net(&[[x, -a - 10.0], [x, 430.0 + a + 10.0]], 0.5, 1);
}
fn tat_dan(w: &mut Ve, v: &[f32]) {
    let (a, tt) = (v[1] * LI, rt(v[2])); let e = (4.2 * tt).min(1300.0); let q = 1.0 - v[5] / 100.0; w.truc(0.0, e + 55.0, 0.0, a + 50.0, "t", "x"); w.cong(0.0, e, 1.0, 0, |x| tat(v, x)); for s in [-1.0, 1.0] { w.cong(0.0, e, 0.5, 1, |x| s * a * q.powf(x / tt)); }
    w.chu([-24.0, -a], "A", 26.0); chu_ki(w, 0.0, 0.0, tt); let x = v[6] / v[2] * tt; if x <= e { w.cham([x, tat(v, x)]); }
}
fn lo_xo(w: &mut Ve, v: &[f32], vec: bool) {
    let a = v[2] * LI; let q = TAU * v[0]; let x = a * q.cos(); let (b, san, tuong) = (34.0, 34.0, -a.max(110.0) - 190.0); let ph = a.max(110.0) + 90.0;
    w.net(&[[tuong, -70.0], [tuong, san], [ph, san]], 0.9, 0); w.gach([tuong, -70.0], [tuong, san], [-11.0, 9.0]); w.gach([tuong, san], [ph, san], [-9.0, 11.0]);
    let (x0, x1) = (tuong, x - b); let mut z = vec![[x0, 0.0], [x0 + 16.0, 0.0]]; let n = 12; let c = (x1 - x0 - 32.0) / n as f32; for i in 0..n { let t = x0 + 16.0 + c * i as f32; z.push([t + c * 0.25, -17.0]); z.push([t + c * 0.75, 17.0]); } z.push([x1 - 16.0, 0.0]); z.push([x1, 0.0]); w.net(&z, 0.75, 0);
    w.net(&[[x - b, -b], [x + b, -b], [x + b, b], [x - b, b], [x - b, -b]], 1.0, 0);
    let y = 92.0; w.mui([-a - 40.0, y], [ph, y], 0.55, 0); w.chu([ph - 6.0, y + 26.0], "x", 28.0); for (t, s) in [(-a, "−A"), (0.0, "O"), (a, "A")] { w.net(&[[t, y - 8.0], [t, y + 8.0]], 0.7, 0); if s != "O" || a > 60.0 { w.chu([t, y + 29.0], s, 25.0); } } w.net(&[[x, b], [x, y]], 0.5, 1); w.net(&[[0.0, -b - 26.0], [0.0, y]], 0.4, 1);
    if vec { let f = -q.cos() * 120.0; let u = -q.sin() * 120.0; if f.abs() > 12.0 { w.mui([x, -b - 18.0], [x + f, -b - 18.0], 1.1, 0); w.chu([x + f + 24.0 * f.signum(), -b - 18.0], "F", 26.0); } if u.abs() > 12.0 { w.mui([x, -b - 52.0], [x + u, -b - 52.0], 0.9, 0); w.chu([x + u + 22.0 * u.signum(), -b - 52.0], "v", 26.0); } }
    // cột động năng, thế năng, cơ năng
    let (g, h) = (ph + 60.0, 150.0); w.net(&[[g - 14.0, san], [g + 200.0, san]], 0.6, 0); let wt = q.cos().powi(2); for (i, (t, c)) in [("Wđ", 1.0 - wt), ("Wt", wt), ("W", 1.0)].into_iter().enumerate() { let x = g + 66.0 * i as f32; if c > 0.01 { let y = san - h * c; w.net(&[[x, san], [x, y], [x + 36.0, y], [x + 36.0, san]], 0.8, 0); hatch(&[[x, san], [x, y], [x + 36.0, y], [x + 36.0, san]], [1.0, -1.0], 11.0, Pen { base: (w.b.pen.base * 0.45).max(0.9), ..w.b.pen }, &mut w.b.out); } w.chu([x + 18.0, san + 24.0], t, 24.0); }
}
fn con_don(w: &mut Ve, v: &[f32], vec: bool) {
    let (r, a0) = (day_don(v[3]), v[4].to_radians()); let a = a0 * (TAU * v[0]).cos(); let at = |a: f32, r: f32| [r * a.sin(), r * a.cos()]; w.net(&[[-70.0, 0.0], [70.0, 0.0]], 0.9, 0); w.gach([-70.0, 0.0], [70.0, 0.0], [9.0, -11.0]); w.net(&[[0.0, 0.0], [0.0, r + 30.0]], 0.45, 1);
    for s in [-1.0, 1.0] { w.net(&[[0.0, 0.0], at(s * a0, r)], 0.4, 1); } w.cung([0.0; 2], r, PI / 2.0 - a0, PI / 2.0 + a0, 0.45, 1); let m = at(a, r); let q = 17.0; w.net(&[[0.0, 0.0], at(a, r - q)], 0.8, 0); w.tron(m, q, 1.0);
    if a.abs() > 0.05 { let c = 95.0; w.cung([0.0; 2], c, PI / 2.0, PI / 2.0 - a, 0.6, 0); let p = if a.abs() > 0.45 { at(a / 2.0, c + 24.0) } else { let p = at(a, c - 8.0); [p[0] + 22.0 * a.signum(), p[1]] }; w.chu(p, "α", 26.0); }
    if vec { let g = 105.0; w.mui(m, [m[0], m[1] + g], 1.0, 0); w.chu([m[0] + 24.0, m[1] + g - 8.0], "P", 26.0); let t = g * (3.0 * a.cos() - 2.0 * a0.cos()); let e = at(a, r - t); w.mui(m, e, 1.1, 0); w.chu([e[0] + 26.0, e[1]], "T", 26.0); }
}
fn nang_luong(w: &mut Ve, v: &[f32]) {
    let a = v[2] * LI; let h = 200.0; let f = |x: f32| -h * (x / a).powi(2); w.truc(0.0, a + 80.0, 0.0, 0.0, "x", ""); w.net(&[[-a - 40.0, 0.0], [0.0, 0.0]], 0.6, 0); w.mui([0.0, 0.0], [0.0, -h - 60.0], 0.6, 0); w.chu([28.0, -h - 52.0], "W", 28.0);
    w.cong(-a, a, 1.0, 0, f); w.cong(-a, a, 1.0, 1, |x| -h - f(x)); w.net(&[[-a, -h], [a, -h]], 0.6, 0); for (x, t) in [(-a, "−A"), (a, "A")] { w.net(&[[x, 0.0], [x, -h]], 0.4, 1); w.chu([x, 26.0], t, 25.0); } w.chu([-a - 32.0, -h + 8.0], "Wt", 25.0); w.chu([-a * 0.3 - 30.0, -h - 22.0], "Wđ", 25.0);
    let x = v[0] * LI; w.net(&[[x, 0.0], [x, -h]], 0.6, 1); w.cham([x, f(x)]); w.cham([x, -h - f(x)]);
}
fn cong_huong(w: &mut Ve, v: &[f32]) {
    let e = 10.0 * HZ; let c = 45.0 / (2.0 * v[1]); w.truc(0.0, e + 60.0, 0.0, 0.0, "f", ""); w.mui([0.0, 0.0], [0.0, -c.max(120.0) - 60.0], 0.6, 0); w.chu([-24.0, -c.max(120.0) - 50.0], "A", 28.0); let f0 = v[0] * HZ;
    // chia nhỏ quanh đỉnh cho cong mượt
    let mut q: Vec<P> = vec![]; let mut x = 0.0; while x < e { q.push([x, -bien(x / HZ, v[0], v[1])]); x += if (x - f0).abs() < 60.0 { 2.0 } else { 6.0 }; } q.push([e, -bien(10.0, v[0], v[1])]); w.net(&q, 1.0, 0);
    w.net(&[[f0, 0.0], [f0, -c]], 0.5, 1); w.net(&[[f0, -c], [0.0, -c]], 0.5, 1); w.chu([f0, 28.0], "f₀", 26.0); let x = v[2] * HZ; let y = -bien(v[2], v[0], v[1]); w.net(&[[x, 0.0], [x, y]], 0.45, 1); w.cham([x, y]);
}

fn song(w: &mut Ve, v: &[f32], vec: bool) {
    let (a, la) = (v[1] * LI, rl(v[2])); let x0 = (v[0] / v[3]).rem_euclid(1.0) * la; let e = (2.4 * la).max(660.0); w.truc(0.0, e + 55.0, 0.0, a + 60.0, "x", "u"); w.cong(0.0, e, 1.0, 0, |x| -a * (TAU * (x - x0) / la).cos());
    // hai đỉnh liên tiếp cách nhau một bước sóng
    let y = -a - 30.0; for x in [x0, x0 + la] { w.net(&[[x, -a - 6.0], [x, y - 8.0]], 0.45, 0); } w.hai_dau([x0, y], [x0 + la, y]); w.chu([x0 + la / 2.0, y - 25.0], "λ", 28.0); w.mui([e - 60.0, y - 34.0], [e + 40.0, y - 34.0], 0.8, 0); w.chu([e - 10.0, y - 60.0], "v", 28.0);
    let d = x0 + la / 2.0; if !vec { w.mui([d, 0.0], [d, a], 0.55, 0); w.chu([d + 22.0, a * 0.5], "A", 26.0); }
    // phần tử môi trường: vận tốc theo phương dao động, sóng truyền về phía dương trục x
    else { let n = 12; for i in 0..=(e / la * n as f32) as i32 { let x = la * i as f32 / n as f32; let q = TAU * (x - x0) / la; let u = a * q.cos(); let c = a.max(55.0) * 0.8 * q.sin(); w.cham([x, -u]); if c.abs() > 8.0 { w.mui([x, -u], [x, -u - c], 0.7, 0); } } }
}
fn song_doc(w: &mut Ve, v: &[f32]) {
    let la = rl(v[2]); let t = v[0] / v[3]; let e = (2.4 * la).max(660.0); let h = 50.0; let n = (e / la * 18.0).round() as i32; for i in 0..=n { let x = e * i as f32 / n as f32; let x = x + 0.11 * la * (TAU * (t - x / la)).cos(); w.net(&[[x, -h], [x, h]], 0.7, 0); }
    // hai chỗ nén liên tiếp cách nhau một bước sóng
    let x0 = (t + 0.25).rem_euclid(1.0) * la; let y = -75.0; for x in [x0, x0 + la] { w.net(&[[x, -h - 8.0], [x, y - 10.0]], 0.45, 0); } w.hai_dau([x0, y], [x0 + la, y]); w.chu([x0 + la / 2.0, y - 25.0], "λ", 28.0); w.mui([e - 100.0, h + 34.0], [e, h + 34.0], 0.8, 0); w.chu([e - 50.0, h + 58.0], "v", 28.0);
}
fn dung(w: &mut Ve, l: usize, v: &[f32]) {
    let (d, a, m) = (day(v[0]), v[3] * LI, phan(l, v[2])); let n = v[2] as i32; let f = |x: f32| a * (PI / 2.0 * m * x / d).sin(); let c = (TAU * v[5]).cos(); w.net(&[[0.0, 0.0], [d, 0.0]], 0.4, 1); for s in [-1.0, 1.0] { if (c + s).abs() > 0.03 { w.cong(0.0, d, 0.6, 1, |x| s * f(x)); } } w.cong(0.0, d, 1.0, 0, |x| -c * f(x));
    let tuong = |w: &mut Ve, x: f32, s: f32| { w.net(&[[x, -45.0], [x, 45.0]], 0.9, 0); w.gach([x, -45.0], [x, 45.0], [s * 11.0, -9.0]); }; tuong(w, 0.0, -1.0); if l == 8 { tuong(w, d, 1.0); }
    // nút sóng
    let c = 2.0 * d / m; for i in 1..n + (l == 22) as i32 { let x = c * i as f32; if x < d - 1.0 { w.cham([x, 0.0]); } }
    let y = a + 32.0; if l == 22 && n == 1 { w.hai_dau([0.0, y], [d, y]); w.chu([d / 2.0, y + 27.0], "λ/4", 27.0); } else { w.hai_dau([0.0, y], [c, y]); w.chu([c / 2.0, y + 27.0], "λ/2", 27.0); }
}
fn giao_thoa(w: &mut Ve, v: &[f32]) {
    let (c, la, m) = (v[0] * CM / 2.0, v[3] * CM, [v[4] * CM, -v[5] * CM]); let (rw, t) = (550.0, 385.0); w.net(&[[-c, 0.0], [c, 0.0]], 0.45, 1); w.net(&[[0.0, -t], [0.0, t]], 0.9, 0);
    // vân cực đại nét liền, vân cực tiểu nét đứt: |d₂ − d₁| = kλ và (k + 1/2)λ
    for i in 1..70 { let a = i as f32 * la / 4.0; if a >= c - 0.5 { break; } let b = (c * c - a * a).sqrt(); let y1 = t.min(b * ((rw / a).powi(2) - 1.0).max(0.0).sqrt()); for s in [-1.0, 1.0] { let q: Vec<P> = (0..=60).map(|j| { let u = -1.0 + 2.0 * j as f32 / 60.0; let y = y1 * u * (0.4 + 0.6 * u.abs()); [s * a * (1.0 + (y / b).powi(2)).sqrt(), y] }).collect(); w.net(&q, if i % 2 == 0 { 0.75 } else { 0.5 }, (i % 2) as u8); } }
    w.cham([-c, 0.0]); w.cham([c, 0.0]); w.net(&[[-c, 0.0], m, [c, 0.0]], 0.7, 0); w.cham(m); for (s, t) in [(-c, "d₁"), (c, "d₂")] { let k = 0.62; w.chu([s + (m[0] - s) * k + 24.0 * s.signum(), m[1] * k - 16.0], t, 25.0); }
    // độ dài một bước sóng để so sánh
    let x = -rw - 40.0; w.net(&[[x, 0.0], [x, -la]], 0.6, 0); for y in [0.0, -la] { w.net(&[[x - 8.0, y], [x + 8.0, y]], 0.6, 0); } w.chu([x - 26.0, -la / 2.0], "λ", 28.0);
}
fn young(w: &mut Ve, v: &[f32]) {
    let (l, a, k) = (yd(v[0]), ya(v[3]), ymm(v)); let i = khoang_van(v) * k; let y = (-v[5] * k).clamp(-275.0, 275.0); let t = 275.0; let e = 7.0; let b = 200.0; w.net(&[[0.0, -b], [0.0, -a - e]], 1.0, 0); w.net(&[[0.0, -a + e], [0.0, a - e]], 1.0, 0); w.net(&[[0.0, a + e], [0.0, b]], 1.0, 0); w.net(&[[l, -t], [l, t]], 1.0, 0); w.net(&[[0.0, 0.0], [l, 0.0]], 0.45, 1);
    w.cham([-150.0, 0.0]); for s in [-a, a] { w.tia([-150.0, 0.0], [0.0, s], 0.7); w.tia([0.0, s], [l, y], 0.7); } w.cham([l, y]);
    // cường độ sáng trên màn, vân sáng là chỗ nhô ra
    let n = ((2.0 * t / i * 14.0) as i32).clamp(120, 900); let q: Vec<P> = (0..=n).map(|j| { let s = -t + 2.0 * t * j as f32 / n as f32; [l + 18.0 + 60.0 * (PI * s / i).cos().powi(2), s] }).collect(); w.net(&q, 0.6, 0);
    let x = l + 105.0; if i < t { for y in [0.0, -i] { w.net(&[[x - 20.0, y], [x + 8.0, y]], 0.5, 0); } w.net(&[[x, 0.0], [x, -i]], 0.6, 0); w.chu([x + 24.0, -i / 2.0], "i", 28.0); }
    let y1 = b + 40.0; w.hai_dau([0.0, y1], [l, y1]); w.chu([l / 2.0, y1 + 26.0], "D", 27.0); w.hai_dau([-28.0, -a], [-28.0, a]); w.chu([-50.0, 0.0], "a", 27.0);
}

fn khuc(w: &mut Ve, v: &[f32]) {
    let r = 230.0; let i = v[0].to_radians(); w.net(&[[-360.0, 0.0], [360.0, 0.0]], 1.0, 0); w.net(&[[0.0, -r - 20.0], [0.0, r + 20.0]], 0.5, 1); let a = [-r * i.sin(), -r * i.cos()]; w.tia(a, [0.0; 2], 1.0); let kx = khuc_xa(v[3], v[5], i); w.tia([0.0; 2], [-a[0], a[1]], if kx.is_some() { 0.5 } else { 1.0 }); 
    let goc = |w: &mut Ve, c: f32, a0: f32, a1: f32, t: &str| { if (a1 - a0).abs() < 0.07 { return; } w.cung([0.0; 2], c, a0, a1, 0.6, 0); let m = (a0 + a1) / 2.0; w.chu([(c + 24.0) * m.cos(), (c + 24.0) * m.sin()], t, 26.0); }; goc(w, 60.0, -PI / 2.0, -PI / 2.0 - i, "i"); goc(w, 68.0, -PI / 2.0, -PI / 2.0 + i, "i'");
    if let Some(q) = kx { w.tia([0.0; 2], [r * q.sin(), r * q.cos()], 1.0); goc(w, 60.0, PI / 2.0, PI / 2.0 - q, "r"); }
    for (t, y, n) in [("n₁", vt(14, v, 1)[1], v[3]), ("n₂", vt(14, v, 2)[1], v[5])] { w.trai([252.0, y], &format!("{t} = {}", viet(n, 2)), 27.0); }
}
fn lang_ve(w: &mut Ve, v: &[f32]) {
    let (o, b, p, n, d) = lang(v[0]); w.net(&[o, [-b, 130.0], [b, 130.0], o], 1.0, 0); let a = vt(15, v, 1); w.tia(a, p, 1.0); w.net(&[[p[0] + n[0] * 85.0, p[1] + n[1] * 85.0], [p[0] - n[0] * 70.0, p[1] - n[1] * 70.0]], 0.45, 1); let (_, q, mat) = duong_lang(v); w.tia(p, q, 1.0); w.chu([0.0, vt(15, v, 2)[1] + 28.0], &format!("n = {}", viet(v[5], 2)), 26.0);
    let h = v[0].to_radians() / 2.0; w.cung(o, 40.0, PI / 2.0 - h, PI / 2.0 + h, 0.6, 0); w.chu([0.0, o[1] - 26.0], "A", 26.0); if !mat { return; }
    let (n2, e) = ([-n[0], n[1]], [-d[0], d[1]]); w.net(&[[q[0] + n2[0] * 85.0, q[1] + n2[1] * 85.0], [q[0] - n2[0] * 70.0, q[1] - n2[1] * 70.0]], 0.45, 1); let (_, r2, i2) = lang_kinh(v[0].to_radians(), v[2].to_radians(), v[5]);
    match i2 {
        Some(t) => { let u = [n2[0] * t.cos() + e[0] * t.sin(), n2[1] * t.cos() + e[1] * t.sin()]; w.tia(q, [q[0] + u[0] * 250.0, q[1] + u[1] * 250.0], 1.0);
            // góc lệch D giữa phương tia tới và tia ló
            let t0 = [p[0] - a[0], p[1] - a[1]]; let k = t0[0] * u[1] - t0[1] * u[0]; if k.abs() > 25.0 { let s = ((q[0] - a[0]) * u[1] - (q[1] - a[1]) * u[0]) / k; let g = [a[0] + t0[0] * s, a[1] + t0[1] * s]; let e = [t0[0] / 250.0, t0[1] / 250.0]; w.net(&[p, [g[0] + e[0] * 130.0, g[1] + e[1] * 130.0]], 0.45, 1); w.net(&[g, q], 0.45, 1); let a0 = e[1].atan2(e[0]); let mut a1 = u[1].atan2(u[0]); if a1 - a0 > PI { a1 -= TAU; } if a0 - a1 > PI { a1 += TAU; } if (a1 - a0).abs() > 0.12 { w.cung(g, 80.0, a0, a1, 0.6, 0); let m = (a0 + a1) / 2.0; w.chu([g[0] + 104.0 * m.cos(), g[1] + 104.0 * m.sin()], "D", 26.0); } } }
        None => { let u = [-(n2[0] * r2.cos()) + e[0] * r2.sin(), -(n2[1] * r2.cos()) + e[1] * r2.sin()]; if u[1] > 0.05 { let t = (130.0 - q[1]) / u[1]; let m = [q[0] + u[0] * t, 130.0]; if m[0] >= -b { w.tia(q, m, 1.0); } } }
    }
}

fn dien(w: &mut Ve, l: usize, v: &[f32], so: bool) {
    let (x, t) = (275.0, -110.0); let cho = cho_r(l); let d = if l == 13 { 95.0 } else { cho[0][1] }; let k = mach(l, v);
    // điện trở có vạch chỉ chỗ kéo chỉ hiện khi đang dùng công cụ; biến trở thì vẽ con chạy
    let tro = |w: &mut Ve, i: usize| { let c = cho[i]; let r = v[2 + 2 * i]; let (a, b) = (c[0] - 50.0, c[0] + 50.0); w.net(&[[a, c[1] - 13.0], [b, c[1] - 13.0], [b, c[1] + 13.0], [a, c[1] + 13.0], [a, c[1] - 13.0]], 0.9, 0); if l == 11 { let p = a + con(r); w.net(&[[b, c[1]], [b + 14.0, c[1]], [b + 14.0, c[1] - 34.0], [p, c[1] - 34.0]], 0.7, 0); w.mui([p, c[1] - 34.0], [p, c[1] - 14.0], 0.7, 0); }
        w.chu([c[0], c[1] + 36.0], &format!("R{} = {} Ω", if l == 11 { String::new() } else { duoi(i).to_string() }, viet(r, 2)), 26.0); };
    w.net(&[[-6.0, t], [-x, t], [-x, -22.0]], 0.8, 0); w.net(&[[6.0, t], [x, t]], 0.8, 0); w.net(&[[-6.0, t - 26.0], [-6.0, t + 26.0]], 0.8, 0); w.net(&[[6.0, t - 13.0], [6.0, t + 13.0]], 1.5, 0); w.chu([-24.0, t - 24.0], "+", 22.0); w.chu([24.0, t - 24.0], "−", 22.0); w.chu([0.0, t + 48.0], &format!("E = {} V, r = {} Ω", viet(v[0], 2), viet(v[1], 2)), 26.0);
    w.tron([-x, 0.0], 22.0, 0.9); w.chu([-x, 0.0], "A", 25.0); if so { if let Some(k) = &k { let s = format!("{} A", gon(k.0)); let r = chu_net(&s, 27.0).1; w.trai([-x - 34.0 - r, 0.0], &s, 27.0); } }
    // chiều dòng điện: từ cực dương qua ampe kế
    w.dau([-60.0, t], [-150.0, t], 0.8, 18.0);
    match l {
        11 => { w.net(&[[-x, 22.0], [-x, d], [-50.0, d]], 0.8, 0); w.net(&[[64.0, d], [x, d], [x, t]], 0.8, 0); tro(w, 0); let y = d + 95.0; w.net(&[[-125.0, d], [-125.0, y], [-22.0, y]], 0.7, 0); w.net(&[[22.0, y], [125.0, y], [125.0, d]], 0.7, 0); w.cham([-125.0, d]); w.cham([125.0, d]); w.tron([0.0, y], 22.0, 0.9); w.chu([0.0, y], "V", 25.0); if so { if let Some(k) = &k { w.chu([0.0, y + 46.0], &format!("{} V", gon(k.1)), 27.0); } } }
        12 => { w.net(&[[-x, 22.0], [-x, d], [-160.0, d]], 0.8, 0); w.net(&[[-60.0, d], [60.0, d]], 0.8, 0); w.net(&[[160.0, d], [x, d], [x, t]], 0.8, 0); tro(w, 0); tro(w, 1); }
        _ => { let (a, b) = (cho[cho.len() - 2], cho[cho.len() - 1]); let (g, h) = (a[0] - 100.0, a[0] + 100.0); if l == 13 { w.net(&[[-x, 22.0], [-x, d], [g, d]], 0.8, 0); } else { w.net(&[[-x, 22.0], [-x, d], [-190.0, d]], 0.8, 0); w.net(&[[-90.0, d], [g, d]], 0.8, 0); tro(w, 0); }
            w.net(&[[a[0] - 50.0, a[1]], [g, a[1]], [g, b[1]], [a[0] - 50.0, b[1]]], 0.8, 0); w.net(&[[a[0] + 50.0, a[1]], [h, a[1]], [h, b[1]], [a[0] + 50.0, b[1]]], 0.8, 0); w.net(&[[h, 95.0], [x, 95.0], [x, t]], 0.8, 0); w.cham([g, 95.0]); w.cham([h, 95.0]); let q = cho.len(); tro(w, q - 2); tro(w, q - 1); }
    }
}
fn dac_tuyen(w: &mut Ve, v: &[f32]) {
    // đường của nguồn U = E − Ir và đường của mạch ngoài U = IR
    let (e, r, rn) = (v[3], v[4], v[0]); let (rong, cao) = (600.0, (e * VON).max(120.0) + 60.0); w.mui([-25.0, 0.0], [rong + 55.0, 0.0], 0.6, 0); w.mui([0.0, 25.0], [0.0, -cao], 0.6, 0); w.chu([rong + 48.0, 27.0], "I", 28.0); w.chu([-24.0, -cao + 8.0], "U", 28.0);
    let im = (e / r).min(rong / AMPE); w.net(&[[0.0, -e * VON], [im * AMPE, -(e - im * r) * VON]], 1.0, 0); w.chu([-24.0, -e * VON], "E", 26.0); if e / r * AMPE <= rong { w.chu([im * AMPE, 28.0], "E/r", 25.0); }
    let i = e / (rn + r); let m = [i * AMPE, -i * rn * VON]; let s = ((cao - 40.0) / (rn * VON)).min(rong / AMPE); w.net(&[[0.0, 0.0], [s * AMPE, -s * rn * VON]], 0.8, 0); if m[0] <= rong { w.net(&[[m[0], 0.0], m, [0.0, m[1]]], 0.5, 1); w.cham(m); }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn gan(a: f32, b: f32) { assert!((a - b).abs() < 0.01 * b.abs().max(0.1), "{a} {b}"); }
    #[test] fn thau_kinh_guong() {
        let (q, k) = anh(0, 30.0, 20.0); gan(q, 60.0); gan(k, -2.0); let (q, k) = anh(0, 10.0, 20.0); gan(q, -20.0); gan(k, 2.0); let (q, k) = anh(1, 30.0, -15.0); gan(q, -10.0); gan(k, 1.0 / 3.0);
        let (q, k) = anh(2, 60.0, 20.0); gan(q, 30.0); gan(k, -0.5); let (q, k) = anh(3, 20.0, -20.0); gan(q, -10.0); gan(k, 0.5); assert_eq!(anh(4, 20.0, 0.0), (-20.0, 1.0)); assert!(anh(0, 20.0, 20.0).0.is_infinite());
    }
    #[test] fn khuc_xa_lang_kinh() {
        gan(khuc_xa(1.0, 1.5, 30f32.to_radians()).unwrap().to_degrees(), 19.47); assert!(khuc_xa(1.5, 1.0, 45f32.to_radians()).is_none()); assert!(khuc_xa(1.5, 1.0, 41f32.to_radians()).is_some());
        // lăng kính đều n = √2: góc lệch cực tiểu 30° khi i = 45°
        let (r1, r2, i2) = lang_kinh(60f32.to_radians(), 45f32.to_radians(), 2f32.sqrt()); gan(r1.to_degrees(), 30.0); gan(r2.to_degrees(), 30.0); gan(i2.unwrap().to_degrees(), 45.0);
        // tia vẽ trong lăng kính phải khớp với góc r₂ tính bằng công thức
        for (a, i, n) in [(60.0, 45.0, 1.5), (50.0, 70.0, 1.6), (40.0, 20.0, 1.4)] { let v = [a, 0.0, i, 0.0, 0.0, n]; let (u, _, mat) = duong_lang(&v); assert!(mat); let (_, _, _, m, _) = lang(a); let r2 = (u[0] * -m[0] + u[1] * m[1]).acos(); let (_, q, _) = lang_kinh((a as f32).to_radians(), (i as f32).to_radians(), n); gan(r2, q.abs()); }
    }
    #[test] fn mach_dien() {
        let (i, u, _) = mach(11, &[12.0, 1.0, 5.0, 0.0]).unwrap(); gan(i, 2.0); gan(u, 10.0); let (i, _, t) = mach(12, &[12.0, 1.0, 4.0, 0.0, 7.0, 0.0]).unwrap(); gan(i, 1.0); gan(t[0][0], 4.0); gan(t[1][0], 7.0);
        let (i, u, t) = mach(13, &[12.0, 1.0, 6.0, 0.0, 12.0, 0.0]).unwrap(); gan(i, 2.4); gan(u, 9.6); gan(t[0][1], 1.6); gan(t[1][1], 0.8); let (i, _, t) = mach(18, &[18.0, 1.0, 4.0, 0.0, 6.0, 0.0, 12.0, 0.0]).unwrap(); gan(i, 2.0); gan(t[0][0], 8.0); gan(t[1][1] + t[2][1], 2.0); gan(t[1][0], 8.0); assert!(mach(11, &[12.0, 0.0, 0.0, 0.0]).is_none());
    }
    #[test] fn dong_so_lieu() {
        let co = |l: usize, v: &[f32], t: &str| { let s = so_lieu(l, v).join(" | "); assert!(s.contains(t), "{s} / {t}"); };
        co(5, &[-PI / 3.0, 4.0, 2.0, 0.0, 0.0, 0.0], "x = 4cos(πt − π/3) (cm)"); co(5, &[-PI / 3.0, 4.0, 2.0, 0.0, 0.0, 0.0], "x = 2 cm"); co(5, &[0.0, 5.0, 0.5, 0.0, 0.0, 0.0], "x = 5cos(4πt) (cm)"); co(5, &[0.0, 5.0, 3.0, 0.0, 0.0, 0.0], "cos(2πt/3)"); co(5, &[0.0, 5.0, 4.0, 0.0, 0.0, 0.0], "cos(πt/2)");
        co(10, &[2.0, 0.0, 0.0, 1.0, 600.0, 2.4], "i = λD/a = 1,2 mm;  x = 2,4 mm = 2i: vân sáng bậc 2"); co(10, &[2.0, 0.0, 0.0, 1.0, 600.0, -1.8], "vân tối thứ 2"); co(10, &[2.0, 0.0, 0.0, 1.0, 600.0, 0.0], "trung tâm");
        co(8, &[120.0, 0.0, 3.0, 3.0, 50.0, 0.0], "3 bụng, 4 nút"); co(8, &[120.0, 0.0, 3.0, 3.0, 50.0, 0.0], "λ = 80 cm;  f = 50 Hz;  v = λf = 40 m/s"); co(22, &[100.0, 0.0, 3.0, 3.0, 50.0, 0.0], "3 bụng, 3 nút"); co(22, &[100.0, 0.0, 3.0, 3.0, 50.0, 0.0], "λ = 80 cm");
        // m = 100 g, k = 40 N/m: ω = 20 rad/s, T = 0,314 s; tại biên thế năng bằng cơ năng 32 mJ
        co(16, &[0.0, 0.0, 4.0, 0.0, 100.0, 40.0], "T = 0,31 s;  Wđ = 0 mJ;  Wt = 32 mJ;  W = 32 mJ"); co(16, &[0.25, 0.0, 4.0, 0.0, 100.0, 40.0], "v = −80 cm/s"); co(17, &[0.0, 0.0, 0.0, 1.0, 10.0, 9.8], "T = 2π√(ℓ/g) = 2,01 s");
        co(9, &[60.0, 0.0, 0.0, 16.0, 30.0, 40.0], "d₁ = 72,1 cm;  d₂ = 40 cm;  d₂ − d₁ ≈ −2λ: cực đại"); co(19, &[0.0, 4.0, 2.0, 0.0, 0.5, 0.0], "v = −12,6 cm/s"); co(25, &[5.0, 0.0, 0.0, 12.0, 1.0, 0.0], "= 10 V;  I = E/(R + r) = 2 A"); co(14, &[60.0, 0.0, 0.0, 1.5, 0.0, 1.0], "phản xạ toàn phần | Góc tới hạn: 41,8°");
    }
    #[test] fn du_chu() { for l in 0..HINH.len() { for t in so_lieu(l, &mac_dinh(l)) { for c in t.chars() { assert!(c == ' ' || crate::chu::has(crate::hinhmau::chi_so(c).0), "{c}"); } } } for c in "λωπφΩℓα₀₁₂₃'−²√°;:()/%đĐảnh thật ngược chiều cực đại tiểu vân sáng tối bậc thứ trung tâm vô cộng hưởng phản xạ toàn phần đoản mạch tới mặt đáy giảm".chars() { assert!(c == ' ' || crate::chu::has(crate::hinhmau::chi_so(c).0), "{c}"); } }
}
