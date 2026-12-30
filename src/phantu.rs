//! Hình học phân tử và mạng tinh thể trong không gian, xoay được. Dùng chung bộ máy "hình kéo được" của `ly.rs`:
//! hai số đo của mỗi hình là góc xoay ngang và góc ngẩng. Liên kết hướng ra trước vẽ nét đậm loe dần, ra sau vẽ nét gạch.
//! Góc liên kết là số đo thực nghiệm ở pha khí (bảng tổng hợp ở Wikipedia: Bond angle, Pnictogen hydride, Hydrogen chalcogenide), làm tròn như sách giáo khoa.
use crate::{geo::{Pen, P}, hinhmau::{cung, But}, hoa, Seg};

pub type V = [f32; 3];
fn cong(a: V, b: V, k: f32) -> V { [a[0] + b[0] * k, a[1] + b[1] * k, a[2] + b[2] * k] }
fn cham(a: V, b: V) -> f32 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
fn dai(a: V) -> f32 { cham(a, a).sqrt() }
pub fn don(a: V) -> V { let l = dai(a).max(1e-6); [a[0] / l, a[1] / l, a[2] / l] }
/// Góc giữa hai hướng, độ.
pub fn goc(a: V, b: V) -> f32 { cham(don(a), don(b)).clamp(-1.0, 1.0).acos().to_degrees() }
/// Trục x sang phải, y lên trên, z về phía người xem. `up` dương là nhìn từ trên xuống.
pub fn xoay(p: V, yaw: f32, up: f32) -> V { let (s, c) = yaw.to_radians().sin_cos(); let (x, z) = (p[0] * c + p[2] * s, p[2] * c - p[0] * s); let (s, c) = up.to_radians().sin_cos(); [x, p[1] * c - z * s, p[1] * s + z * c] }
/// Hướng lệch `a` độ so với trục y âm, quay `b` độ quanh trục y.
fn xuoi(a: f32, b: f32) -> V { let (s, c) = a.to_radians().sin_cos(); let (t, d) = b.to_radians().sin_cos(); [s * d, -c, s * t] }

/// Liên kết giữa hai nguyên tử: số vạch, và có phải liên kết cho - nhận (mũi tên về phía nguyên tử thứ hai).
struct Lk(usize, usize, u8, bool);
struct Pt { n: Vec<(&'static str, V)>, l: Vec<Lk>, rieng: Vec<(usize, V)>, goc: Vec<(usize, usize, usize, &'static str)> }

