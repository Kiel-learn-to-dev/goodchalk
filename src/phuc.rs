//! Phức chất: đọc công thức như [Cu(NH3)4]2+, xét dạng hình học, liệt kê đồng phân cis, trans, fac, mer rồi vẽ.
//! Dạng hình học của số phối trí 4 lấy theo bảng các phức đã biết; không có trong bảng thì báo, không đoán.
use crate::{geo::{Pen, P}, hinhmau::*, Seg};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Dang { Thang, TuDien, Vuong, ThapDoi, BatDien }
impl Dang { pub fn ten(self) -> &'static str { match self { Dang::Thang => "đường thẳng", Dang::TuDien => "tứ diện", Dang::Vuong => "vuông phẳng", Dang::ThapDoi => "lưỡng tháp tam giác", Dang::BatDien => "bát diện" } } }
/// Phức chất đã đọc: phối tử ở từng đỉnh theo thứ tự của `dinh`.
#[derive(Clone, Debug, PartialEq)]
pub struct Phuc { pub kl: String, pub oxi: i32, pub dt: i32, pub dang: Dang, pub pt: Vec<usize> }

/// Phối tử: cách viết, điện tích, chữ khi nối về bên trái, bên phải (nguyên tử cho electron đứng sát liên kết).
const PT: &[(&str, i32, &str, &str)] = &[("NH3", 0, "H3N", "NH3"), ("H2O", 0, "H2O", "OH2"), ("OH2", 0, "H2O", "OH2"), ("OH", -1, "HO", "OH"), ("CO", 0, "OC", "CO"), ("CN", -1, "NC", "CN"), ("SCN", -1, "NCS", "SCN"), ("NCS", -1, "SCN", "NCS"), ("F", -1, "F", "F"), ("Cl", -1, "Cl", "Cl"), ("Br", -1, "Br", "Br"), ("I", -1, "I", "I")];
/// Kim loại và các số oxi hóa thường gặp trong phức.
const KL: &[(&str, &[i32])] = &[("Cu", &[1, 2]), ("Ag", &[1]), ("Au", &[1, 3]), ("Zn", &[2]), ("Cd", &[2]), ("Hg", &[2]), ("Fe", &[0, 2, 3]), ("Co", &[2, 3]), ("Ni", &[0, 2]), ("Cr", &[0, 2, 3]), ("Mn", &[2, 3]), ("Pt", &[2, 4]), ("Pd", &[2, 4]), ("Al", &[3]), ("Ti", &[3, 4]), ("V", &[2, 3]), ("Sc", &[3]), ("Rh", &[3]), ("Ir", &[3]), ("Ru", &[2, 3])];
/// Ion cầu ngoại.
const NGOAI: &[(&str, i32)] = &[("SO4", -2), ("NO3", -1), ("ClO4", -1), ("Cl", -1), ("Br", -1), ("OH", -1), ("NH4", 1), ("K", 1), ("Na", 1), ("Li", 1), ("I", -1)];
/// Bảng chọn. Số sau dấu # là thứ tự đồng phân.
pub const PHUC: &[(&str, &str)] = &[
    ("[Cu(NH3)4]2+", ""), ("[Cu(H2O)6]2+", ""), ("[Cu(NH3)4(H2O)2]2+#1", "trans"), ("[CuCl4]2-", ""), ("[Ag(NH3)2]+", ""), ("[Zn(NH3)4]2+", ""), ("[Zn(OH)4]2-", ""), ("[Al(OH)4]-", ""), ("[Al(H2O)6]3+", ""), ("[Fe(H2O)6]2+", ""), ("[Fe(H2O)6]3+", ""), ("[Fe(H2O)5(SCN)]2+", ""), ("[Fe(CN)6]4-", ""), ("[Fe(CN)6]3-", ""), ("[FeF6]3-", ""), ("[Fe(CO)5]", ""), ("[Co(NH3)6]3+", ""), ("[CoF6]3-", ""), ("[Co(H2O)6]2+", ""), ("[CoCl4]2-", ""), ("[Cr(H2O)6]3+", ""), ("[Ni(NH3)6]2+", ""), ("[Ni(H2O)6]2+", ""), ("[Ni(CN)4]2-", ""), ("[Ni(CO)4]", ""), ("[PtCl4]2-", ""), ("[PtCl2(NH3)2]#0", "cis"), ("[PtCl2(NH3)2]#1", "trans"), ("[CoCl2(NH3)4]+#0", "cis"), ("[CoCl2(NH3)4]+#1", "trans"), ("[CoCl3(NH3)3]#0", "fac"), ("[CoCl3(NH3)3]#1", "mer"),
];

/// Công thức có chỉ số trên dưới để ghi trên bảng chọn: [Cu(NH₃)₄]²⁺.
pub fn dep(s: &str) -> String { let mut sau = false; s.split('#').next().unwrap_or("").chars().map(|c| { if c == ']' { sau = true; return c; } let k = c.to_digit(10).map(|k| k as usize); match (sau, k, c) { (false, Some(k), _) => "₀₁₂₃₄₅₆₇₈₉".chars().nth(k).unwrap(), (true, Some(k), _) => "⁰¹²³⁴⁵⁶⁷⁸⁹".chars().nth(k).unwrap(), (true, _, '+') => '⁺', (true, _, '-') => '⁻', _ => c } }).collect() }
fn thuong(s: &str) -> String { s.chars().filter(|c| *c != ' ' && *c != '_' && *c != '^').map(|c| if let Some(i) = "₀₁₂₃₄₅₆₇₈₉".chars().position(|q| q == c) { (b'0' + i as u8) as char } else if let Some(i) = "⁰¹²³⁴⁵⁶⁷⁸⁹".chars().position(|q| q == c) { (b'0' + i as u8) as char } else { match c { '⁺' => '+', '⁻' | '−' | '–' => '-', c => c } }).collect() }
fn so(c: &[char], i: &mut usize) -> usize { let mut n = 0usize; let j = *i; while *i < c.len() && c[*i].is_ascii_digit() { n = (n * 10 + c[*i] as usize - 48).min(99); *i += 1; } if j == *i { 1 } else { n } }
/// Điện tích viết sau ngoặc: 2+, +2, +, 3-. Chuỗi rỗng là phức trung hòa.
fn dien_tich(s: &str) -> Option<i32> { if s.is_empty() { return Some(0); } let d = if s.contains('+') { 1 } else if s.contains('-') { -1 } else { return None }; let n: String = s.chars().filter(|c| !matches!(c, '+' | '-')).collect(); if s.len() != n.len() + 1 { return None; } if n.is_empty() { Some(d) } else { n.parse::<i32>().ok().filter(|n| (1..=6).contains(n)).map(|n| n * d) } }
/// Tổng điện tích của các ion cầu ngoại.
fn cau_ngoai(s: &str) -> Option<i32> {
    let c: Vec<char> = s.chars().collect(); let mut i = 0; let mut q = 0; while i < c.len() { let mo = c[i] == '('; if mo { i += 1; } let con: String = c[i..].iter().collect(); let e = NGOAI.iter().find(|e| con.starts_with(e.0))?; i += e.0.len(); if mo { if c.get(i) != Some(&')') { return None; } i += 1; } q += e.1 * so(&c, &mut i) as i32; } Some(q)
}
/// Đọc công thức. None: không phải phức chất. Err: là phức chất nhưng chưa vẽ được.
pub fn doc(s: &str) -> Option<Result<Phuc, String>> { let t = thuong(s); let (t, k) = match t.split_once('#') { Some((a, b)) => (a.to_string(), b.parse().unwrap_or(0)), None => (t, 0) }; let (_, ds) = match tach(&t)? { Ok(q) => q, Err(e) => return Some(Err(e)) }; let n = ds.len(); Some(ds.into_iter().nth(k.min(n - 1)).map(|q| q.1).ok_or_else(|| "Chưa vẽ được phức chất này".into())) }
/// Mọi đồng phân của một công thức: tên (cis, trans, fac, mer hoặc rỗng) và phức.
pub fn dong_phan(s: &str) -> Option<Result<Vec<(String, Phuc)>, String>> { Some(tach(&thuong(s))?.map(|q| q.1)) }
type Ds = Vec<(String, Phuc)>;
fn tach(t: &str) -> Option<Result<(String, Ds), String>> {
    let (a, b) = (t.find('[')?, t.find(']')?); if b < a || !t.is_ascii() { return None; } let trong = &t[a + 1..b]; let kl = KL.iter().filter(|k| trong.starts_with(k.0)).max_by_key(|k| k.0.len())?; let c: Vec<char> = trong[kl.0.len()..].chars().collect(); if c.is_empty() { return None; } let mut i = 0; let mut v: Vec<(usize, usize)> = vec![];
    let sai = || Some(Err("Phối tử vẽ được: NH3, H2O, OH, CO, CN, SCN, F, Cl, Br, I".to_string()));
    while i < c.len() { let mo = c[i] == '('; if mo { i += 1; } let con: String = c[i..].iter().collect(); let Some(p) = (0..PT.len()).filter(|p| con.starts_with(PT[*p].0)).max_by_key(|p| PT[*p].0.len()) else { return sai() }; i += PT[p].0.len(); if mo { if c.get(i) != Some(&')') { return sai(); } i += 1; } let n = so(&c, &mut i); let p = if PT[p].0 == "OH2" { 1 } else { p }; if let Some(q) = v.iter_mut().find(|q| q.0 == p) { q.1 += n; } else { v.push((p, n)); } }
    let sau = &t[b + 1..]; let truoc = &t[..a]; let dt = if truoc.is_empty() { dien_tich(sau).or_else(|| cau_ngoai(sau).map(|q| -q)) } else { cau_ngoai(truoc).zip(if sau.is_empty() { Some(0) } else { None }).map(|q| -q.0) };
    let Some(dt) = dt else { return Some(Err("Viết điện tích sau ngoặc, ví dụ [Cu(NH3)4]2+".into())) }; let n: usize = v.iter().map(|q| q.1).sum(); let oxi = dt - v.iter().map(|q| PT[q.0].1 * q.1 as i32).sum::<i32>();
    if !kl.1.contains(&oxi) { return Some(Err(format!("Xem lại điện tích: {} đang có số oxi hóa {}", kl.0, if oxi > 0 { format!("+{oxi}") } else { oxi.to_string() }))); }
    let chi = |f: &[&str]| v.iter().all(|q| f.contains(&PT[q.0].0)); const HAL: &[&str] = &["F", "Cl", "Br", "I"];
    let dang = match (n, kl.0, oxi) {
        (2, "Ag" | "Cu" | "Au", 1) | (2, "Hg", 2) => Dang::Thang, (5, "Fe", 0) if chi(&["CO"]) => Dang::ThapDoi, (6, _, o) if o >= 2 || (kl.0 == "Cr" && chi(&["CO"])) => Dang::BatDien,
        (4, "Pt" | "Pd", 2) | (4, "Au", 3) => Dang::Vuong, (4, "Ni", 2) if chi(&["CN"]) => Dang::Vuong, (4, "Cu", 2) if chi(&["NH3", "H2O", "OH"]) => Dang::Vuong,
        (4, "Zn" | "Cd" | "Hg", 2) | (4, "Al", 3) | (4, "Cu", 1) => Dang::TuDien, (4, "Co", 2) if chi(&["Cl", "Br", "I", "SCN", "NCS", "OH"]) => Dang::TuDien, (4, "Cu" | "Ni" | "Mn" | "Fe", 2) | (4, "Fe", 3) if chi(HAL) => Dang::TuDien, (4, "Ni", 0) if chi(&["CO"]) => Dang::TuDien,
        _ => return Some(Err("Chưa có dạng hình học của phức chất này".into())),
    };
    let ds = xep(dang, &v).into_iter().map(|(t, pt)| (t, Phuc { kl: kl.0.into(), oxi, dt, dang, pt })).collect(); Some(Ok((t.into(), ds)))
}
/// Các cặp đỉnh đối nhau.
fn doi(d: Dang) -> &'static [(usize, usize)] { match d { Dang::BatDien => &[(0, 1), (2, 5), (3, 4)], Dang::Vuong => &[(0, 3), (1, 2)], _ => &[] } }
/// Xếp phối tử vào các đỉnh, bỏ cách xếp trùng nhau khi xoay hay lật.
fn xep(d: Dang, v: &[(usize, usize)]) -> Vec<(String, Vec<usize>)> {
    let ds: Vec<usize> = { let mut v = v.to_vec(); v.sort_by_key(|q| std::cmp::Reverse(q.1)); v.iter().flat_map(|q| std::iter::repeat_n(q.0, q.1)).collect() }; let cap = doi(d); if cap.is_empty() { return vec![(String::new(), ds)]; }
    // hai cách xếp giống nhau khi có cùng các cặp phối tử đối nhau
    let ma = |a: &[usize]| { let mut m: Vec<(usize, usize)> = cap.iter().map(|c| (a[c.0].min(a[c.1]), a[c.0].max(a[c.1]))).collect(); m.sort(); m }; let mut ra: Vec<(Vec<(usize, usize)>, Vec<usize>)> = vec![];
    fn hv(a: &mut Vec<usize>, k: usize, f: &mut dyn FnMut(&[usize])) { if k == a.len() { return f(a); } let mut da = vec![]; for i in k..a.len() { if da.contains(&a[i]) { continue; } da.push(a[i]); a.swap(k, i); hv(a, k + 1, f); a.swap(k, i); } }
    hv(&mut ds.clone(), 0, &mut |a| { let m = ma(a); if !ra.iter().any(|q| q.0 == m) { ra.push((m, a.to_vec())); } });
    let mut n: Vec<usize> = v.iter().map(|q| q.1).collect(); n.sort(); let it = |k: usize| v.iter().find(|q| q.1 == k).map_or(0, |q| q.0); let mot: Vec<usize> = v.iter().filter(|q| q.1 == 1).map(|q| q.0).collect();
    let ten = |m: &[(usize, usize)]| -> &str {
        // hai phối tử cần xét nằm đối nhau là trans
        let xet = match (d, n.as_slice()) { (Dang::BatDien, [3, 3]) => return if m.iter().any(|q| q.0 == q.1) { "mer" } else { "fac" }, (Dang::BatDien, [2, 4]) | (Dang::Vuong, [2, 2]) | (Dang::Vuong, [1, 1, 2]) => (it(2), it(2)), (Dang::BatDien, [1, 1, 4]) => (mot[0].min(mot[1]), mot[0].max(mot[1])), _ => return "" };
        if m.contains(&xet) { "trans" } else { "cis" }
    };
    let mut o: Vec<(String, Vec<usize>)> = ra.into_iter().map(|(m, a)| (ten(&m).to_string(), a)).collect();
    o.sort_by(|a, b| a.0.cmp(&b.0)); if o.len() == 1 { o[0].0 = String::new(); }
    // phối tử ít hơn của dạng trans nằm trên trục đứng cho dễ thấy
    if d == Dang::BatDien { for (t, a) in &mut o { if t == "trans" && n == [2, 4] { let (p, q) = (it(2), it(4)); *a = vec![p, p, q, q, q, q]; } } } o
}

const CAO: f32 = 34.0;
/// Đỉnh quanh nguyên tử trung tâm và kiểu nét: 0 liền, 1 nêm đậm (ra trước), 2 nêm gạch (ra sau).
fn dinh(d: Dang) -> Vec<(P, u8)> { match d {
    Dang::Thang => vec![([-1.0, 0.0], 0), ([1.0, 0.0], 0)], Dang::Vuong => vec![([-0.95, 0.55], 1), ([0.95, 0.55], 1), ([-0.95, -0.55], 2), ([0.95, -0.55], 2)],
    Dang::TuDien => vec![([0.0, -1.0], 0), ([-0.94, 0.42], 0), ([0.38, 0.98], 1), ([0.98, 0.3], 2)], Dang::ThapDoi => vec![([0.0, -1.0], 0), ([0.0, 1.0], 0), ([1.0, 0.0], 0), ([-0.9, 0.5], 1), ([-0.9, -0.5], 2)],
    Dang::BatDien => vec![([0.0, -1.1], 0), ([0.0, 1.1], 0), ([-0.98, 0.5], 1), ([0.98, 0.5], 1), ([-0.98, -0.5], 2), ([0.98, -0.5], 2)],
} }
fn chu(t: &str) -> Vec<(char, f32, f32)> { t.chars().map(|c| if c.is_ascii_digit() { (c, 0.62, 0.22) } else { (c, 1.0, 0.0) }).collect() }
pub fn ve(p: &Phuc, pen: Pen) -> Result<Vec<Seg>, String> {
    let mut b = But::new(pen, true); let m = 0.85f32.min(CAO * 0.082 / pen.base); let viet_o = |b: &mut But, t: &[(char, f32, f32)], x: f32, y: f32| { for l in viet(t, CAO).0 { let l: Vec<P> = l.iter().map(|q| [q[0] + x, q[1] + y - CAO / 2.0]).collect(); b.chu_1(&l, m); } }; const L: f32 = 98.0;
    let kl = chu(&p.kl); let wk = viet(&kl, CAO).1; viet_o(&mut b, &kl, -wk / 2.0, 0.0);
    for ((u, kieu), &pt) in dinh(p.dang).into_iter().zip(&p.pt) {
        let l = u[0].hypot(u[1]); let e = [u[0] / l, u[1] / l]; let q = PT[pt]; let trai = u[0] < -0.5; let t = chu(if trai { q.2 } else { q.3 }); let w = viet(&t, CAO).1;
        // nguyên tử cho electron nằm sát đầu liên kết
        let cho = if trai { let n = t.len(); let k = (0..n).rev().find(|i| t[*i].0.is_uppercase()).unwrap_or(0); (viet(&t[..k], CAO).1 + w) / 2.0 } else { let k = if t.len() > 1 && t[1].0.is_lowercase() { 2 } else { 1 }; viet(&t[..k], CAO).1 / 2.0 };
        let tam = [u[0] * L, u[1] * L]; let khe = |nua: f32| (nua / e[0].abs().max(1e-3)).min((CAO / 2.0 + 7.0) / e[1].abs().max(1e-3)); let (r0, r1) = (khe(wk / 2.0 + 6.0), l * L - khe(if trai { w - cho } else { cho } + 8.0)); let (a, z) = ([e[0] * r0, e[1] * r0], [e[0] * r1, e[1] * r1]); let n = [-e[1], e[0]];
        match kieu { 0 => b.net(&[a, z], 1.0, 0), 1 => { let k = 6.5; for i in -3..=3 { let s = i as f32 / 3.0 * k; b.net(&[a, [z[0] + n[0] * s, z[1] + n[1] * s]], 0.7, 0); } b.net(&[[z[0] + n[0] * k, z[1] + n[1] * k], [z[0] - n[0] * k, z[1] - n[1] * k]], 0.7, 0); }
            _ => { let k = 7; for i in 0..k { let t = (i as f32 + 0.6) / k as f32; let c = [a[0] + (z[0] - a[0]) * t, a[1] + (z[1] - a[1]) * t]; let s = 1.5 + 6.0 * t; b.net(&[[c[0] + n[0] * s, c[1] + n[1] * s], [c[0] - n[0] * s, c[1] - n[1] * s]], 0.6, 0); } } }
        viet_o(&mut b, &t, tam[0] - cho, tam[1]);
    }
    let r = khung(&b.out); let (x0, x1, y0, y1) = (r.x0 - 18.0, r.x1 + 18.0, r.y0 - 12.0, r.y1 + 12.0); b.net(&[[x0 + 14.0, y0], [x0, y0], [x0, y1], [x0 + 14.0, y1]], 1.0, 0); b.net(&[[x1 - 14.0, y0], [x1, y0], [x1, y1], [x1 - 14.0, y1]], 1.0, 0);
    if p.dt != 0 { let n = p.dt.abs(); let t = format!("{}{}", if n > 1 { n.to_string() } else { String::new() }, if p.dt > 0 { '+' } else { '−' }); viet_o(&mut b, &t.chars().map(|c| (c, 0.75, 0.0)).collect::<Vec<_>>(), x1 + 8.0, y0 + 4.0); }
    let r = khung(&b.out); for g in &mut b.out { for q in [&mut g.a, &mut g.b] { q[0] -= r.x0; q[1] -= r.y0; } } Ok(b.out)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn d(s: &str) -> Phuc { doc(s).unwrap().unwrap() }
    #[test] fn dang_hinh_hoc_dung_sach() {
        for (s, g, o) in [("[Co(NH3)6]3+", Dang::BatDien, 3), ("[CoCl4]2-", Dang::TuDien, 2), ("[PtCl4]2-", Dang::Vuong, 2), ("[Zn(OH)4]2-", Dang::TuDien, 2), ("[Ag(NH3)2]+", Dang::Thang, 1), ("[Cu(H2O)6]2+", Dang::BatDien, 2), ("[Cu(NH3)4]2+", Dang::Vuong, 2), ("[Ni(CO)4]", Dang::TuDien, 0), ("[Fe(CO)5]", Dang::ThapDoi, 0), ("K4[Fe(CN)6]", Dang::BatDien, 2), ("K3[Fe(CN)6]", Dang::BatDien, 3), ("[Cu(NH3)4]SO4", Dang::Vuong, 2), ("[Co(NH3)6]Cl3", Dang::BatDien, 3), ("[Ag(NH3)2]OH", Dang::Thang, 1), ("Na[Al(OH)4]", Dang::TuDien, 3), ("[Cu(OH₂)₆]²⁺", Dang::BatDien, 2)] { let q = d(s); assert_eq!((q.dang, q.oxi), (g, o), "{s}"); }
    }
    #[test] fn dem_dong_phan() {
        for (s, n) in [("[CoCl2(NH3)4]+", 2), ("[PtCl2(NH3)2]", 2), ("[CoCl3(NH3)3]", 2), ("[CoCl(NH3)5]2+", 1), ("[ZnCl2(NH3)2]", 1), ("[PtBrCl(NH3)2]", 2), ("[PtBrCl(NH3)(H2O)]", 3), ("[CoBrCl(NH3)4]+", 2), ("[CoCl2(H2O)2(NH3)2]+", 5)] { assert_eq!(dong_phan(s).unwrap().unwrap().len(), n, "{s}"); }
        let v = dong_phan("[CoCl3(NH3)3]").unwrap().unwrap(); assert_eq!([v[0].0.as_str(), v[1].0.as_str()], ["fac", "mer"]); for (_, p) in &v { assert_eq!(p.pt.iter().filter(|q| PT[**q].0 == "Cl").count(), 3); }
    }
    #[test] fn bang_chon_dung_ten() { let pen = Pen { color: 0, base: 3.4, feel: crate::Feel { contrast: 0.6, direction: false, kind: 0 } }; for (s, t) in PHUC { let goc = s.split('#').next().unwrap(); let p = d(s); let ds = dong_phan(goc).unwrap().unwrap(); assert_eq!(ds.iter().find(|q| q.1 == p).unwrap().0, *t, "{s}"); assert!(!ve(&p, pen).unwrap().is_empty()); } }
    #[test] fn sai_thi_bao() { for s in ["[Cu(NH3)4]", "[Zn(NH3)4]+", "[Co(en)3]3+", "[Cu(NH3)4]xyz", "[Cu(NH3]2+", "[Cu(NH3)3]2+", "[Co(NH3)99]3+", "[Ag(NH3)2]2+"] { assert!(doc(s).unwrap().is_err(), "{s}"); } for s in ["", "[", "]", "][", "[]", "CC", "C4H10", "[NH4+]", "[O-]C", "é[Cu]"] { assert!(doc(s).is_none(), "{s}"); } }
}
