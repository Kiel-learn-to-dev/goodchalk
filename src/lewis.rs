//! Công thức electron và công thức Lewis. Mỗi chất ghi thành lưới nguyên tử và liên kết; cặp electron riêng tính từ số electron hóa trị,
//! nên không có chỗ để ghi sai số chấm. Kiểm thử đếm lại tổng electron và quy tắc octet của từng chất.
use crate::{geo::{Pen, P}, hinhmau::*, hoa::{chat, ghi, rong, thuong}, Seg};

/// Hàng cách nhau bằng `/`, ô cách nhau bằng khoảng trắng, `.` là ô trống. Liên kết: `-` đơn, `=` đôi, `#` ba, `|` đơn dọc, `"` đôi dọc,
/// `\` `%` chéo, `>` `<` `^` `v` cho - nhận theo chiều mũi tên, `#<` ba trong đó một cặp do bên phải cho. `O-`, `N+`: chỗ mang điện tích.
const CHAT: [(&str, &str); 77] = [
    ("H2", "H - H"), ("F2", "F - F"), ("Cl2", "Cl - Cl"), ("Br2", "Br - Br"), ("I2", "I - I"), ("O2", "O = O"), ("N2", "N # N"), ("HF", "H - F"), ("HCl", "H - Cl"), ("HBr", "H - Br"), ("HI", "H - I"),
    ("H2O", "H - O - H"), ("H2S", "H - S - H"), ("H2O2", "H - O - O - H"), ("OF2", "F - O - F"), ("Cl2O", "Cl - O - Cl"), ("SCl2", "Cl - S - Cl"), ("BeCl2", "Cl - Be - Cl"), ("BeH2", "H - Be - H"), ("CO2", "O = C = O"), ("CS2", "S = C = S"), ("CO", "C #< O"), ("SO2", "O = S > O"), ("O3", "O = O > O"), ("N2O", "N # N > O"), ("HCN", "H - C # N"), ("HClO", "H - O - Cl"),
    ("NH3", "H - N - H/. . | . ./. . H . ."), ("PH3", "H - P - H/. . | . ./. . H . ."), ("NF3", "F - N - F/. . | . ./. . F . ."), ("NCl3", "Cl - N - Cl/. . | . ./. . Cl . ."), ("PCl3", "Cl - P - Cl/. . | . ./. . Cl . ."), ("BF3", "F - B - F/. . | . ./. . F . ."), ("BCl3", "Cl - B - Cl/. . | . ./. . Cl . ."), ("AlCl3", "Cl - Al - Cl/. . | . ./. . Cl . ."),
    ("CH4", ". . H . ./. . | . ./H - C - H/. . | . ./. . H . ."), ("SiH4", ". . H . ./. . | . ./H - Si - H/. . | . ./. . H . ."), ("CCl4", ". . Cl . ./. . | . ./Cl - C - Cl/. . | . ./. . Cl . ."), ("CF4", ". . F . ./. . | . ./F - C - F/. . | . ./. . F . ."), ("SiCl4", ". . Cl . ./. . | . ./Cl - Si - Cl/. . | . ./. . Cl . ."), ("CHCl3", ". . H . ./. . | . ./Cl - C - Cl/. . | . ./. . Cl . ."), ("CH3Cl", ". . H . ./. . | . ./H - C - Cl/. . | . ./. . H . ."),
    ("SO3", ". . O . ./. . \" . ./O < S > O"), ("COCl2", ". . O . ./. . \" . ./Cl - C - Cl"), ("HCHO", ". . O . ./. . \" . ./H - C - H"), ("CH2O", ". . O . ./. . \" . ./H - C - H"), ("HNO2", "H - O - N = O"), ("HNO3", "H - O - N = O/. . . . v . ./. . . . O . ."), ("H2CO3", ". . . . O . . . ./. . . . \" . . . ./H - O - C - O - H"), ("H2SO3", "H - O - S - O - H/. . . . v . . . ./. . . . O . . . ."),
    ("H2SO4", ". . . . O . . . ./. . . . ^ . . . ./H - O - S - O - H/. . . . v . . . ./. . . . O . . . ."), ("H3PO4", ". . . . O . . . ./. . . . ^ . . . ./H - O - P - O - H/. . . . | . . . ./. . . . O . . . ./. . . . | . . . ./. . . . H . . . ."), ("HClO2", "H - O - Cl > O"), ("HClO3", "H - O - Cl > O/. . . . v . ./. . . . O . ."), ("HClO4", ". . . . O . ./. . . . ^ . ./H - O - Cl > O/. . . . v . ./. . . . O . ."), ("N2O5", "O = N - O - N = O/. . v . . . v . ./. . O . . . O . ."), ("N2H4", "H - N - N - H/. . | . | . ./. . H . H . ."),
    ("C2H6", ". . H . H . ./. . | . | . ./H - C - C - H/. . | . | . ./. . H . H . ."), ("C2H4", ". H . . . . . H ./. . \\ . . . % . ./. . . C = C . . ./. . % . . . \\ . ./. H . . . . . H ."), ("C2H2", "H - C # C - H"),
    ("PCl5", "Cl . Cl . Cl/. \\ | % ./. . P . ./. % . \\ ./Cl . . . Cl"), ("SF6", "F . F . F/. \\ | % ./. . S . ./. % | \\ ./F . F . F"), ("SF4", ". . F . ./. . | . ./F - S - F/. . | . ./. . F . ."), ("XeF2", "F - Xe - F"), ("XeF4", ". . F . ./. . | . ./F - Xe - F/. . | . ./. . F . ."), ("ClF3", "F - Cl - F/. . | . ./. . F . ."),
    ("OH-", "O- - H"), ("CN-", "C- # N"), ("H3O+", "H - O+ - H/. . | . ./. . H . ."), ("NH4+", ". . H . ./. . | . ./H - N+ - H/. . | . ./. . H . ."), ("NO2-", "O = N - O-"), ("NO3-", "O = N - O-/. . v . ./. . O . ."), ("CO32-", ". . O . ./. . \" . ./O- - C - O-"), ("HCO3-", ". . . . O . ./. . . . \" . ./H - O - C - O-"), ("SO32-", "O- - S - O-/. . v . ./. . O . ."), ("SO42-", ". . O . ./. . ^ . ./O- - S - O-/. . v . ./. . O . ."), ("PO43-", ". . O . ./. . ^ . ./O- - P - O-/. . | . ./. . O- . ."),
];

