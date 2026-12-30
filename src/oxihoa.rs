//! Số oxi hóa, thăng bằng electron từng bước, và phương trình ion rút gọn.
//! Chỗ nào không suy ra chắc chắn thì báo lỗi, không đoán.
use crate::{geo::{Pen, P}, hinhmau::*, hoa::{can_bang, chat, dan, doc, du, ghi, he, rong, thuong, Chat, Pt, CAO}, Seg};

/// Phân số tối giản, để ghi được +8/3.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ps(pub i64, pub i64);
fn ucln(a: i64, b: i64) -> i64 { if b == 0 { a.abs().max(1) } else { ucln(b, a % b) } }
impl Ps {
    fn moi(a: i64, b: i64) -> Ps { let g = ucln(a, b) * b.signum(); Ps(a / g, b / g) }
    pub fn ghi(self) -> String { let s = if self.0 > 0 { "+" } else if self.0 < 0 { "−" } else { "" }; if self.1 == 1 { format!("{s}{}", self.0.abs()) } else { format!("{s}{}/{}", self.0.abs(), self.1) } }
    fn f(self) -> f64 { self.0 as f64 / self.1 as f64 }
}
/// Một lần xuất hiện của nguyên tố trong công thức: tên, số nguyên tử, vị trí chữ trong `Chat::chu`, số oxi hóa.
#[derive(Clone, Debug)]
pub struct Ng { pub ten: String, pub n: i64, pub o: usize, pub so: Ps }

const IA: [&str; 6] = ["Li", "Na", "K", "Rb", "Cs", "Fr"]; const IIA: [&str; 6] = ["Be", "Mg", "Ca", "Sr", "Ba", "Ra"]; const HAL: [&str; 4] = ["F", "Cl", "Br", "I"];
/// Phi kim và á kim; còn lại coi là kim loại.
fn kim_loai(s: &str) -> bool { !["H", "He", "B", "C", "N", "O", "F", "Ne", "Si", "P", "S", "Cl", "Ar", "Ge", "As", "Se", "Br", "Kr", "Te", "I", "Xe", "At", "Rn", "R", "X", "M", "A"].contains(&s) }
/// Gốc nhiều nguyên tử hay gặp, dài đứng trước.
const GOC: [(&str, i64); 33] = [("CH3COO", -1), ("HCOO", -1), ("C2O4", -2), ("Cr2O7", -2), ("S2O3", -2), ("S2O8", -2), ("H2PO4", -1), ("HPO4", -2), ("HCO3", -1), ("HSO4", -1), ("HSO3", -1), ("MnO4", -1), ("CrO4", -2), ("AlO2", -1), ("ZnO2", -2), ("CrO2", -1), ("ClO4", -1), ("ClO3", -1), ("ClO2", -1), ("BrO3", -1), ("IO3", -1), ("ClO", -1), ("BrO", -1), ("NO3", -1), ("NO2", -1), ("SO4", -2), ("SO3", -2), ("CO3", -2), ("SiO3", -2), ("PO4", -3), ("SCN", -1), ("CN", -1), ("OH", -1)];