/// Các phân tử một nguyên tử trung tâm. Tên, công thức VSEPR, dạng hình học, góc liên kết, trạng thái lai hóa của nguyên tử trung tâm (trống: sách không xét), góc nhìn.
pub struct Dang { pub ten: &'static str, pub cong: &'static str, pub dang: &'static str, pub goc: &'static str, pub lai: &'static str, nhin: [f32; 2] }
const fn d(ten: &'static str, cong: &'static str, dang: &'static str, goc: &'static str, lai: &'static str, nhin: [f32; 2]) -> Dang { Dang { ten, cong, dang, goc, lai, nhin } }
pub const DANG: [Dang; 22] = [
    d("BeCl2", "AX_{2}", "đường thẳng", "180°", "sp", [0.0, 0.0]), d("CO2", "AX_{2}", "đường thẳng", "180°", "sp", [0.0, 0.0]),
    d("BF3", "AX_{3}", "tam giác phẳng", "120°", "sp^{2}", [20.0, 35.0]), d("SO2", "AX_{2}E", "góc", "119°", "sp^{2}", [0.0, 0.0]),
    d("CH4", "AX_{4}", "tứ diện đều", "109,5°", "sp^{3}", [15.0, 12.0]), d("NH3", "AX_{3}E", "chóp tam giác", "107°", "sp^{3}", [15.0, 12.0]), d("H2O", "AX_{2}E_{2}", "góc", "104,5°", "sp^{3}", [25.0, 10.0]),
    d("PCl5", "AX_{5}", "lưỡng chóp tam giác", "120° và 90°", "", [20.0, 15.0]), d("SF4", "AX_{4}E", "bập bênh", "102° và 173°", "", [335.0, 12.0]), d("ClF3", "AX_{3}E_{2}", "chữ T", "87,5°", "", [330.0, 12.0]), d("XeF2", "AX_{2}E_{3}", "đường thẳng", "180°", "", [20.0, 15.0]),
    d("SF6", "AX_{6}", "bát diện đều", "90°", "", [25.0, 18.0]), d("BrF5", "AX_{5}E", "chóp vuông", "85°", "", [25.0, 18.0]), d("XeF4", "AX_{4}E_{2}", "vuông phẳng", "90°", "", [25.0, 22.0]),
    d("CCl4", "AX_{4}", "tứ diện đều", "109,5°", "sp^{3}", [15.0, 12.0]), d("NH4+", "AX_{4}", "tứ diện đều", "109,5°", "sp^{3}", [15.0, 12.0]), d("SO3", "AX_{3}", "tam giác phẳng", "120°", "sp^{2}", [0.0, 90.0]),
    d("BeH2", "AX_{2}", "đường thẳng", "180°", "sp", [0.0, 0.0]), d("H2S", "AX_{2}E_{2}", "góc", "92°", "", [25.0, 10.0]), d("PH3", "AX_{3}E", "chóp tam giác", "94°", "", [15.0, 12.0]),
    // cách vẽ thứ hai: S nối đôi với mọi O
    d("SO2", "AX_{2}E", "góc", "119°", "sp^{2}", [0.0, 0.0]), d("SO3", "AX_{3}", "tam giác phẳng", "120°", "sp^{2}", [0.0, 90.0]),
];
/// `doi`: vẽ S nối đôi với mọi O thay cho liên kết cho - nhận.
pub fn tim(s: &str, doi: bool) -> Option<usize> { if doi { DANG.iter().rposition(|q| q.ten == s) } else { DANG.iter().position(|q| q.ten == s) } }

const L: f32 = 108.0;
fn phan_tu(k: usize) -> Pt {
    if k >= 20 { let mut p = phan_tu(tim(DANG[k].ten, false).unwrap()); for l in &mut p.l { l.2 = 2; l.3 = false; } return p; }
    let mot = |a: &'static str, v: Vec<(&'static str, V, u8, bool)>, rieng: Vec<V>, goc: Vec<(usize, usize, &'static str)>| {
        let mut n = vec![(a, [0.0; 3])]; let mut l = vec![]; for (i, (t, u, m, cho)) in v.into_iter().enumerate() { n.push((t, cong([0.0; 3], don(u), L))); l.push(Lk(0, i + 1, m, cho)); }
        Pt { n, l, rieng: rieng.into_iter().map(|u| (0, don(u))).collect(), goc: goc.into_iter().map(|g| (g.0, 0, g.1, g.2)).collect() } };
    let bon = |x: &'static str| -> Vec<(&'static str, V, u8, bool)> { let mut v = vec![(x, [0.0, 1.0, 0.0], 1, false)]; v.extend((0..3).map(|i| (x, xuoi(70.53, 90.0 + 120.0 * i as f32), 1, false))); v };
    // chóp tam giác: góc với trục suy từ góc liên kết
    let chop = |x: &'static str, g: f32| -> Vec<(&'static str, V, u8, bool)> { let a = ((g / 2.0).to_radians().sin() * 2.0 / 3f32.sqrt()).asin().to_degrees(); (0..3).map(|i| (x, xuoi(a, 90.0 + 120.0 * i as f32), 1, false)).collect() };
    let hai = |x: &'static str, g: f32| -> Vec<(&'static str, V, u8, bool)> { vec![(x, xuoi(g / 2.0, 180.0), 1, false), (x, xuoi(g / 2.0, 0.0), 1, false)] };
    let ngang = |x: &'static str, m: u8| vec![(x, [-1.0, 0.0, 0.0], m, false), (x, [1.0, 0.0, 0.0], m, false)];
    let tren = |i: f32| -> V { let (s, c) = (90.0 + 120.0 * i).to_radians().sin_cos(); [c, 0.0, s] };
    let rieng2 = vec![[0.0, 0.6, 0.8], [0.0, 0.6, -0.8]];
    let vuong = |x: &'static str, y: f32| -> Vec<(&'static str, V, u8, bool)> { [[1.0, y, 0.0], [0.0, y, 1.0], [-1.0, y, 0.0], [0.0, y, -1.0]].into_iter().map(|u| (x, u, 1, false)).collect() };
    match DANG[k].ten {
        "BeCl2" => mot("Be", ngang("Cl", 1), vec![], vec![(1, 2, "180°")]), "BeH2" => mot("Be", ngang("H", 1), vec![], vec![(1, 2, "180°")]), "CO2" => mot("C", ngang("O", 2), vec![], vec![(1, 2, "180°")]),
        "BF3" => mot("B", (0..3).map(|i| ("F", tren(i as f32), 1, false)).collect(), vec![], vec![(1, 2, "120°")]), "SO3" => mot("S", (0..3).map(|i| ("O", tren(i as f32), if i == 0 { 2 } else { 1 }, i > 0)).collect(), vec![], vec![(2, 3, "120°")]),
        "SO2" => { let mut v = hai("O", 119.0); v[0].2 = 2; v[1].3 = true; mot("S", v, vec![[0.0, 1.0, 0.0]], vec![(1, 2, "119°")]) }
        "CH4" => mot("C", bon("H"), vec![], vec![(1, 4, "109,5°")]), "CCl4" => mot("C", bon("Cl"), vec![], vec![(1, 4, "109,5°")]), "NH4+" => mot("N", bon("H"), vec![], vec![(1, 4, "109,5°")]),
        "NH3" => mot("N", chop("H", 107.0), vec![[0.0, 1.0, 0.0]], vec![(1, 3, "107°")]), "PH3" => mot("P", chop("H", 93.5), vec![[0.0, 1.0, 0.0]], vec![(1, 3, "94°")]),
        "H2O" => mot("O", hai("H", 104.5), rieng2, vec![(1, 2, "104,5°")]), "H2S" => mot("S", hai("H", 92.1), rieng2, vec![(1, 2, "92°")]),
        "PCl5" => { let mut v: Vec<_> = (0..3).map(|i| ("Cl", tren(i as f32), 1, false)).collect(); v.push(("Cl", [0.0, 1.0, 0.0], 1, false)); v.push(("Cl", [0.0, -1.0, 0.0], 1, false)); mot("P", v, vec![], vec![(1, 2, "120°"), (4, 3, "90°")]) }
        // cặp electron riêng nằm trong mặt phẳng xích đạo và đẩy các liên kết còn lại
        "SF4" => { let (s, c) = 50.8f32.to_radians().sin_cos(); let (t, e) = 86.55f32.to_radians().sin_cos(); mot("S", vec![("F", [c, 0.0, s], 1, false), ("F", [c, 0.0, -s], 1, false), ("F", [e, t, 0.0], 1, false), ("F", [e, -t, 0.0], 1, false)], vec![[-1.0, 0.0, 0.0]], vec![(1, 2, "102°")]) }
        "ClF3" => { let (t, e) = 87.5f32.to_radians().sin_cos(); mot("Cl", vec![("F", [1.0, 0.0, 0.0], 1, false), ("F", [e, t, 0.0], 1, false), ("F", [e, -t, 0.0], 1, false)], vec![[-0.5, 0.0, 0.87], [-0.5, 0.0, -0.87]], vec![(1, 2, "87,5°")]) }
        "XeF2" => mot("Xe", vec![("F", [0.0, 1.0, 0.0], 1, false), ("F", [0.0, -1.0, 0.0], 1, false)], (0..3).map(|i| tren(i as f32)).collect(), vec![]),
        "SF6" => { let mut v = vuong("F", 0.0); v.push(("F", [0.0, 1.0, 0.0], 1, false)); v.push(("F", [0.0, -1.0, 0.0], 1, false)); mot("S", v, vec![], vec![(1, 2, "90°"), (5, 1, "90°")]) }
        "BrF5" => { let mut v = vuong("F", 0.0875); v.push(("F", [0.0, 1.0, 0.0], 1, false)); mot("Br", v, vec![[0.0, -1.0, 0.0]], vec![(5, 1, "85°")]) }
        "XeF4" => mot("Xe", vuong("F", 0.0), vec![[0.0, 1.0, 0.0], [0.0, -1.0, 0.0]], vec![(1, 2, "90°")]),
        _ => unreachable!(),
    }
}
/// Ethane, ethylene, acetylene. Góc: C2H6 HCH 107,8° nên ghi góc của sách 109,5°; C2H4 HCH 117,4°, coi là 120°.
fn hydrocarbon(k: usize) -> Pt {
    let c = L * 0.62; let h = L * 0.86; let mut n: Vec<(&'static str, V)> = vec![("C", [-c, 0.0, 0.0]), ("C", [c, 0.0, 0.0])]; let mut l = vec![Lk(0, 1, k as u8 + 1, false)];
    for s in [-1.0f32, 1.0] { let i = (s > 0.0) as usize; let m = 3 - k; for j in 0..m { let u: V = match m { 3 => { let (t, e) = (90.0 + 120.0 * j as f32 + if i == 1 { 180.0 } else { 0.0 }).to_radians().sin_cos(); [s / 3.0, 0.943 * t, 0.943 * e] } 2 => [s * 0.5, if j == 0 { 0.866 } else { -0.866 }, 0.0], _ => [s, 0.0, 0.0] }; n.push(("H", cong(n[i].1, u, h))); l.push(Lk(i, n.len() - 1, 1, false)); } }
    let goc = match k { 0 => vec![(2, 0, 1, "109,5°")], 1 => vec![(2, 0, 1, "120°"), (4, 1, 5, "120°")], _ => vec![(2, 0, 1, "180°")] }; Pt { n, l, rieng: vec![], goc }
}

/// Các hình xoay được trong nhóm "Nguyên tử, liên kết", đúng thứ tự trong `ly::HINH` kể từ `ly::PHAN_TU`.
#[derive(Clone, Copy)]
enum Loai { Mot(usize), Hc(usize), Mang(usize) }
const XOAY: [Loai; 21] = [Loai::Mot(1), Loai::Mot(2), Loai::Mot(3), Loai::Mot(4), Loai::Mot(5), Loai::Mot(6), Loai::Mot(7), Loai::Mot(8), Loai::Mot(9), Loai::Mot(10), Loai::Mot(11), Loai::Mot(12), Loai::Mot(13), Loai::Hc(0), Loai::Hc(1), Loai::Hc(2), Loai::Mang(0), Loai::Mang(1), Loai::Mang(2), Loai::Mang(3), Loai::Mot(20)];
const HC: [(&str, &str); 3] = [("C2H6", "hai C lai hóa sp^{3}"), ("C2H4", "phân tử phẳng, hai C lai hóa sp^{2}"), ("C2H2", "phân tử thẳng, hai C lai hóa sp")];
const MANG: [(&str, &str); 4] = [("Tinh thể ‹NaCl›", "mỗi ion có 6 ion trái dấu bao quanh"), ("Lập phương tâm khối", "số phối trí 8, độ đặc khít 68%"), ("Lập phương tâm diện", "số phối trí 12, độ đặc khít 74%"), ("Lục phương chặt khít", "số phối trí 12, độ đặc khít 74%")];
/// Chỗ của vòng tròn để xoay: bên dưới hình, dưới cả dòng chữ. 1 độ xoay ứng với 0,9 đơn vị, 1 độ ngẩng 0,5.
pub fn tay(v: &[f32]) -> P { [(v[0] - 180.0) * 0.9, 255.0 - v[1] * 0.5] }
pub fn so_lieu(k: usize) -> Vec<String> {
    let v = match XOAY[k] { Loai::Mot(i) => { let q = &DANG[i]; let mut v = vec![format!("‹{}› ({}): {}", q.ten, q.cong, q.dang), format!("góc liên kết {}", q.goc)]; if !q.lai.is_empty() { v.push(format!("lai hóa {}", q.lai)); } v } Loai::Hc(i) => vec![format!("‹{}›: {}", HC[i].0, HC[i].1)], Loai::Mang(i) => vec![format!("{}: {}", MANG[i].0, MANG[i].1)] };
    v.iter().map(|s| tron(s)).collect()
}
/// Chữ thường cho thanh dưới màn hình: `‹CO2›` thành CO₂, `sp^{3}` thành sp³.
pub fn tron(s: &str) -> String {
    let duoi = |c: char| c.to_digit(10).map_or(c, |i| "₀₁₂₃₄₅₆₇₈₉".chars().nth(i as usize).unwrap()); let tren = |c: char| match c { '+' => '⁺', '-' | '−' => '⁻', c => c.to_digit(10).map_or(c, |i| "⁰¹²³⁴⁵⁶⁷⁸⁹".chars().nth(i as usize).unwrap()) };
    let mut o = String::new(); let mut che = ' '; for c in s.chars() { match c { '‹' => che = '‹', '›' | '}' => che = ' ', '_' | '^' => che = c, '{' => {} c => o.push(match che { '‹' if c == '+' || c == '−' => tren(c), '‹' | '_' => duoi(c), '^' => tren(c), _ => c }) } } o
}
/// Vẽ hình thứ `k`; `so`: ghi góc và tên dạng, `cap`: vẽ cặp electron riêng (mạng tinh thể: chỉ vẽ nút mạng nhỏ khi tắt).
pub fn ve(k: usize, v: &[f32], so: bool, cap: bool, pen: Pen) -> Vec<Seg> {
    let mut b = But::new(pen, true); let (yaw, up) = (v[0], v[1]);
    match XOAY[k] { Loai::Mot(i) => ve_pt(&mut b, &phan_tu(i), [0.0; 2], yaw, up, so, cap), Loai::Hc(i) => ve_pt(&mut b, &hydrocarbon(i), [0.0; 2], yaw, up, so, cap), Loai::Mang(i) => mang(&mut b, i, yaw, up) }
    if so { let t = match XOAY[k] { Loai::Mot(i) => { let q = &DANG[i]; format!("‹{}›: {}, {}", q.ten, q.dang, q.goc) } Loai::Hc(i) => format!("‹{}›: {}", HC[i].0, HC[i].1), Loai::Mang(0) => "Vòng lớn: ‹Cl-›, vòng nhỏ: ‹Na+›".into(), Loai::Mang(i) => MANG[i].0.into() }; chu(&mut b, [0.0, 176.0], 28.0, &t); }
    b.out
}
/// Vẽ phân tử trong `DANG` ở góc nhìn đặt sẵn, tâm tại `o`.
pub fn ve_dang(b: &mut But, i: usize, o: P) { let n = DANG[i].nhin; ve_pt(b, &phan_tu(i), o, n[0], n[1], true, true); }
fn chu(b: &mut But, p: P, h: f32, s: &str) { let c = crate::phanung::chu(s); hoa::ghi(b, &c, p[0] - hoa::rong(&c, h) / 2.0, p[1] - h / 2.0, h); }

/// Nửa bề rộng chỗ chữ kí hiệu nguyên tố.
const CHU: f32 = 22.0;
fn ve_pt(b: &mut But, p: &Pt, o: P, yaw: f32, up: f32, so: bool, cap: bool) {
    let q: Vec<V> = p.n.iter().map(|n| xoay(n.1, yaw, up)).collect(); let at = |v: V| -> P { [o[0] + v[0], o[1] - v[1]] };
    // nguyên tử bị nguyên tử khác che thì không viết kí hiệu
    let khuat = |i: usize| (0..q.len()).any(|j| j != i && q[j][2] > q[i][2] && (q[j][0] - q[i][0]).hypot(q[j][1] - q[i][1]) < 30.0);
    for (i, n) in p.n.iter().enumerate() { if !khuat(i) { chu(b, at(q[i]), 38.0, n.0); } }
    for &Lk(i, j, m, cho) in &p.l {
        let (a, c) = (q[i], q[j]); let w = [c[0] - a[0], c[1] - a[1]]; let l = w[0].hypot(w[1]); if l < 2.0 * CHU + 8.0 { continue; } let u = [w[0] / l, w[1] / l]; let sau = (c[2] - a[2]) / dai(cong(c, a, -1.0)); let rj = if p.n[j].0.len() > 1 { CHU + 6.0 } else { CHU }; let ri = if p.n[i].0.len() > 1 { CHU + 6.0 } else { CHU };
        let f = |t: f32, k: f32| at([a[0] + u[0] * t - u[1] * k, a[1] + u[1] * t + u[0] * k, 0.0]); let (s, e) = (ri, l - rj);
        if m > 1 { for k in 0..m { let k = (k as f32 - (m - 1) as f32 / 2.0) * 9.0; b.net(&[f(s, k), f(e, k)], 0.85, 0); } }
        else if cho { b.net(&[f(s, 0.0), f(e, 0.0)], 0.85, 0); for k in [-7.0, 7.0] { b.net(&[f(e, 0.0), f(e - 13.0, k)], 0.85, 0); } }
        else if sau > 0.3 { let r = b.pen.base; b.out.push(Seg { a: f(s, 0.0), b: f(e - 4.0, 0.0), r: [r * 0.35, r * 0.5 + 4.6], d: [1.0, 1.0] }); }
        else if sau < -0.3 { let n = (((e - s) / 9.0) as i32).max(3); for g in 0..=n { let t = g as f32 / n as f32; let k = 1.8 + 6.2 * t; let x = s + (e - s) * t; b.net(&[f(x, -k), f(x, k)], 0.6, 0); } }
        else { b.net(&[f(s, 0.0), f(e, 0.0)], 0.95, 0); }
    }
    if cap { for &(i, u) in &p.rieng { let u = xoay(u, yaw, up); mui_e(b, at(q[i]), u, 30.0, 74.0, 21.0); } }
    if !so { return; } let mut da: Vec<P> = vec![];
    for &(i, j, k, t) in &p.goc {
        // các góc bằng nhau thì ghi ở góc nào dễ đọc nhất theo hướng đang nhìn
        let h = |i: usize| don(cong(p.n[i].1, p.n[j].1, -1.0)); let a = goc(h(i), h(k)); let ke: Vec<usize> = p.l.iter().filter_map(|l| if l.0 == j { Some(l.1) } else if l.1 == j { Some(l.0) } else { None }).collect(); let mut tot: (f32, Vec<P>, P) = (12.0, vec![], [0.0; 2]);
        for (x, &m) in ke.iter().enumerate() { for &n in &ke[x + 1..] {
            if (goc(h(m), h(n)) - a).abs() > 0.8 || !((p.n[m].0 == p.n[i].0 && p.n[n].0 == p.n[k].0) || (p.n[m].0 == p.n[k].0 && p.n[n].0 == p.n[i].0)) { continue; }
            // góc bẹt: cung tròn trong mặt phẳng chứa trục y của hình
            let (u, w) = (h(m), h(n)); let g = a.to_radians(); let w = if g > 3.0 { [0.0, 1.0, 0.0] } else { w }; let v = don(cong(w, u, -cham(w, u))); let huong = |t: f32| xoay(cong(cong([0.0; 3], u, (g * t).cos()), v, (g * t).sin()), yaw, up);
            let c: Vec<P> = (0..=16).map(|i| at(cong(q[j], huong(i as f32 / 16.0), 38.0))).collect(); let e = huong(0.5); let f = e[0].hypot(e[1]); if f < 0.35 { continue; } let tam = at(q[j]);
            for r in [54.0, 62.0, 72.0, 84.0] { let m = [tam[0] + e[0] / f * (r + 14.0 * (e[0] / f).abs()), tam[1] - e[1] / f * r]; let mut ho = f * 6.0 + 20.0;
                for z in &q { ho = ho.min(cach(m, at(*z), at(*z)) - 16.0); } for l in &p.l { ho = ho.min(cach(m, at(q[l.0]), at(q[l.1])) - 3.0); } for z in &da { ho = ho.min(cach(m, *z, *z) - 34.0); }
                if cap { for (z, u) in &p.rieng { let u = xoay(*u, yaw, up); let o = at(q[*z]); ho = ho.min(cach(m, o, [o[0] + u[0] * 96.0, o[1] - u[1] * 96.0]) - 14.0); } }
                let ho = ho - (r - 54.0) * 0.08; if ho > tot.0 { tot = (ho, c.clone(), m); } }
        } }
        if !tot.1.is_empty() { b.net(&tot.1, 0.55, 0); chu(b, tot.2, 22.0, t); da.push(tot.2); }
    }
}
/// Khoảng cách từ `p` tới đoạn `ab`, tính chữ rộng hơn cao.
fn cach(p: P, a: P, b: P) -> f32 { let k = |q: P| [q[0] * 0.72, q[1]]; crate::dist_seg(k(p), k(a), k(b)) }
/// Orbital chứa một cặp electron riêng: bầu dài `l` tính từ `s`, rộng `w`, có hai chấm.
fn mui_e(b: &mut But, o: P, u: V, s: f32, l: f32, w: f32) {
    let f = u[0].hypot(u[1]); let d = if f < 0.05 { [0.0, -1.0] } else { [u[0] / f, -u[1] / f] }; let k = f.max(0.55); let s = s * k.max(0.8); let c = |t: f32, h: f32| [o[0] + d[0] * t - d[1] * h, o[1] + d[1] * t + d[0] * h];
    let v: Vec<P> = bau(40).into_iter().map(|p| c(s * 0.7 + p[0] * l * k, p[1] * w)).collect(); b.net(&v, 0.6, if u[2] < -0.45 { 1 } else { 0 }); let r = b.pen.base * 0.5 + 1.6; for h in [-6.5, 6.5] { b.cham(c(s * 0.7 + l * k * 0.66, h), r); }
}
/// Đường bao của một bầu orbital: đi từ gốc ra rồi về gốc, dài 1, nửa bề rộng 1.
pub fn bau(n: usize) -> Vec<P> {
    let r = |t: f32| t.cos().max(0.0).powf(1.5); let m = (0..=90).map(|i| { let t = (i as f32).to_radians(); r(t) * t.sin() }).fold(0.0, f32::max);
    (0..=n).map(|i| { let t = (-90.0 + 180.0 * i as f32 / n as f32).to_radians(); [r(t) * t.cos(), r(t) * t.sin() / m] }).collect()
}

// ---- mạng tinh thể ----
/// Hình cầu: tâm, bán kính, chữ bên trong.
struct Cau(V, f32, &'static str);
/// Vẽ đường gấp khúc trong không gian, bỏ phần nằm sau các hình cầu.
fn che(b: &mut But, cau: &[Cau], v: &[V], tru: usize, w: f32, dut: bool) {
    let mut run: Vec<P> = vec![]; let thay = |p: &V| !cau.iter().enumerate().any(|(i, c)| i != tru && (p[0] - c.0[0]).hypot(p[1] - c.0[1]) < c.1 + 1.5 && c.0[2] + 0.1 > p[2]);
    for p in v { if thay(p) { run.push([p[0], -p[1]]); } else { if run.len() > 1 { b.net(&run, w, dut as u8); } run.clear(); } } if run.len() > 1 { b.net(&run, w, dut as u8); }
}
fn doan(a: V, c: V) -> Vec<V> { let n = (dai(cong(c, a, -1.0)) / 3.0).ceil() as i32; (0..=n).map(|i| cong(a, cong(c, a, -1.0), i as f32 / n as f32)).collect() }
fn mang(b: &mut But, k: usize, yaw: f32, up: f32) {
    let x = |v: V| xoay(v, yaw, up); let mut cau = vec![]; let mut canh: Vec<(V, V, Vec<V>)> = vec![]; // đầu, cuối, pháp tuyến các mặt ngoài chứa đoạn này
    let lap = |a: f32| -> Vec<V> { let mut v = vec![]; for i in [-1.0, 1.0] { for j in [-1.0, 1.0] { for k in [-1.0, 1.0] { v.push([i * a, j * a, k * a]); } } } v };
    if k == 3 {
        let (a, h) = (92.0, 75.0); let dinh = |i: i32, y: f32| { let (s, c) = (60.0 * i as f32).to_radians().sin_cos(); [a * c, y, a * s] }; let mat = |i: i32| { let (s, c) = (60.0 * i as f32 + 30.0).to_radians().sin_cos(); [c, 0.0, s] };
        for y in [-h, h] { cau.push(Cau([0.0, y, 0.0], 13.0, "")); for i in 0..6 { cau.push(Cau(dinh(i, y), 13.0, "")); canh.push((dinh(i, y), dinh(i + 1, y), vec![[0.0, y.signum(), 0.0], mat(i)])); canh.push((dinh(i, y), [0.0, y, 0.0], vec![[0.0, y.signum(), 0.0]])); } } for i in 0..6 { canh.push((dinh(i, -h), dinh(i, h), vec![mat(i), mat(i - 1)])); }
        let g: Vec<V> = (0..3).map(|i| { let (s, c) = (120.0 * i as f32 + 30.0).to_radians().sin_cos(); let r = a / 3f32.sqrt(); [r * c, 0.0, r * s] }).collect(); for i in 0..3 { cau.push(Cau(g[i], 13.0, "")); canh.push((g[i], g[(i + 1) % 3], vec![])); }
    } else {
        let a = 92.0; let n = if k == 0 { 3 } else { 2 }; let t = |i: usize| if n == 3 { (i as f32 - 1.0) * a } else { (i as f32 * 2.0 - 1.0) * a };
        for d in 0..3 { for i in 0..n { for j in 0..n { let mut p = [0.0; 3]; p[(d + 1) % 3] = t(i); p[(d + 2) % 3] = t(j); let mut m = vec![]; for (e, i) in [((d + 1) % 3, i), ((d + 2) % 3, j)] { if i == 0 || i == n - 1 { let mut u = [0.0; 3]; u[e] = if i == 0 { -1.0 } else { 1.0 }; m.push(u); } } let (mut p0, mut p1) = (p, p); p0[d] = -a; p1[d] = a; canh.push((p0, p1, m)); } } }
        match k {
            0 => for i in 0..3 { for j in 0..3 { for l in 0..3 { cau.push(if (i + j + l) % 2 == 0 { Cau([t(i), t(j), t(l)], 21.0, "−") } else { Cau([t(i), t(j), t(l)], 12.0, "+") }); } } }
            1 => { for p in lap(a) { cau.push(Cau(p, 14.0, "")); canh.push((p, [0.0; 3], vec![])); } cau.push(Cau([0.0; 3], 14.0, "")); }
            _ => { for p in lap(a) { cau.push(Cau(p, 14.0, "")); } for d in 0..3 { for s in [-1.0, 1.0] { let mut u = [0.0; 3]; u[d] = s; cau.push(Cau([u[0] * a, u[1] * a, u[2] * a], 14.0, "")); for i in [-1.0, 1.0] { let (mut p, mut q) = ([a * s; 3], [a * s; 3]); p[(d + 1) % 3] = -a; p[(d + 2) % 3] = -a * i; q[(d + 1) % 3] = a; q[(d + 2) % 3] = a * i; canh.push((p, q, vec![u])); } } } }
        }
    }
    let cau: Vec<Cau> = cau.into_iter().map(|c| Cau(x(c.0), c.1, c.2)).collect();
    for (p, q, m) in canh { let thay = m.iter().any(|u| x(*u)[2] > 0.02); let dam = m.len() == 2; che(b, &cau, &doan(x(p), x(q)), usize::MAX, if thay && dam { 0.85 } else { 0.5 }, !thay); }
    for (i, c) in cau.iter().enumerate() { let v: Vec<V> = cung(0.0, 0.0, c.1, c.1, 0.0, 360.0).into_iter().map(|p| [c.0[0] + p[0], c.0[1] + p[1], c.0[2]]).collect(); che(b, &cau, &v, i, 0.7, false); if !c.2.is_empty() && !cau.iter().any(|q| q.0[2] > c.0[2] + 0.1 && (q.0[0] - c.0[0]).hypot(q.0[1] - c.0[1]) < q.1 + 6.0) { chu(b, [c.0[0], -c.0[1]], 18.0, c.2); } }
}

#[cfg(test)]
mod tests {
    use super::*;
    const PEN: Pen = Pen { color: 0, base: 3.4, feel: crate::Feel { contrast: 0.0, direction: false, kind: 0 } };
    /// Góc ghi trên hình đúng bằng góc của các hướng đã vẽ, và số cặp electron khớp công thức AXnEm.
    #[test] fn goc_ve_dung_goc_ghi() {
        for (i, q) in DANG.iter().enumerate() { let p = phan_tu(i); let v = |j: usize| cong(p.n[j].1, p.n[0].1, -1.0);
            for &(a, _, c, t) in &p.goc { let s: f32 = t.trim_end_matches('°').replace(',', ".").parse().unwrap(); assert!((goc(v(a), v(c)) - s).abs() < 0.8, "{} {t} {}", q.ten, goc(v(a), v(c))); assert!(q.goc.contains(t.trim_end_matches('°')), "{}", q.ten); }
            let dem = |c: char| q.cong.split_once(c).map_or(0, |r| r.1.strip_prefix("_{").map_or(1, |r| r[..1].parse().unwrap())); assert_eq!(dem('X'), p.l.len(), "{}", q.ten); assert_eq!(dem('E'), p.rieng.len(), "{}", q.ten); if q.lai.is_empty() { continue; }
            // số AO lai hóa = số nguyên tử liên kết + số cặp electron riêng
            assert_eq!(p.l.len() + p.rieng.len(), match q.lai { "sp" => 2, "sp^{2}" => 3, _ => 4 }, "{}", q.ten); }
        let p = hydrocarbon(0); let v = |a: usize, c: usize| cong(p.n[a].1, p.n[c].1, -1.0); assert!((goc(v(2, 0), v(1, 0)) - 109.5).abs() < 0.2); assert!((goc(v(2, 0), v(3, 0)) - 109.5).abs() < 0.2); let p = hydrocarbon(1); let v = |a: usize, c: usize| cong(p.n[a].1, p.n[c].1, -1.0); assert!((goc(v(2, 0), v(3, 0)) - 120.0).abs() < 0.2);
    }
    /// Công thức VSEPR và dạng khớp với phần Lewis đã có.
    #[test] fn khop_lewis() { for q in &DANG { if q.ten == "BrF5" { continue; } let g = q.cong.replace("_{", "").replace('}', ""); let t = crate::lewis::hinh_hoc(q.ten).unwrap_or_else(|| panic!("{}", q.ten)); let t: String = t.chars().map(|c| "₀₁₂₃₄₅₆₇₈₉".chars().position(|q| q == c).map_or(c, |i| (b'0' + i as u8) as char)).collect(); assert!(t.starts_with(&format!("{g}: dạng {}", q.dang.trim_end_matches(" đều"))), "{t} / {g} {}", q.dang); } }
    #[test] fn xoay_moi_phia() { for k in 0..XOAY.len() { for y in (0..360).step_by(23) { for u in [-90.0, -40.0, 0.0, 33.0, 90.0] { let o = ve(k, &[y as f32, u], true, true, PEN); assert!(!o.is_empty() && o.len() < 40000 && o.iter().all(|s| s.a.iter().chain(&s.b).all(|c| c.is_finite() && c.abs() < 700.0)), "{k}"); } } } }
}