fn hoa_tri(s: &str) -> i32 { match s { "H" => 1, "Be" => 2, "B" | "Al" => 3, "C" | "Si" => 4, "N" | "P" => 5, "O" | "S" => 6, "F" | "Cl" | "Br" | "I" => 7, "Xe" => 8, _ => 0 } }
struct Nguyen { ten: String, at: P, rieng: i32 }
/// a, b, số cặp dùng chung, đầu nhận của cặp cho - nhận
struct Lk { a: usize, b: usize, cap: i32, nhan: Option<usize> }
struct Pt { n: Vec<Nguyen>, l: Vec<Lk>, dien: i32 }

thread_local! { static DOI: std::cell::Cell<bool> = const { std::cell::Cell::new(false) }; }
/// Cặp cho - nhận từ S, P, Cl sang O vẽ bằng nối đôi (S=O) thay cho mũi tên. N, C, O không quá bốn liên kết nên luôn giữ mũi tên.
pub fn noi_doi() -> bool { DOI.with(|d| d.get()) }
pub fn dat_noi_doi(on: bool) { DOI.with(|d| d.set(on)); }

fn doc(s: &str) -> Pt {
    let g: Vec<Vec<&str>> = s.split('/').map(|r| r.split_whitespace().collect()).collect(); let mut n = vec![]; let mut id = std::collections::HashMap::new(); let mut dien = 0;
    for (r, row) in g.iter().enumerate() { for (c, t) in row.iter().enumerate() { if t.as_bytes()[0].is_ascii_uppercase() { let ten = t.trim_end_matches(['+', '-']); let d = if t.ends_with('+') { 1 } else if t.ends_with('-') { -1 } else { 0 }; dien += d; id.insert((r as i32, c as i32), n.len()); n.push(Nguyen { ten: ten.into(), at: [c as f32 * 44.0, r as f32 * 40.0], rieng: hoa_tri(ten) - d }); } } }
    let mut l = vec![];
    for (r, row) in g.iter().enumerate() { for (c, t) in row.iter().enumerate() { let (dr, dc, cap, nhan) = match *t { "-" => (0, 1, 1, 0), "=" => (0, 1, 2, 0), "#" => (0, 1, 3, 0), ">" => (0, 1, 1, 1), "<" => (0, 1, 1, -1), "#<" => (0, 1, 3, -1), "|" => (1, 0, 1, 0), "\"" => (1, 0, 2, 0), "v" => (1, 0, 1, 1), "^" => (1, 0, 1, -1), "\\" => (1, 1, 1, 0), "%" => (1, -1, 1, 0), _ => continue };
        let (r, c) = (r as i32, c as i32); let (Some(&a), Some(&b)) = (id.get(&(r - dr, c - dc)), id.get(&(r + dr, c + dc))) else { continue }; let nh = match nhan { 1 => Some(b), -1 => Some(a), _ => None }; let (cap, nh) = match nh { Some(k) if cap == 1 && noi_doi() && matches!(n[if k == a { b } else { a }].ten.as_str(), "S" | "P" | "Cl") => (2, None), _ => (cap, nh) }; let thuong = cap - nh.is_some() as i32; n[a].rieng -= thuong; n[b].rieng -= thuong; if let Some(k) = nh { n[if k == a { b } else { a }].rieng -= 2; } l.push(Lk { a, b, cap, nhan: nh }); } }
    Pt { n, l, dien }
}
fn khoa(s: &str) -> Option<String> { let c = chat(s).ok()?; Some(c.thuan.replace(['^', '-', '+'], "") + if c.dien > 0 { "+" } else if c.dien < 0 { "-" } else { "" }) }
fn tim(s: &str) -> Result<&'static str, String> { let k = khoa(s).ok_or_else(|| format!("Chưa đọc được \"{s}\""))?; CHAT.iter().find(|c| khoa(c.0).as_deref() == Some(&k)).map(|c| c.1).ok_or_else(|| format!("Chưa có công thức Lewis của {s}")) }