/// Phần công thức không kèm điện tích.
fn than(c: &Chat) -> String { let mut t = c.thuan.clone(); if c.dien != 0 { t.pop(); if c.dien.abs() > 1 || t.ends_with('1') && t.contains("^1") { t.pop(); } t = t.trim_end_matches('^').to_string(); } t.replace('^', "") }
/// Liệt kê nguyên tử theo thứ tự viết.
fn liet_ke(c: &Chat) -> Option<Vec<Ng>> {
    if c.mo { return None; } let t: Vec<char> = than(c).chars().collect(); let mut o: Vec<Ng> = vec![]; let mut st: Vec<usize> = vec![]; let mut i = 0; let mut phan = 0; let mut nhan = 1; let so = |i: &mut usize| { let a = *i; while *i < t.len() && t[*i].is_ascii_digit() { *i += 1; } if a == *i { 1 } else { t[a..*i].iter().collect::<String>().parse().unwrap_or(1) } };
    let vi: Vec<usize> = c.chu.iter().enumerate().filter(|q| q.1 .0.is_ascii_uppercase()).map(|q| q.0).collect();
    while i < t.len() { let q = t[i]; if q.is_ascii_uppercase() { let mut s = q.to_string(); i += 1; if i < t.len() && t[i].is_ascii_lowercase() { s.push(t[i]); i += 1; } let n = so(&mut i); o.push(Ng { ten: s, n: n * nhan, o: *vi.get(o.len())?, so: Ps(0, 1) }); }
        else if q == '(' || q == '[' { st.push(o.len()); i += 1; } else if q == ')' || q == ']' { i += 1; let n = so(&mut i); let a = st.pop()?; for e in &mut o[a..] { e.n *= n; } } else if q == '.' { i += 1; nhan = so(&mut i); phan = o.len(); } else if matches!(q, '-' | '=' | '#') { i += 1; } else { return None; } }
    let _ = phan; Some(o)
}
/// Số oxi hóa của từng nguyên tử trong một chất.
pub fn so_oxh(c: &Chat) -> Result<Vec<Ng>, String> {
    let t = than(c); let loi = || format!("Chưa xác định được số oxi hóa trong {t}"); let mut v = liet_ke(c).ok_or_else(loi)?; if v.is_empty() { return Ok(v); }
    if t.contains('[') || ["CaOCl2", "CrO5", "NO2Cl", "H2S2O8", "K2S2O8", "Na2S2O8", "KO2", "NaBH4", "LiAlH4", "N2H4"].contains(&t.as_str()) && !["KO2", "N2H4"].contains(&t.as_str()) { return Err(loi()); }
    let q = |v: &mut Vec<Ng>, e: &str, s: i64| for n in v.iter_mut() { if n.ten == e { n.so = Ps(s, 1); } };
    match t.as_str() { "FeS2" => { q(&mut v, "Fe", 2); q(&mut v, "S", -1); return Ok(v); } "CuFeS2" => { q(&mut v, "Cu", 2); q(&mut v, "Fe", 2); q(&mut v, "S", -2); return Ok(v); } "HCN" => { q(&mut v, "H", 1); q(&mut v, "C", 2); q(&mut v, "N", -3); return Ok(v); } _ => {} }
    // muối ngậm nước
    if let Some((a, b)) = t.split_once('.') { if !b.ends_with("H2O") || c.dien != 0 { return Err(loi()); } let o = so_oxh(&chat(a)?)?; let k = o.len(); if k + 2 != v.len() { return Err(loi()); } for (x, y) in v.iter_mut().zip(&o) { x.so = y.so; } v[k].so = Ps(1, 1); v[k + 1].so = Ps(-2, 1); return Ok(v); }
    // muối: tách gốc cation, anion rồi tính riêng từng gốc
    if c.dien == 0 && !t.contains('.') { if let Some(i) = tach_muoi(&t) { if i.len() == 2 { let mut o = vec![]; for (g, d, _) in &i { let mut p = chat(&format!("{g}^{}{}", if d.abs() > 1 { d.abs().to_string() } else { String::new() }, if *d > 0 { '+' } else { '-' })).map_err(|_| loi())?; p.dien = *d; o.extend(so_oxh(&p)?); } if o.len() != v.len() { return Err(loi()); } for (a, b) in v.iter_mut().zip(&o) { if a.ten != b.ten { return Err(loi()); } a.so = b.so; } return Ok(v); } } }
    let mut loai: Vec<String> = v.iter().map(|n| n.ten.clone()).collect(); loai.sort(); loai.dedup(); let co = |e: &str| loai.iter().any(|q| q == e); let dem = |e: &str| v.iter().filter(|n| n.ten == e).map(|n| n.n).sum::<i64>();
    if loai.len() == 1 { let s = Ps::moi(c.dien, dem(&loai[0])); for n in &mut v { n.so = s; } return Ok(v); }
    let mut biet: std::collections::HashMap<String, i64> = Default::default(); let kl: Vec<&String> = loai.iter().filter(|e| kim_loai(e)).collect();
    for e in &loai { let e = e.as_str(); let s = if e == "F" { -1 } else if IA.contains(&e) { 1 } else if IIA.contains(&e) { 2 } else if e == "Al" { 3 } else if e == "Zn" { 2 } else if e == "Ag" { 1 } else { continue }; biet.insert(e.into(), s); }
    if co("H") { if co("B") || co("Si") && !co("O") { return Err(loi()); } biet.insert("H".into(), if loai.iter().all(|e| e == "H" || kim_loai(e)) { -1 } else { 1 }); }
    if co("O") && !co("F") { let chi_hk = loai.iter().all(|e| e == "O" || e == "H" || IA.contains(&e.as_str()) || IIA.contains(&e.as_str())); let duong: i64 = loai.iter().filter(|e| *e != "O").map(|e| biet.get(e).copied().unwrap_or(0) * dem(e)).sum::<i64>() - c.dien; if chi_hk { if duong != 2 * dem("O") && duong != dem("O") { let s = Ps::moi(-duong, dem("O")); for n in &mut v { n.so = if n.ten == "O" { s } else { Ps(biet[&n.ten], 1) }; } return if t == "KO2" { Ok(v) } else { Err(loi()) }; } biet.insert("O".into(), if duong == dem("O") { -1 } else { -2 }); } else { biet.insert("O".into(), -2); } }
    // còn hơn một nguyên tố chưa biết: phi kim âm điện nhất nhận số oxi hóa âm quen thuộc
    let mut chua: Vec<String> = loai.iter().filter(|e| !biet.contains_key(*e)).cloned().collect();
    if chua.len() > 1 { let en = ["Cl", "Br", "I", "N", "S", "P"]; if let Some(e) = en.iter().find(|e| chua.iter().any(|q| q == *e)) { if !co("O") || HAL.contains(e) && !co("H") || *e == "N" && co("C") && t == "CO(NH2)2" { let s = match *e { "S" => -2, "N" | "P" => -3, _ => -1 }; biet.insert(e.to_string(), s); chua.retain(|q| q != e); } } }
    let _ = kl; if chua.len() > 1 { return Err(loi()); } let tong: i64 = biet.iter().map(|(e, s)| s * dem(e)).sum();
    let an = chua.first().map(|e| Ps::moi(c.dien - tong, dem(e))); if an.is_none() && tong != c.dien { return Err(loi()); }
    // C hữu cơ lấy trung bình; nguyên tố khác mà ra ngoài khoảng cho phép thì là đọc sai
    if let (Some(s), Some(e)) = (an, chua.first()) { let max = match e.as_str() { "Cl" | "Br" | "I" | "Mn" => 7, "S" | "Cr" => 6, "N" | "P" | "As" => 5, "C" | "Si" | "Sn" | "Pb" => 4, "Os" | "Ru" | "Xe" => 8, "Fe" => 6, "O" => 2, _ => 7 }; let min = match e.as_str() { "C" | "Si" => -4, "N" | "P" | "As" => -3, "S" | "Se" | "Te" => -2, "Cl" | "Br" | "I" => -1, _ => 0 }; if s.f() > max as f64 || s.f() < min as f64 || kim_loai(e) && s.0 == 0 { return Err(loi()); } if s.1 != 1 && !(e == "C" || t == "Fe3O4" || t == "Pb3O4" || t == "Mn3O4" || t == "Co3O4" || co("C") && e != "C" || t == "Na2S4O6") { return Err(loi()); } }
    for n in &mut v { n.so = biet.get(&n.ten).map_or_else(|| an.unwrap(), |s| Ps(*s, 1)); } Ok(v)
}

/// Tách chất thành các ion: (công thức, điện tích, số ion). Chỉ nhận hợp chất ion, acid và base có gốc quen thuộc.
fn tach_muoi(t: &str) -> Option<Vec<(String, i64, i64)>> {
    let so = |s: &str| if s.is_empty() { Some(1) } else { s.parse::<i64>().ok() }; let (mut a, mut b) = (None, None);
    // anion ở cuối: (gốc)n hoặc gốc
    for (g, d) in GOC { if let Some(k) = t.rfind(&format!("({g})")) { let n = so(&t[k + g.len() + 2..])?; a = Some(t[..k].to_string()); b = Some((g.to_string(), d, n)); break; } if t.len() > g.len() && t.ends_with(g) { a = Some(t[..t.len() - g.len()].to_string()); b = Some((g.to_string(), d, 1)); break; } }
    // acetate viết kim loại phía sau: CH3COONa, (CH3COO)2Ca
    if b.is_none() || t.starts_with("(CH3COO)") || t.starts_with("(HCOO)") || t.starts_with("CH3COO") && t != "CH3COOH" { for g in ["CH3COO", "HCOO"] { if let Some(r) = t.strip_prefix(&format!("({g})")) { let k = r.find(|c: char| !c.is_ascii_digit())?; return Some(vec![(r[k..].to_string(), so(&r[..k])?, 1), (g.to_string(), -1, so(&r[..k])?)]).filter(|v| chi_kl(&v[0].0)); } if let Some(r) = t.strip_prefix(g) { if r == "NH4" || chi_kl(r) { return Some(vec![(r.to_string(), 1, 1), (g.to_string(), -1, 1)]); } } } }
    if b.is_none() { // halide, sulfide
        for e in ["Cl", "Br", "F", "I", "S"] { if let Some(k) = t.rfind(e) { let r = &t[k + e.len()..]; if r.chars().all(|c| c.is_ascii_digit()) && k > 0 { a = Some(t[..k].into()); b = Some((e.into(), if e == "S" { -2 } else { -1 }, so(r)?)); break; } } } }
    let (a, b) = (a?, b?); let am = -b.1 * b.2;
    let (ten, n) = if a == "NH4" { ("NH4".to_string(), 1) } else if let Some(r) = a.strip_prefix("(NH4)") { ("NH4".into(), so(r)?) } else { let k = a.find(|c: char| c.is_ascii_digit()).unwrap_or(a.len()); (a[..k].to_string(), so(&a[k..])?) };
    if !(ten == "NH4" || ten == "H" || chi_kl(&ten)) || am % n != 0 { return None; } let d = am / n; if (ten == "NH4" || ten == "H" || IA.contains(&ten.as_str()) || ten == "Ag") && d != 1 || IIA.contains(&ten.as_str()) && d != 2 || ten == "Al" && d != 3 || ten == "Zn" && d != 2 || d > 4 { return None; }
    Some(vec![(ten, d, n), b])
}
/// Đúng một kí hiệu kim loại.
fn chi_kl(s: &str) -> bool { crate::nguyento::tim(s).is_some() && kim_loai(s) }

/// Một quá trình: chất đầu, chất cuối, số electron. `mau` là các nguyên tử, `e` > 0 là nhường.
#[derive(Clone, Debug, PartialEq)]
pub struct Qt { pub trai: Vec<Mang>, pub phai: Vec<Mang>, pub e: i64, pub k: i64 }
/// Số lượng, nguyên tố, chỉ số dưới (đơn chất), số oxi hóa; `chat` có giá trị thì ghi nguyên công thức.
#[derive(Clone, Debug, PartialEq)]
pub struct Mang { pub n: i64, pub ten: String, pub duoi: i64, pub so: Option<Ps> }
pub struct Tb { pub p: Pt, pub he: Vec<i64>, pub tren: Vec<(usize, usize, String)>, pub khu: Vec<String>, pub oxh: Vec<String>, pub qt: Vec<Qt> }

fn nguyen(p: &Pt) -> Option<Vec<i64>> { let v: Vec<f64> = p.trai.iter().chain(&p.phai).map(he).collect::<Option<_>>()?; for m in 1..=12 { let w: Vec<f64> = v.iter().map(|x| x * m as f64).collect(); if w.iter().all(|x| (x - x.round()).abs() < 1e-6 && *x > 0.5) { let w: Vec<i64> = w.iter().map(|x| x.round() as i64).collect(); let g = w.iter().fold(0, |g, x| ucln(*x, g)); return Some(w.iter().map(|x| x / g).collect()); } } None }
/// Hệ số: theo người nhập nếu đã đúng; không thì tự cân bằng, tách riêng O trong peroxide khi cần.
fn he_so(p: &Pt, ox: &[Vec<Ng>]) -> Option<Vec<i64>> {
    if p.trai.iter().chain(&p.phai).any(|c| !c.he.is_empty()) && du(p) == Some(true) { return nguyen(p); } if let Some(v) = can_bang(p) { return Some(v); }
    let l = p.trai.len(); let co = |r: std::ops::Range<usize>, s: i64| ox[r].iter().flatten().any(|n| n.ten == "O" && n.so == Ps(s, 1)); if !(co(0..l, -1) && co(l..ox.len(), 0)) { return None; }
    let mut q = p.clone(); for (c, o) in q.trai.iter_mut().chain(q.phai.iter_mut()).zip(ox) { let n: i64 = o.iter().filter(|n| n.ten == "O" && n.so.0 != -2).map(|n| n.n).sum(); if n > 0 { for d in &mut c.dem { if d.0 == "O" { d.1 -= n; } } c.dem.push(("O*".into(), n)); } } can_bang(&q)
}
fn don_chat(c: &Chat) -> bool { c.dien == 0 && c.dem.len() == 1 }