const CAO: f32 = 38.0;
fn net(p: &Pt, cham: bool, pen: Pen) -> Vec<Seg> {
    let dong = (0..p.n.len()).any(|i| p.l.iter().filter(|l| l.a == i || l.b == i).count() > 4); let gan = match (cham, dong) { (_, true) => [1.3, 1.3], (true, _) => [0.8, 0.92], _ => [1.0, 1.0] }; let tam: Vec<P> = p.n.iter().map(|n| [n.at[0] * gan[0], n.at[1] * gan[1]]).collect();
    let mut b = But::new(pen, true); let chu = |s: &str| (thuong(s), rong(&thuong(s), CAO)); let r = pen.base * 0.55 + 1.7; let mut huong: Vec<Vec<P>> = vec![vec![]; p.n.len()];
    // khoảng cách từ tâm chữ tới mép theo một hướng
    let mep = |i: usize, u: P, them: f32| { let w = chu(&p.n[i].ten).1 / 2.0 + them; let h = CAO / 2.0 + them; (w / u[0].abs().max(1e-3)).min(h / u[1].abs().max(1e-3)) };
    for (n, q) in p.n.iter().zip(&tam) { let (t, w) = chu(&n.ten); ghi(&mut b, &t, q[0] - w / 2.0, q[1] - CAO / 2.0, CAO); }
    for l in &p.l { let (a, c) = (tam[l.a], tam[l.b]); let d = [c[0] - a[0], c[1] - a[1]]; let q = d[0].hypot(d[1]); let u = [d[0] / q, d[1] / q]; huong[l.a].push(u); huong[l.b].push([-u[0], -u[1]]); let (s, e) = (mep(l.a, u, 7.0), q - mep(l.b, u, 7.0)); let at = |t: f32, k: f32| [a[0] + u[0] * t - u[1] * k, a[1] + u[1] * t + u[0] * k];
        if cham { let m = (s + e) / 2.0; let buoc = 10.5; for k in 0..l.cap { let t = m + (k as f32 - (l.cap - 1) as f32 / 2.0) * buoc; for v in [-6.0, 6.0] { b.cham(at(t, v), r); } } }
        else { for k in 0..l.cap { let v = (k as f32 - (l.cap - 1) as f32 / 2.0) * 9.0; b.net(&[at(s, v), at(e, v)], 0.8, 0); if let (0, Some(nh)) = (k, l.nhan) { let (dau, h) = if nh == l.b { (e, -1.0) } else { (s, 1.0) }; b.net(&[at(dau + 11.0 * h, v - 6.0), at(dau, v), at(dau + 11.0 * h, v + 6.0)], 0.8, 0); } } } }
    for (i, n) in p.n.iter().enumerate() { let mut con = n.rieng / 2; let c = std::f32::consts::FRAC_1_SQRT_2; let h0 = huong[i].clone(); let trong = [[0.0f32, -1.0f32], [0.0, 1.0], [-1.0, 0.0], [1.0, 0.0]].iter().filter(|u| !h0.iter().any(|h| h[0] * u[0] + h[1] * u[1] > 0.75)).count() as i32;
        // nguyên tử đầu mút còn một cặp thì đặt đối diện liên kết; thiếu chỗ ngang dọc thì đặt chéo cho cân
        let cho: Vec<P> = if h0.len() == 1 && con == 1 { vec![[-h0[0][0], -h0[0][1]]] } else if con <= trong { vec![[0.0, -1.0], [0.0, 1.0], [-1.0, 0.0], [1.0, 0.0]] } else { match h0.len() { 2 => vec![[0.0, -1.0], [-c, c], [c, c]], 3 => vec![[-c, -c], [c, -c]], _ => vec![[c, -c], [-c, c]] } };
        for u in cho { if con == 0 { break; } if huong[i].iter().any(|h| h[0] * u[0] + h[1] * u[1] > 0.75) { continue; } let t = mep(i, u, 9.0); let m = [tam[i][0] + u[0] * t, tam[i][1] + u[1] * t]; for v in [-6.0, 6.0] { b.cham([m[0] - u[1] * v, m[1] + u[0] * v], r); } huong[i].push(u); con -= 1; } }
    if p.dien != 0 { let k = khung(&b.out); for (x, s) in [(k.x0 - 16.0, 1.0), (k.x1 + 16.0, -1.0)] { b.net(&[[x + 10.0 * s, k.y0 - 8.0], [x, k.y0 - 8.0], [x, k.y1 + 8.0], [x + 10.0 * s, k.y1 + 8.0]], 0.8, 0); } let t = format!("{}{}", if p.dien.abs() > 1 { p.dien.abs().to_string() } else { String::new() }, if p.dien > 0 { "+" } else { "−" }); ghi(&mut b, &thuong(&t), k.x1 + 24.0, k.y0 - 16.0, 24.0); }
    b.out
}
/// Dạng hình học theo mô hình VSEPR; chỉ khi có đúng một nguyên tử trung tâm. Góc chỉ ghi với chất có số liệu quen dùng.
fn vsepr(p: &Pt, ten: &str) -> Option<String> {
    let bac: Vec<usize> = (0..p.n.len()).map(|i| p.l.iter().filter(|l| l.a == i || l.b == i).count()).collect(); let mut tt = (0..p.n.len()).filter(|&i| bac[i] > 1); let i = tt.next()?; if tt.next().is_some() { return None; } let (n, m) = (bac[i], (p.n[i].rieng / 2) as usize);
    let dang = match (n, m) { (2, 0) | (2, 3) => "đường thẳng", (3, 0) => "tam giác phẳng", (2, 1) | (2, 2) => "góc (chữ V)", (4, 0) => if p.l.iter().map(|l| if l.a == i { l.b } else { l.a }).all(|k| p.n[k].ten == p.n[if p.l[0].a == i { p.l[0].b } else { p.l[0].a }].ten) { "tứ diện đều" } else { "tứ diện" }, (3, 1) => "chóp tam giác", (5, 0) => "lưỡng chóp tam giác", (4, 1) => "bập bênh", (3, 2) => "chữ T", (6, 0) => "bát diện", (4, 2) => "vuông phẳng", _ => return None };
    let goc = match ten { "H2O" => "104,5°", "NH3" => "107°", "CH4" | "CCl4" | "NH4+" | "CF4" | "SiH4" | "SiCl4" | "SO42-" => "109,5°", "CO2" | "BeCl2" | "CS2" | "HCN" | "BeH2" | "N2O" => "180°", "BF3" | "BCl3" | "SO3" | "CO32-" | "NO3-" => "120°", "SF6" | "XeF4" => "90°", "PCl5" => "90° và 120°", _ => "" };
    Some(format!("AX{}{}: dạng {dang}{}", chi(n), if m > 0 { format!("E{}", chi(m)) } else { String::new() }, if goc.is_empty() { String::new() } else { format!(", góc liên kết {goc}") }))
}
/// Dòng dạng hình học của một chất đã có công thức Lewis.
#[cfg(test)]
pub(crate) fn hinh_hoc(s: &str) -> Option<String> { vsepr(&doc(tim(s).ok()?), s) }
fn chi(n: usize) -> String { if n < 2 { String::new() } else { "₀₁₂₃₄₅₆₇₈₉".chars().nth(n).unwrap().to_string() } }

/// Công thức electron, công thức Lewis, rồi dòng hình học phân tử.
pub fn ve(s: &str, at: P, pen: Pen) -> Result<Vec<Vec<Seg>>, String> {
    let p = doc(tim(s)?); let pen = Pen { base: pen.base.min(6.0), ..pen }; let mut x = at[0]; let mut o = vec![]; let mut y1 = at[1]; for cham in [true, false] { let mut v = net(&p, cham, pen); let k = khung(&v); let d = [x - k.x0, at[1] - k.y0]; for g in &mut v { g.a = [g.a[0] + d[0], g.a[1] + d[1]]; g.b = [g.b[0] + d[0], g.b[1] + d[1]]; } x += k.x1 - k.x0 + 110.0; y1 = y1.max(at[1] + k.y1 - k.y0); o.push(v); }
    let ten = CHAT.iter().find(|c| khoa(c.0) == khoa(s)).map_or("", |c| c.0); if let Some(t) = vsepr(&p, ten) { let mut b = But::new(pen, true); ghi(&mut b, &thuong(&t), at[0], y1 + 36.0, 32.0); o.push(b.out); } Ok(o)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn dung_electron_va_octet() {
        for (k, s) in CHAT { let p = doc(s); let c = chat(k).unwrap(); assert_eq!(p.dien as i64, c.dien, "{k}"); assert_eq!(s.split(['/', ' ']).filter(|t| !t.is_empty() && *t != "." && !t.as_bytes()[0].is_ascii_uppercase()).count(), p.l.len(), "{k}: lien ket hut");
            let mut d: Vec<(String, i64)> = vec![]; for n in &p.n { match d.iter_mut().find(|q| q.0 == n.ten) { Some(q) => q.1 += 1, None => d.push((n.ten.clone(), 1)) } } d.sort(); let mut e = c.dem.clone(); e.sort(); assert_eq!(d, e, "{k}");
            let tong: i32 = p.n.iter().map(|n| hoa_tri(&n.ten)).sum::<i32>() - p.dien; assert_eq!(tong, p.n.iter().map(|n| n.rieng).sum::<i32>() + 2 * p.l.iter().map(|l| l.cap).sum::<i32>(), "{k}");
            for (i, n) in p.n.iter().enumerate() { assert!(n.rieng >= 0 && n.rieng % 2 == 0, "{k} {}", n.ten); let v = n.rieng + 2 * p.l.iter().filter(|l| l.a == i || l.b == i).map(|l| l.cap).sum::<i32>(); let mong = match n.ten.as_str() { "H" => 2, "Be" => 4, "B" | "Al" => 6, _ => 8 }; if !["PCl5", "SF6", "SF4", "XeF2", "XeF4", "ClF3"].contains(&k) { assert_eq!(v, mong, "{k} {}", n.ten); } } }
    }
    #[test] fn hai_cach_ve() {
        dat_noi_doi(true); let mut doi = vec![];
        for (k, s) in CHAT { dat_noi_doi(false); let p = doc(s); dat_noi_doi(true); let q = doc(s); let tong = |p: &Pt| p.n.iter().map(|n| n.rieng).sum::<i32>() + 2 * p.l.iter().map(|l| l.cap).sum::<i32>(); assert_eq!(tong(&p), tong(&q), "{k}"); assert_eq!(vsepr(&p, k), vsepr(&q, k), "{k}");
            for (i, n) in q.n.iter().enumerate() { assert!(n.rieng >= 0 && n.rieng % 2 == 0, "{k}"); let v = n.rieng + 2 * q.l.iter().filter(|l| l.a == i || l.b == i).map(|l| l.cap).sum::<i32>(); if matches!(n.ten.as_str(), "O" | "N" | "C") { assert_eq!(v, 8, "{k}"); } }
            let m = |p: &Pt| p.l.iter().filter(|l| l.nhan.is_some()).count(); if m(&q) < m(&p) { assert_eq!(m(&q), 0, "{k}"); doi.push(k); } }
        dat_noi_doi(false); assert_eq!(doi, ["SO2", "SO3", "H2SO3", "H2SO4", "H3PO4", "HClO2", "HClO3", "HClO4", "SO32-", "SO42-", "PO43-"]);
    }
    #[test] fn hinh_hoc() { let f = |s: &str| vsepr(&doc(tim(s).unwrap()), s).unwrap_or_default(); assert_eq!(f("H2O"), "AX₂E₂: dạng góc (chữ V), góc liên kết 104,5°"); assert!(f("SO2").starts_with("AX₂E: dạng góc")); assert!(f("NH3").contains("chóp tam giác")); assert!(f("CO2").contains("đường thẳng")); assert!(f("SO3").starts_with("AX₃: dạng tam giác phẳng")); assert!(f("PCl5").contains("lưỡng chóp")); assert!(f("ClF3").contains("chữ T")); assert!(f("XeF4").contains("vuông phẳng")); assert!(f("CHCl3").ends_with("tứ diện")); assert_eq!(f("C2H4"), ""); assert_eq!(f("HCl"), ""); }
    #[test] fn tim_theo_cach_nhap() { for s in ["SO42-", "SO4^2-", "NH4+", "CO32-", "OH-", "H2O"] { assert!(tim(s).is_ok(), "{s}"); } for s in ["NO2", "Fe", "", "abc", "SO4"] { assert!(tim(s).is_err(), "{s}"); } }
}