pub fn thang_bang(p: &Pt) -> Result<Tb, String> {
    if p.phai.is_empty() { return Err("Nhập cả chất tham gia và sản phẩm, ví dụ: Cu + HNO3 -> Cu(NO3)2 + NO + H2O".into()); }
    let all: Vec<&Chat> = p.trai.iter().chain(&p.phai).collect(); let l = p.trai.len(); let ox: Vec<Vec<Ng>> = all.iter().map(|c| so_oxh(c)).collect::<Result<_, _>>()?;
    let hs = he_so(p, &ox).ok_or("Chưa cân bằng được. Kiểm tra lại công thức, hoặc nhập sẵn hệ số đúng")?;
    // số nguyên tử theo từng trạng thái, sau khi bỏ phần không đổi
    let mut el: Vec<&str> = vec![]; for n in ox.iter().flatten() { if !el.contains(&n.ten.as_str()) { el.push(&n.ten); } }
    struct Doi<'a> { e: &'a str, a: usize, b: usize, sa: Ps, sb: Ps, n: i64 } let mut doi: Vec<Doi> = vec![];
    for e in &el {
        let nhom = |r: std::ops::Range<usize>| { let mut v: Vec<(usize, Ps, i64)> = vec![]; for i in r { for n in ox[i].iter().filter(|n| n.ten == *e) { match v.iter_mut().find(|q| q.0 == i && q.1 == n.so) { Some(q) => q.2 += n.n * hs[i], None => v.push((i, n.so, n.n * hs[i])) } } } v };
        let (mut a, mut b) = (nhom(0..l), nhom(l..all.len())); for x in &mut a { for y in b.iter_mut().filter(|y| y.1 == x.1) { let m = x.2.min(y.2); x.2 -= m; y.2 -= m; } } a.retain(|q| q.2 > 0); b.retain(|q| q.2 > 0); if a.is_empty() { continue; }
        let kieu = |v: &[(usize, Ps, i64)]| { let mut s: Vec<Ps> = v.iter().map(|q| q.1).collect(); s.dedup(); s.len() }; if kieu(&a) > 1 && kieu(&b) > 1 { return Err(format!("{e} đổi số oxi hóa theo nhiều hướng, chưa tách được từng quá trình")); }
        // ghép lần lượt cho hết
        let (mut i, mut j) = (0, 0); while i < a.len() && j < b.len() { let m = a[i].2.min(b[j].2); match doi.iter_mut().find(|d| d.e == *e && d.sa == a[i].1 && d.sb == b[j].1) { Some(d) => d.n += m, None => doi.push(Doi { e, a: a[i].0, b: b[j].0, sa: a[i].1, sb: b[j].1, n: m }) } a[i].2 -= m; b[j].2 -= m; if a[i].2 == 0 { i += 1; } if b[j].2 == 0 { j += 1; } }
    }
    let tren_het = |loc: &dyn Fn(usize, &Ng) -> bool| -> Vec<(usize, usize, String)> { ox.iter().enumerate().flat_map(|(i, v)| v.iter().filter(move |n| loc(i, n)).map(move |n| (i, n.o, n.so.ghi()))).collect() };
    if doi.is_empty() { return Ok(Tb { tren: tren_het(&|_, _| true), p: p.clone(), he: hs, khu: vec![], oxh: vec![], qt: vec![] }); }
    let tren = tren_het(&|i, n| doi.iter().any(|d| d.e == n.ten && if i < l { d.sa == n.so } else { d.sb == n.so }));
    let mut ts: Vec<(Qt, i64, i64)> = vec![]; // quá trình, tử, mẫu của số lần
    let mut xong = vec![false; doi.len()];
    for i in 0..doi.len() { if xong[i] { continue; } let d = &doi[i]; let cung: Vec<usize> = (i..doi.len()).filter(|&j| !xong[j] && doi[j].a == d.a && !don_chat(all[d.a]) && (doi[j].sb.f() > doi[j].sa.f()) == (d.sb.f() > d.sa.f()) && !doi.iter().enumerate().any(|(k, q)| k != j && q.e == doi[j].e && (q.a == doi[j].a || q.sa == doi[j].sa || q.sb == doi[j].sb))).collect();
        // cả phân tử cùng bị oxi hóa hoặc bị khử, như FeS2
        if cung.len() > 1 && cung.iter().all(|&j| doi[j].n % hs[d.a] == 0) { let mut e = 0i64; let mut phai = vec![]; let mut ok = true; for &j in &cung { let q = &doi[j]; let n = q.n / hs[d.a]; let x = (q.sb.f() - q.sa.f()) * n as f64; ok &= (x - x.round()).abs() < 1e-6; e += x.round() as i64; phai.push(Mang { n, ten: q.e.into(), duoi: 1, so: Some(q.sb) }); } if ok { for &j in &cung { xong[j] = true; } ts.push((Qt { trai: vec![Mang { n: 1, ten: than(all[d.a]), duoi: 1, so: None }], phai, e, k: 0 }, hs[d.a], 1)); continue; } }
        xong[i] = true; let du = |i: usize| if don_chat(all[i]) { all[i].dem[0].1 } else { 1 }; let (mut ca, mut cb) = (du(d.a), du(d.b)); let mut g = ca / ucln(ca, cb) * cb; let phan = d.sa.1.max(d.sb.1); if g % phan != 0 { g *= phan; }
        // N2O, Cr2O7: viết theo hai nguyên tử như trong sách để hệ số nhân trùng hệ số của phương trình
        if g == 1 && d.n % 2 == 0 && [d.a, d.b].iter().any(|&i| matches!(than(all[i]).as_str(), "N2O") && d.e == "N" || d.e == "Cr" && than(all[i]).contains("Cr2O7")) { g = 2; }
        // tự oxi hóa - khử: số phân tử có thể lẻ, khi đó tính theo nguyên tử
        if doi.iter().any(|q| !std::ptr::eq(q, d) && q.e == d.e && (q.sa == d.sa && ca > 1 || q.sb == d.sb && cb > 1) && (q.n % g != 0 || d.n % g != 0)) || doi.iter().any(|q| q.e == d.e && q.n % g != 0) && doi.iter().filter(|q| q.e == d.e).count() > 1 { (ca, cb, g) = (1, 1, phan); }
        let e = ((d.sb.f() - d.sa.f()) * g as f64).round() as i64; ts.push((Qt { trai: vec![Mang { n: g / ca, ten: d.e.into(), duoi: ca, so: Some(d.sa) }], phai: vec![Mang { n: g / cb, ten: d.e.into(), duoi: cb, so: Some(d.sb) }], e, k: 0 }, d.n, g)); }
    let m = ts.iter().fold(1, |m, t| m / ucln(m, t.2) * t.2); for t in &mut ts { t.0.k = t.1 * m / t.2; } let g = ts.iter().fold(0, |g, t| ucln(t.0.k, g)); let mut qt: Vec<Qt> = ts.into_iter().map(|t| Qt { k: t.0.k / g, ..t.0 }).collect();
    if qt.iter().map(|q| q.e * q.k).sum::<i64>() != 0 { return Err("Số electron nhường và nhận chưa bằng nhau, kiểm tra lại sản phẩm".into()); } qt.sort_by_key(|q| q.e < 0);
    let ten = |tang: bool| { let mut v: Vec<usize> = vec![]; for (d, i) in doi.iter().flat_map(|d| (0..l).map(move |i| (d, i))) { if (d.sb.f() > d.sa.f()) == tang && !v.contains(&i) && ox[i].iter().any(|n| n.ten == d.e && n.so == d.sa) { v.push(i); } } v.sort(); v.into_iter().map(|i| than(all[i]) + &dien(all[i].dien)).collect::<Vec<_>>() };
    Ok(Tb { p: p.clone(), tren, khu: ten(true), oxh: ten(false), he: hs, qt })
}
fn dien(d: i64) -> String { if d == 0 { return String::new(); } format!("^{}{}", if d.abs() > 1 { d.abs().to_string() } else { String::new() }, if d > 0 { "+" } else { "-" }) }
fn dat_he(p: &mut Pt, h: &[i64]) { for (c, k) in p.trai.iter_mut().chain(p.phai.iter_mut()).zip(h) { c.he = if *k > 1 { k.to_string() } else { String::new() }; } }

type Chu = Vec<(char, f32, f32)>;
fn cong_thuc(s: &str) -> Chu { chat(s).map(|c| c.chu).unwrap_or_else(|_| thuong(s)) }
/// Các bước: sơ đồ có ghi số oxi hóa, chất khử và chất oxi hóa, hai quá trình kèm hệ số nhân, phương trình hoàn chỉnh.
pub fn viet_oxh(s: &str, at: P, pen: Pen) -> Result<(Vec<Vec<Seg>>, String), String> {
    let s = crate::chu::compose(s.trim()); let pen = Pen { base: pen.base.min(6.0), ..pen }; let p = doc(&s)?; if !s.contains('>') { // chỉ ghi số oxi hóa của các chất
        let mut tren = vec![]; for (i, c) in p.trai.iter().enumerate() { tren.extend(so_oxh(c)?.into_iter().map(|n| (i, n.o, n.so.ghi()))); } let mut b = But::new(pen, true); let mut x = at[0]; for (i, c) in p.trai.iter().enumerate() { let q = Pt { trai: vec![c.clone()], phai: vec![], hai_chieu: false, tren: String::new(), duoi: String::new() }; let t: Vec<_> = tren.iter().filter(|t| t.0 == i).map(|t| (0, t.1, t.2.clone())).collect(); for v in dan(&q, &[], &t, [x, at[1] + 34.0], pen) { x = khung(&v).x1 + 56.0; b.out.extend(v); } } return Ok((vec![b.out], String::new())); }
    let t = thang_bang(&p)?; let mut so_do = p.clone(); if !t.qt.is_empty() { dat_he(&mut so_do, &vec![1; t.he.len()]); } let mut y = at[1] + 34.0; let mut o = dan(&so_do, &[], &t.tren, [at[0], y], pen); if t.qt.is_empty() { return Ok((o, "Không có số oxi hóa nào thay đổi: không phải phản ứng oxi hóa - khử".into())); }
    y += 74.0; let mut b = But::new(pen, true); let mut x = at[0]; for (i, (ten, v)) in [("Chất khử: ", &t.khu), ("Chất oxi hóa: ", &t.oxh)].into_iter().enumerate() { if i > 0 { x += 60.0; } let mut c = thuong(ten); c.push((' ', 0.6, 0.0)); for (j, q) in v.iter().enumerate() { if j > 0 { c.extend(thuong(", ")); } c.extend(cong_thuc(q)); } x += ghi(&mut b, &c, x, y, 34.0); } o.push(b.out);
    // các quá trình thẳng cột, hệ số nhân sau vạch dọc
    y += 92.0; let nhan = |q: &Qt| if q.e > 0 { "Quá trình oxi hóa:" } else { "Quá trình khử:" }; let h = 36.0; let le = rong(&thuong("Quá trình oxi hóa:"), 30.0) + 28.0; let mut b = But::new(pen, true); let mut x1 = 0.0f32; let y0 = y; let mut truoc = 0;
    for q in &t.qt { let dau = if q.e > 0 { 1 } else { -1 }; if dau != truoc { ghi(&mut b, &thuong(nhan(q)), at[0], y + 5.0, 30.0); } truoc = dau; let mut x = at[0] + le;
        let mang = |b: &mut But, x: &mut f32, v: &[Mang]| for (j, m) in v.iter().enumerate() { if j > 0 { *x += 18.0; *x += ghi(b, &thuong("+"), *x, y, h) + 14.0; } if m.n > 1 { *x += ghi(b, &thuong(&m.n.to_string()), *x, y, h) + 2.0; } let k = cong_thuc(&m.ten); let w = rong(&k, h); if let Some(s) = m.so { let t = thuong(&s.ghi()); let l = rong(&t, 22.0); ghi(b, &t, *x + (w - l) / 2.0, y - 31.0, 22.0); } *x += ghi(b, &k, *x, y, h); if m.duoi > 1 { let t: Chu = m.duoi.to_string().chars().map(|c| (c, 0.62, 0.22)).collect(); *x += ghi(b, &t, *x, y, h); } };
        let cong_e = |b: &mut But, x: &mut f32| { *x += 18.0; let n = q.e.abs(); *x += ghi(b, &thuong("+"), *x, y, h) + 14.0; *x += ghi(b, &thuong(&format!("{}e", if n > 1 { n.to_string() } else { String::new() })), *x, y, h); };
        mang(&mut b, &mut x, &q.trai); if q.e < 0 { cong_e(&mut b, &mut x); } x += 16.0; let m = y + h * 0.56; b.net(&[[x, m], [x + 54.0, m]], 0.85, 0); for s in [-1.0, 1.0] { b.net(&[[x + 54.0, m], [x + 41.0, m + 7.0 * s]], 0.85, 0); } x += 72.0; mang(&mut b, &mut x, &q.phai); if q.e > 0 { cong_e(&mut b, &mut x); } x1 = x1.max(x); y += 80.0; }
    let xv = x1 + 26.0; b.net(&[[xv, y0 - 30.0], [xv, y - 80.0 + h + 8.0]], 0.8, 0); for (i, q) in t.qt.iter().enumerate() { ghi(&mut b, &thuong(&format!("× {}", q.k)), xv + 16.0, y0 + 80.0 * i as f32, h); } o.push(b.out);
    let mut xong = p; dat_he(&mut xong, &t.he); o.extend(dan(&xong, &[], &[], [at[0], y + 6.0], pen)); Ok((o, String::new()))
}

// ---- phương trình ion ----
const KHI: [&str; 9] = ["H2", "CO2", "SO2", "H2S", "NO", "NO2", "N2O", "N2", "O2"];
/// Muối, base có tan không. None: không có trong bảng nên không kết luận.
fn tan(cat: &str, d: i64, an: &str) -> Option<bool> {
    let ia = IA.contains(&cat) || cat == "NH4"; if an == "OH" { return Some(ia || ["Ba", "Sr", "Ca"].contains(&cat)); } if ia { return Some(true); }
    Some(match an { "NO3" | "CH3COO" | "HCOO" | "ClO3" | "ClO4" | "HCO3" | "HSO3" | "HSO4" | "H2PO4" | "MnO4" => true, "Cl" | "Br" | "I" => { if cat == "Hg" && an == "I" { return Some(false); } if an == "I" && cat == "Cu" { return Some(false); } !(cat == "Ag" || cat == "Pb" || cat == "Cu" && d == 1) } "SO4" => !["Ba", "Pb", "Sr", "Ca", "Ag"].contains(&cat), "SO3" | "CO3" | "PO4" | "HPO4" | "SiO3" => false, "S" => ["Ba", "Ca", "Sr"].contains(&cat), "CrO4" => { if ["Ba", "Pb", "Ag"].contains(&cat) { false } else { return None; } } _ => return None })
}
const MANH: [&str; 8] = ["HCl", "HBr", "HI", "HNO3", "H2SO4", "HClO4", "HClO3", "HMnO4"];
/// Các ion khi chất tan và điện li mạnh; rỗng: viết nguyên phân tử.
fn dien_li(c: &Chat) -> Result<Vec<(String, i64)>, String> {
    let t = than(c); if c.dien != 0 { return Ok(vec![(t + &dien(c.dien), 1)]); } let tt: String = c.chu.iter().filter(|q| q.1 == 0.62 && q.2 == 0.0).map(|q| q.0).collect(); if c.khi != ' ' || matches!(tt.as_str(), "(s)" | "(r)" | "(k)" | "(l)" | "(g)") { return Ok(vec![]); }
    if c.mo { return Err(format!("Không tách ion được vì {t} có chữ n, x")); } if t.contains('[') || t.contains('.') { return Err(format!("Chưa tách ion được cho {t}. Nhập thẳng các ion")); }
    let Some(v) = tach_muoi(&t) else { return Ok(vec![]) }; let ((cat, d, n), (an, da, m)) = (v[0].clone(), v[1].clone()); if cat == "H" { if !MANH.contains(&t.as_str()) { return Ok(vec![]); } } else { match tan(&cat, d, &an) { Some(true) => {} Some(false) => return Ok(vec![]), None => return Err(format!("Chưa có dữ liệu độ tan của {t}. Ghi (s) hoặc nhập thẳng các ion")) } }
    if an == "HSO4" { return Ok(vec![(cat + &dien(d), n), ("H^+".into(), m), ("SO4^2-".into(), m)]); } Ok(vec![(cat + &dien(d), n), (an + &dien(da), m)])
}
pub struct Ion { pub phan_tu: Pt, pub day_du: Pt, pub gon: Pt }
pub fn ion(p: &Pt) -> Result<Ion, String> {
    if p.phai.is_empty() { return Err("Nhập cả sản phẩm, ví dụ: BaCl2 + Na2SO4 -> BaSO4 + NaCl".into()); } let mut p = p.clone(); let hs = if p.trai.iter().chain(&p.phai).any(|c| !c.he.is_empty()) && du(&p) == Some(true) { nguyen(&p) } else { can_bang(&p) }.ok_or("Chưa cân bằng được, kiểm tra lại công thức")?; dat_he(&mut p, &hs);
    let co = |v: &[Chat], t: &str| v.iter().any(|c| than(c) == t); let kl = p.trai.iter().any(|c| don_chat(c)); if co(&p.trai, "H2SO4") && (co(&p.phai, "SO2") && kl || co(&p.phai, "S") && kl) { return Err("H2SO4 đặc: không viết phương trình ion rút gọn".into()); }
    let l = p.trai.len(); let tach: Vec<Vec<(String, i64)>> = p.trai.iter().chain(&p.phai).map(dien_li).collect::<Result<_, _>>()?; if tach[..l].iter().all(|v| v.is_empty()) { return Err("Không có chất tham gia nào tan và điện li mạnh".into()); }
    // thêm ↓ cho muối, base không tan mới sinh ra và ↑ cho chất khí
    let tan_het = |c: &Chat| tach_muoi(&than(c)).is_some_and(|v| v[0].0 != "H"); for (c, v) in p.phai.iter_mut().zip(&tach[l..]) { if c.khi == ' ' && c.dien == 0 { if KHI.contains(&than(c).as_str()) { c.khi = '↑'; } else if v.is_empty() && tan_het(c) { c.khi = '↓'; } } }
    // tổng số từng tiểu phân mỗi vế
    let gop = |a: usize, b: usize| { let mut o: Vec<(Chat, String, i64)> = vec![]; for i in a..b { let c = if i < l { &p.trai[i] } else { &p.phai[i - l] }; let v: Vec<(Chat, String, i64)> = if tach[i].is_empty() || c.dien != 0 { vec![(c.clone(), c.thuan.replace('^', ""), hs[i])] } else { tach[i].iter().map(|(t, n)| (chat(t).unwrap(), t.replace('^', ""), n * hs[i])).collect() }; for q in v { match o.iter_mut().find(|x| x.1 == q.1) { Some(x) => x.2 += q.2, None => o.push(q) } } } o };
    let (mut a, mut b) = (gop(0, l), gop(l, hs.len())); let dung = |a: &[(Chat, String, i64)], b: &[(Chat, String, i64)], g: i64| { let f = |v: &[(Chat, String, i64)]| v.iter().map(|q| Chat { he: if q.2 / g > 1 { (q.2 / g).to_string() } else { String::new() }, ..q.0.clone() }).collect(); Pt { trai: f(a), phai: f(b), hai_chieu: p.hai_chieu, tren: p.tren.clone(), duoi: p.duoi.clone() } }; let day_du = dung(&a, &b, 1);
    for x in &mut a { if let Some(y) = b.iter_mut().find(|y| y.1 == x.1) { let m = x.2.min(y.2); x.2 -= m; y.2 -= m; } } a.retain(|q| q.2 > 0); b.retain(|q| q.2 > 0); if a.is_empty() || b.is_empty() { return Err("Phản ứng không xảy ra: các ion không kết hợp với nhau".into()); }
    let g = a.iter().chain(&b).fold(0, |g, q| ucln(q.2, g)); let gon = dung(&a, &b, g); Ok(Ion { phan_tu: p, day_du, gon })
}
pub fn viet_ion(s: &str, at: P, pen: Pen) -> Result<(Vec<Vec<Seg>>, String), String> {
    let s = crate::chu::compose(s.trim()); let pen = Pen { base: pen.base.min(6.0), ..pen }; let r = ion(&doc(&s)?)?; let mut o = vec![]; let da_ion = r.phan_tu.trai.iter().any(|c| c.dien != 0); let mut y = at[1]; for (i, p) in [&r.phan_tu, &r.day_du, &r.gon].into_iter().enumerate() { if da_ion && i < 2 { continue; } let v = dan(p, &[], &[], [at[0], y], pen); y = v.iter().map(|q| khung(q).y1).fold(y + CAO, f32::max) + 36.0; o.extend(v); } Ok((o, String::new()))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn so(s: &str) -> String { so_oxh(&chat(s).unwrap()).map_or("?".into(), |v| v.iter().map(|n| format!("{}{}", n.ten, n.so.ghi())).collect::<Vec<_>>().join(" ")) }
    #[test] fn so_oxi_hoa() {
        for (s, k) in [("KMnO4", "K+1 Mn+7 O−2"), ("K2Cr2O7", "K+1 Cr+6 O−2"), ("H2SO4", "H+1 S+6 O−2"), ("HNO3", "H+1 N+5 O−2"), ("NH4NO3", "N−3 H+1 N+5 O−2"), ("Fe3O4", "Fe+8/3 O−2"), ("Fe2(SO4)3", "Fe+3 S+6 O−2"), ("FeSO4", "Fe+2 S+6 O−2"), ("FeS2", "Fe+2 S−1"), ("H2O2", "H+1 O−1"), ("Na2O2", "Na+1 O−1"), ("OF2", "O+2 F−1"), ("NaH", "Na+1 H−1"), ("CaH2", "Ca+2 H−1"), ("NH4+", "N−3 H+1"), ("SO42-", "S+6 O−2"), ("Cr2O72-", "Cr+6 O−2"), ("MnO4-", "Mn+7 O−2"), ("Fe3+", "Fe+3"), ("Cl2", "Cl0"), ("Cu(NO3)2", "Cu+2 N+5 O−2"), ("KClO3", "K+1 Cl+5 O−2"), ("CH4", "C−4 H+1"), ("C2H5OH", "C−2 H+1 O−2 H+1"), ("C6H12O6", "C0 H+1 O−2"), ("CO", "C+2 O−2"), ("Cu2S", "Cu+1 S−2"), ("NH3", "N−3 H+1"), ("N2O", "N+1 O−2"), ("PCl5", "P+5 Cl−1"), ("Na2S2O3", "Na+1 S+2 O−2"), ("CuFeS2", "Cu+2 Fe+2 S−2"), ("HClO", "H+1 Cl+1 O−2"), ("K2MnO4", "K+1 Mn+6 O−2"), ("Al2O3", "Al+3 O−2"), ("CuSO4.5H2O", "Cu+2 S+6 O−2 H+1 O−2"), ("NO3-", "N+5 O−2"), ("CO(NH2)2", "C+4 O−2 N−3 H+1"), ("(NH4)2Cr2O7", "N−3 H+1 Cr+6 O−2"), ("CH3COOH", "C0 H+1 C0 O−2 O−2 H+1"), ("AgNO3", "Ag+1 N+5 O−2"), ("CS2", "C+4 S−2"), ("HCN", "H+1 C+2 N−3"), ("Fe(OH)2", "Fe+2 O−2 H+1"), ("KSCN", "?"), ("SiH4", "?"), ("CaOCl2", "?"), ("C6H5NO2", "?")] { assert_eq!(so(s), k, "{s}"); }
    }
    fn tb(s: &str) -> (Vec<i64>, Vec<(i64, i64)>) { let t = thang_bang(&doc(s).unwrap()).unwrap_or_else(|e| panic!("{s}: {e}")); (t.he, t.qt.iter().map(|q| (q.e, q.k)).collect()) }
    #[test] fn thang_bang_electron() {
        assert_eq!(tb("Mg + HNO3 -> Mg(NO3)2 + NO + H2O"), (vec![3, 8, 3, 2, 4], vec![(2, 3), (-3, 2)])); assert_eq!(tb("KMnO4 + HCl -> KCl + MnCl2 + Cl2 + H2O"), (vec![2, 16, 2, 2, 5, 8], vec![(2, 5), (-5, 2)]));
        assert_eq!(tb("FeS2 + O2 -> Fe2O3 + SO2"), (vec![4, 11, 2, 8], vec![(11, 4), (-4, 11)])); assert_eq!(tb("Al + O2 -> Al2O3"), (vec![4, 3, 2], vec![(3, 4), (-4, 3)])); assert_eq!(tb("Cl2 + KOH -> KCl + KClO3 + H2O"), (vec![3, 6, 5, 1, 3], vec![(5, 1), (-1, 5)])); assert_eq!(tb("Cl2 + NaOH -> NaCl + NaClO + H2O").1, [(1, 1), (-1, 1)]);
        assert_eq!(tb("Fe2O3 + CO -> Fe + CO2"), (vec![1, 3, 2, 3], vec![(2, 3), (-3, 2)])); assert_eq!(tb("KMnO4 + H2O2 + H2SO4 -> K2SO4 + MnSO4 + O2 + H2O"), (vec![2, 5, 3, 1, 2, 5, 8], vec![(2, 5), (-5, 2)])); assert_eq!(tb("MnO4- + Fe2+ + H+ -> Mn2+ + Fe3+ + H2O").1, [(1, 5), (-5, 1)]);
        assert_eq!(tb("KClO3 -> KCl + O2"), (vec![2, 2, 3], vec![(4, 3), (-6, 2)])); assert_eq!(tb("H2S + SO2 -> S + H2O").1, [(2, 2), (-4, 1)]); assert_eq!(tb("Fe3O4 + HNO3 -> Fe(NO3)3 + NO + H2O"), (vec![3, 28, 9, 1, 14], vec![(1, 3), (-3, 1)])); assert_eq!(tb("NH4NO3 -> N2O + H2O").1, [(4, 1), (-4, 1)]); assert_eq!(tb("K2Cr2O7 + FeSO4 + H2SO4 -> K2SO4 + Cr2(SO4)3 + Fe2(SO4)3 + H2O"), (vec![1, 6, 7, 1, 1, 3, 7], vec![(1, 6), (-6, 1)]));
        assert_eq!(tb("Cu + H2SO4 -> CuSO4 + SO2 + H2O").1, [(2, 1), (-2, 1)]); assert_eq!(tb("NH3 + O2 -> NO + H2O"), (vec![4, 5, 4, 6], vec![(5, 4), (-4, 5)])); assert_eq!(tb("N2 + H2 -> NH3"), (vec![1, 3, 2], vec![(2, 3), (-6, 1)])); assert_eq!(tb("8Al + 30HNO3 -> 8Al(NO3)3 + 3N2O + 15H2O").1, [(3, 8), (-8, 3)]); assert_eq!(tb("C2H4 + KMnO4 + H2O -> C2H4(OH)2 + MnO2 + KOH").0, [3, 2, 4, 3, 2, 2]);
        let t = thang_bang(&doc("KMnO4 + HCl -> KCl + MnCl2 + Cl2 + H2O").unwrap()).unwrap(); assert_eq!((t.khu, t.oxh), (vec!["HCl".to_string()], vec!["KMnO4".to_string()])); assert!(thang_bang(&doc("HCl + NaOH -> NaCl + H2O").unwrap()).unwrap().qt.is_empty()); assert!(thang_bang(&doc("Fe -> Cu").unwrap()).is_err());
    }
    fn gon(s: &str) -> String { match ion(&doc(s).unwrap()) { Err(e) => e, Ok(r) => { assert_eq!(du(&r.day_du), Some(true), "{s}"); assert_eq!(du(&r.gon), Some(true), "{s}"); let f = |v: &[Chat]| v.iter().map(|c| format!("{}{}{}", c.he, c.thuan.replace('^', ""), if c.khi == ' ' { String::new() } else { c.khi.to_string() })).collect::<Vec<_>>().join(" + "); format!("{} -> {}", f(&r.gon.trai), f(&r.gon.phai)) } } }
    #[test] fn ion_rut_gon() {
        for (s, k) in [("BaCl2 + Na2SO4 -> BaSO4 + NaCl", "Ba2+ + SO42- -> BaSO4↓"), ("HCl + NaOH -> NaCl + H2O", "H+ + OH- -> H2O"), ("CaCO3 + HCl -> CaCl2 + CO2 + H2O", "CaCO3 + 2H+ -> Ca2+ + CO2↑ + H2O"), ("Na2CO3 + HCl -> NaCl + CO2 + H2O", "CO32- + 2H+ -> CO2↑ + H2O"), ("Fe + HCl -> FeCl2 + H2", "Fe + 2H+ -> Fe2+ + H2↑"), ("FeCl3 + NaOH -> Fe(OH)3 + NaCl", "Fe3+ + 3OH- -> Fe(OH)3↓"), ("Fe + CuSO4 -> FeSO4 + Cu", "Fe + Cu2+ -> Fe2+ + Cu"), ("AgNO3 + NaCl -> AgCl + NaNO3", "Ag+ + Cl- -> AgCl↓"), ("CH3COONa + HCl -> CH3COOH + NaCl", "CH3COO- + H+ -> CH3COOH"), ("CH3COOH + NaOH -> CH3COONa + H2O", "CH3COOH + OH- -> CH3COO- + H2O"), ("NH4Cl + NaOH -> NH3 + H2O + NaCl", "NH4+ + OH- -> NH3 + H2O"), ("Cu + HNO3 -> Cu(NO3)2 + NO + H2O", "3Cu + 8H+ + 2NO3- -> 3Cu2+ + 2NO↑ + 4H2O"), ("Ba(OH)2 + H2SO4 -> BaSO4 + H2O", "Ba2+ + 2OH- + 2H+ + SO42- -> BaSO4↓ + 2H2O"), ("NaHCO3 + NaOH -> Na2CO3 + H2O", "HCO3- + OH- -> CO32- + H2O"), ("FeS + HCl -> FeCl2 + H2S", "FeS + 2H+ -> Fe2+ + H2S↑"), ("Cu(OH)2 + H2SO4 -> CuSO4 + H2O", "Cu(OH)2 + 2H+ -> Cu2+ + 2H2O"), ("Cu + FeCl3 -> CuCl2 + FeCl2", "Cu + 2Fe3+ -> Cu2+ + 2Fe2+"), ("NaHSO4 + NaOH -> Na2SO4 + H2O", "H+ + OH- -> H2O"), ("Al(OH)3 + NaOH -> NaAlO2 + H2O", "Al(OH)3 + OH- -> AlO2- + 2H2O"), ("CuO + HCl -> CuCl2 + H2O", "CuO + 2H+ -> Cu2+ + H2O"), ("Cl2 + NaBr -> NaCl + Br2", "Cl2 + 2Br- -> 2Cl- + Br2"), ("KMnO4 + FeSO4 + H2SO4 -> K2SO4 + MnSO4 + Fe2(SO4)3 + H2O", "MnO4- + 5Fe2+ + 8H+ -> Mn2+ + 5Fe3+ + 4H2O")] { assert_eq!(gon(s), k, "{s}"); }
        assert!(gon("NaCl + KNO3 -> NaNO3 + KCl").starts_with("Phản ứng không xảy ra")); assert!(gon("Cu + H2SO4 -> CuSO4 + SO2 + H2O").contains("đặc")); assert!(gon("H2 + O2 -> H2O").contains("Không có")); assert!(gon("Na[Al(OH)4] + CO2 -> Al(OH)3 + NaHCO3").contains("Chưa tách"));
    }
    #[test] fn nhap_gi_cung_khong_hong() { let pen = Pen { color: 0, base: 3.4, feel: crate::Feel { contrast: 0.0, direction: false, kind: 0 } }; for s in ["", "->", "Fe", "KMnO4 + HCl", "Fe2+ ->", "e", "2e", "Fe ->[t0] Fe", "(((", "x", "CnH2n+2 + O2 -> CO2 + H2O", "Fe3+ + e -> Fe2+", "O2-", "Fe^3+", "H99999999999 -> H", "NaCl(s)", "Xe + F2 -> XeF4"] { let _ = viet_oxh(s, [0.0; 2], pen); let _ = viet_ion(s, [0.0; 2], pen); } }
}
