//! Phương trình hóa học gõ nhanh: chỉ số, điện tích, mũi tên, dấu khí và kết tủa tự đúng; tự cân bằng;
//! số mol nằm thẳng cột dưới từng chất. Thêm cấu hình electron và khối lượng mol.
use crate::{geo::{Pen, P}, hinhmau::*, Seg};

/// Nguyên tố theo số hiệu, kèm nguyên tử khối làm tròn như dùng trong đề phổ thông.
pub const NT: [(&str, f32); 54] = [("H", 1.0), ("He", 4.0), ("Li", 7.0), ("Be", 9.0), ("B", 11.0), ("C", 12.0), ("N", 14.0), ("O", 16.0), ("F", 19.0), ("Ne", 20.0), ("Na", 23.0), ("Mg", 24.0), ("Al", 27.0), ("Si", 28.0), ("P", 31.0), ("S", 32.0), ("Cl", 35.5), ("Ar", 40.0),
    ("K", 39.0), ("Ca", 40.0), ("Sc", 45.0), ("Ti", 48.0), ("V", 51.0), ("Cr", 52.0), ("Mn", 55.0), ("Fe", 56.0), ("Co", 59.0), ("Ni", 59.0), ("Cu", 64.0), ("Zn", 65.0), ("Ga", 70.0), ("Ge", 73.0), ("As", 75.0), ("Se", 79.0), ("Br", 80.0), ("Kr", 84.0),
    ("Rb", 85.5), ("Sr", 88.0), ("Y", 89.0), ("Zr", 91.0), ("Nb", 93.0), ("Mo", 96.0), ("Tc", 98.0), ("Ru", 101.0), ("Rh", 103.0), ("Pd", 106.0), ("Ag", 108.0), ("Cd", 112.0), ("In", 115.0), ("Sn", 119.0), ("Sb", 122.0), ("Te", 128.0), ("I", 127.0), ("Xe", 131.0)];
const NANG: [(&str, f32); 8] = [("Cs", 133.0), ("Ba", 137.0), ("W", 184.0), ("Pt", 195.0), ("Au", 197.0), ("Hg", 201.0), ("Pb", 207.0), ("Bi", 209.0)];
fn khoi(s: &str) -> Option<f32> { NT.iter().chain(NANG.iter()).find(|n| n.0 == s).map(|n| n.1) }

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Chat { pub he: String, /// phần chữ sau hệ số, kèm cỡ và độ hạ
    pub chu: Vec<(char, f32, f32)>, pub thuan: String, pub dem: Vec<(String, i64)>, pub dien: i64, pub khi: char, /// có chữ như n, x: không đếm được
    pub mo: bool }
#[derive(Clone, Debug, PartialEq)]
pub struct Pt { pub trai: Vec<Chat>, pub phai: Vec<Chat>, pub hai_chieu: bool, pub tren: String, pub duoi: String }
const DUOI: (f32, f32) = (0.62, 0.22); const MU: (f32, f32) = (0.6, -0.5);

/// Đọc một chất: `2Al2(SO4)3`, `Fe3+`, `SO42-`, `CuSO4.5H2O`, `CH3-CH=CH2`, `CnH2n+2`, đuôi `^` là khí, `v` là kết tủa.
pub fn chat(s: &str) -> Result<Chat, String> {
    let mut s = s.trim().to_string(); let loi = |m: &str| Err(format!("Chưa đọc được \"{m}\"")); let goc = s.clone(); let mut o = Chat { khi: ' ', ..Default::default() };
    for (e, k) in [("^", '↑'), ("↑", '↑'), ("↓", '↓'), ("v", '↓')] { if s.len() > e.len() && s.ends_with(e) { s.truncate(s.len() - e.len()); s = s.trim_end().to_string(); o.khi = k; break; } }
    let c: Vec<char> = s.chars().collect(); let mut i = 0; if c.is_empty() { return loi(&goc); }
    if c == ['e'] || (c.len() > 1 && c[c.len() - 2] == 'e' && matches!(c[c.len() - 1], '-') && c[..c.len() - 2].iter().all(|q| q.is_ascii_digit() || *q == 'n')) { o.he = c.iter().take_while(|q| **q != 'e').collect(); o.chu = vec![('e', 1.0, 0.0)]; o.thuan = "e".into(); o.dien = -1; return Ok(o); }
    while i < c.len() && (c[i].is_ascii_digit() || matches!(c[i], '/' | ',') || (c[i].is_ascii_lowercase() && "nxyabkmz".contains(c[i]))) { o.he.push(c[i]); i += 1; } while i < c.len() && c[i] == ' ' { i += 1; }
    if i >= c.len() { return loi(&goc); }
    // tách phần điện tích ở cuối
    let mut end = c.len(); let mut dt: Vec<char> = vec![]; let chi_mot = |c: &[char]| c.iter().filter(|q| q.is_ascii_uppercase()).count() == 1 && !c.contains(&'(');
    if let Some(k) = c.iter().position(|q| *q == '^') { dt = c[k + 1..].to_vec(); end = k; }
    else if matches!(c[end - 1], '+' | '-' | '−') && end - 1 > i { let sg = c[end - 1]; let mut k = end - 1; while k > i && c[k - 1].is_ascii_digit() { k -= 1; } let n = end - 1 - k; end -= 1; if n > 0 && (chi_mot(&c[i..k]) && n == 1 || n > 1) { end -= 1; dt.push(c[end]); } dt.push(sg); }
    if !dt.is_empty() { let n: String = dt.iter().filter(|q| q.is_ascii_digit()).collect(); let v = n.parse::<i64>().unwrap_or(1); if dt.contains(&'+') { o.dien = v; } else if dt.iter().any(|q| matches!(q, '-' | '−')) { o.dien = -v; } else { return loi(&goc); } }
    let mut st: Vec<Vec<(String, i64)>> = vec![vec![]]; let mut nhan = 1i64; let mut dau_nhom = 0usize; // hệ số sau dấu chấm nhân cho cả phần ngậm nước
    let lay = |i: &mut usize| -> (Vec<char>, Option<i64>) { let a = *i; let mut j = a; while j < end && c[j].is_ascii_digit() { j += 1; } if j < end && "nxymz".contains(c[j]) { j += 1; if c[j - 1] == 'n' && j + 1 < end && matches!(c[j], '+' | '-') && c[j + 1].is_ascii_digit() { j += 2; } *i = j; return (c[a..j].to_vec(), None); } *i = j; let n = if j == a { Some(1) } else { c[a..j].iter().collect::<String>().parse().ok() }; (c[a..j].to_vec(), n) };
    while i < end {
        let q = c[i]; let mut so = |i: &mut usize, o: &mut Chat| -> i64 { let (t, n) = lay(i); for q in &t { o.chu.push((if *q == '-' { '−' } else { *q }, DUOI.0, DUOI.1)); o.thuan.push(*q); } n.unwrap_or_else(|| { o.mo = true; 1 }) };
        if q.is_ascii_uppercase() {
            let hai: String = c[i..(i + 2).min(end)].iter().collect(); let mot = q.to_string(); let ten = if hai.chars().count() == 2 && khoi(&hai).is_some() { hai } else if khoi(&mot).is_some() || q == 'R' || q == 'X' || q == 'M' || q == 'A' { mot } else { return loi(&goc) };
            if khoi(&ten).is_none() { o.mo = true; } i += ten.chars().count(); for q in ten.chars() { o.chu.push((q, 1.0, 0.0)); o.thuan.push(q); } let n = so(&mut i, &mut o); st.last_mut().unwrap().push((ten, n * nhan)); continue;
        }
        match q {
            '(' | '[' => { // trạng thái như (dd), (k), (aq)
                let j = c[i..end].iter().position(|q| *q == ')').map_or(end, |k| i + k); if j < end && j > i + 1 && c[i + 1..j].iter().all(|q| q.is_ascii_lowercase()) && !c[i + 1..j].contains(&'n') { for q in &c[i..=j] { o.chu.push((*q, 0.62, 0.0)); } i = j + 1; continue; }
                o.chu.push((q, 1.0, 0.0)); o.thuan.push(q); st.push(vec![]); i += 1; }
            ')' | ']' => { if st.len() < 2 { return loi(&goc); } o.chu.push((q, 1.0, 0.0)); o.thuan.push(q); i += 1; let n = so(&mut i, &mut o); let v = st.pop().unwrap(); for (e, k) in v { st.last_mut().unwrap().push((e, k * n)); } }
            '.' | '*' | '·' | '⋅' => { let _ = dau_nhom; dau_nhom = st[0].len(); o.chu.push(('⋅', 1.0, 0.0)); o.thuan.push('.'); i += 1; let (t, n) = lay(&mut i); for q in &t { o.chu.push((*q, 1.0, 0.0)); o.thuan.push(*q); } nhan = n.unwrap_or(1); if n.is_none() { o.mo = true; } }
            '-' | '−' | '–' => { o.chu.extend([(' ', 0.35, 0.0), ('−', 0.8, -0.05), (' ', 0.35, 0.0)]); o.thuan.push('-'); i += 1; } '=' => { o.chu.extend([(' ', 0.35, 0.0), ('=', 0.8, -0.05), (' ', 0.35, 0.0)]); o.thuan.push('='); i += 1; } '#' | '≡' => { o.chu.extend([(' ', 0.35, 0.0), ('≡', 0.8, -0.05), (' ', 0.35, 0.0)]); o.thuan.push('#'); i += 1; } ' ' => i += 1,
            _ => return loi(&goc),
        }
    }
    if st.len() != 1 { return loi(&goc); }
    for (e, k) in st.pop().unwrap() { match o.dem.iter_mut().find(|d| d.0 == e) { Some(d) => d.1 += k, None => o.dem.push((e, k)) } }
    if !dt.is_empty() { let t: Vec<char> = dt.iter().map(|q| if *q == '-' { '−' } else { *q }).collect(); for q in &t { o.chu.push((*q, MU.0, MU.1)); } o.thuan.extend(dt.iter()); }
    Ok(o)
}
/// Tách các chất ở dấu cộng: có khoảng trắng hai bên, hoặc đứng ngay trước chữ hoa, số, ngoặc.
fn tach(s: &str) -> Vec<String> {
    let c: Vec<char> = s.chars().collect(); let mut o = vec![String::new()];
    for i in 0..c.len() { if c[i] == '+' { let sau = c.get(i + 1).copied().unwrap_or(' '); let truoc = if i > 0 { c[i - 1] } else { ' ' };
        // CnH2n+2, CnH2n+1OH: cộng nằm trong chỉ số
        let trong = truoc == 'n' && i > 1 && c[i - 2].is_ascii_digit() && sau.is_ascii_digit(); let dien = truoc != ' ' && (sau == ' ' && c[i + 1..].iter().find(|q| **q != ' ').is_none_or(|q| *q == '+') || i + 1 == c.len() || matches!(sau, '+' | '^' | '(')&& sau != '(' );
        if !trong && !dien { o.push(String::new()); continue; } } o.last_mut().unwrap().push(c[i]); }
    o.into_iter().map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect()
}
pub fn doc(s: &str) -> Result<Pt, String> {
    let s = s.replace('→', "->").replace('⇌', "<=>").replace("<->", "<=>").replace("-->", "->").replace("=>", "->").replace("<->", "<=>"); let s = s.replace(" = ", " -> ");
    let (a, b, hai) = if let Some((a, b)) = s.split_once("<=>").or_else(|| s.split_once("<-> ")).or_else(|| s.split_once("<->")) { (a, b, true) } else if let Some((a, b)) = s.split_once("->") { (a, b, false) } else { (s.as_str(), "", false) };
    let mut b = b.trim().to_string(); let mut dk = vec![]; while b.starts_with('[') && dk.len() < 2 && s.contains('>') { let Some(k) = b.find(']') else { break }; dk.push(nhiet(&b[1..k])); b = b[k + 1..].trim().to_string(); }
    let f = |s: &str| tach(s).iter().map(|c| chat(c)).collect::<Result<Vec<_>, _>>(); let (trai, phai) = (f(a)?, f(&b)?); if trai.is_empty() { return Err("Gõ chất tham gia trước mũi tên".into()); }
    if s.contains('>') && phai.is_empty() { return Err("Chưa có chất sau mũi tên".into()); }
    Ok(Pt { trai, phai, hai_chieu: hai, tren: dk.first().cloned().unwrap_or_default(), duoi: dk.get(1).cloned().unwrap_or_default() })
}
/// Điều kiện: `t0`, `to` thành t°.
fn nhiet(s: &str) -> String { let s = s.trim(); s.split(',').map(|w| match w.trim() { "t" | "to" | "t0" | "tO" => "t°".to_string(), q => q.to_string() }).collect::<Vec<_>>().join(", ") }

fn ucln(a: i128, b: i128) -> i128 { if b == 0 { a.abs().max(1) } else { ucln(b, a % b) } }
/// Hệ số nguyên tối giản; None khi không cân bằng được hoặc có nhiều cách.
pub fn can_bang(p: &Pt) -> Option<Vec<i64>> {
    let all: Vec<&Chat> = p.trai.iter().chain(&p.phai).collect(); let n = all.len(); if p.phai.is_empty() || n > 14 || all.iter().any(|c| c.mo) { return None; }
    let mut el: Vec<&str> = all.iter().flat_map(|c| c.dem.iter().map(|d| d.0.as_str())).collect(); el.sort_unstable(); el.dedup();
    let sg = |j: usize| if j < p.trai.len() { 1i128 } else { -1 }; let mut m: Vec<Vec<i128>> = el.iter().map(|e| (0..n).map(|j| sg(j) * all[j].dem.iter().filter(|d| d.0 == *e).map(|d| d.1 as i128).sum::<i128>()).collect()).collect(); m.push((0..n).map(|j| sg(j) * all[j].dien as i128).collect());
    let mut r = 0; let mut piv = vec![];
    for j in 0..n { let Some(k) = (r..m.len()).find(|&k| m[k][j] != 0) else { continue }; m.swap(r, k); let pr = m[r].clone(); for (i, row) in m.iter_mut().enumerate() { if i != r && row[j] != 0 { let (a, b) = (pr[j], row[j]); for (x, y) in row.iter_mut().zip(&pr) { *x = x.checked_mul(a)?.checked_sub(y.checked_mul(b)?)?; } let g = row.iter().fold(0, |g, x| if *x == 0 { g } else { ucln(*x, g) }).max(1); for x in row.iter_mut() { *x /= g; } } } piv.push(j); r += 1; if r == m.len() { break; } }
    if piv.len() + 1 != n { return None; } let tu = (0..n).find(|j| !piv.contains(j))?;
    let mut l = 1i128; for (i, &j) in piv.iter().enumerate() { let g = ucln(m[i][j], m[i][tu]); let d = (m[i][j] / g).abs(); l = l / ucln(l, d) * d; }
    let mut v = vec![0i128; n]; v[tu] = l; for (i, &j) in piv.iter().enumerate() { v[j] = -m[i][tu] * l / m[i][j]; } if v.iter().any(|x| *x <= 0 || *x > 9999) { return None; } let g = v.iter().fold(0, |g, x| ucln(*x, g)); Some(v.iter().map(|x| (x / g) as i64).collect())
}
fn he(c: &Chat) -> Option<f64> { if c.he.is_empty() { return Some(1.0); } if let Some((a, b)) = c.he.split_once('/') { return Some(a.parse::<f64>().ok()? / b.parse::<f64>().ok()?); } c.he.replace(',', ".").parse().ok() }
/// Đã cân bằng với hệ số đang ghi chưa. None: không kiểm được.
pub fn du(p: &Pt) -> Option<bool> {
    let mut t: std::collections::HashMap<&str, f64> = Default::default(); let mut q = 0.0; if p.phai.is_empty() { return None; }
    for (v, s) in [(&p.trai, 1.0), (&p.phai, -1.0)] { for c in v { if c.mo { return None; } let h = he(c)? * s; for (e, k) in &c.dem { *t.entry(e).or_default() += h * *k as f64; } q += h * c.dien as f64; } }
    Some(t.values().all(|v| v.abs() < 1e-6) && q.abs() < 1e-6)
}

/// Số mol: số nhân với một chữ như x, a, hoặc chỉ là số.
#[derive(Clone, Debug, PartialEq)]
struct Mol(f64, String);
fn mol(s: &str) -> Option<Mol> { let k = s.find(|c: char| c.is_alphabetic()).unwrap_or(s.len()); let (a, b) = s.split_at(k); if b.chars().any(|c| !c.is_alphanumeric()) { return None; } let v = if a.is_empty() { 1.0 } else if let Some((p, q)) = a.split_once('/') { p.parse::<f64>().ok()? / q.parse::<f64>().ok().filter(|q| *q != 0.0)? } else { a.replace(',', ".").parse().ok()? }; Some(Mol(v, b.to_string())) }
fn so(v: f64) -> String { if v == 0.0 { return "0".into(); } let d = (3 - v.abs().log10().floor() as i32).clamp(0, 8) as usize; let t = format!("{v:.d$}"); let t = if t.contains('.') { t.trim_end_matches('0').trim_end_matches('.').to_string() } else { t }; t.replace('.', ",") }
impl Mol { fn ghi(&self) -> String { if self.1.is_empty() { return so(self.0); } let v = self.0; for q in 1..=12 { let p = v * q as f64; if (p - p.round()).abs() < 1e-6 { let p = p.round() as i64; let t = if p == 1 { self.1.clone() } else { format!("{p}{}", self.1) }; return if q == 1 { t } else if matches!(q, 2 | 4 | 5 | 10) && p != 1 { format!("{}{}", so(v), self.1) } else { format!("{t}/{q}") }; } } format!("{}{}", so(v), self.1) } }

/// Các hàng số mol: (nhãn, ô theo từng chất).
pub fn hang(p: &Pt, s: &str) -> Result<Vec<(String, Vec<String>)>, String> {
    let all: Vec<&Chat> = p.trai.iter().chain(&p.phai).collect(); let n = all.len(); let l = p.trai.len(); let h: Vec<f64> = all.iter().map(|c| he(c)).collect::<Option<_>>().ok_or("Hệ số có chữ nên chưa tính được số mol")?; let t: Vec<&str> = s.split_whitespace().filter(|q| *q != "mol").collect(); if t.is_empty() { return Ok(vec![]); } let sai = |q: &str| format!("Số mol \"{q}\" chưa đọc được, ví dụ: 0,1 hoặc x");
    if matches!(t[0].to_lowercase().as_str(), "bd" | "bđ" | "đ" | "dau") {
        let v: Vec<f64> = t[1..].iter().map(|q| mol(q).filter(|m| m.1.is_empty()).map(|m| m.0).ok_or_else(|| sai(q))).collect::<Result<_, _>>()?; if v.len() < l { return Err(format!("Hàng ban đầu cần đủ {l} số cho các chất tham gia")); } if v.len() > n { return Err("Nhiều số hơn số chất".into()); }
        let r = (0..l).map(|i| v[i] / h[i]).fold(f64::MAX, f64::min); let g = |i: usize| v.get(i).copied().unwrap_or(0.0); let d = |x: f64| if x.abs() < 1e-9 { 0.0 } else { x };
        return Ok(vec![("Ban đầu".into(), (0..n).map(|i| so(g(i))).collect()), ("Phản ứng".into(), (0..n).map(|i| so(h[i] * r)).collect()), ("Sau".into(), (0..n).map(|i| so(d(if i < l { g(i) - h[i] * r } else { g(i) + h[i] * r }))).collect())]);
    }
    if t.len() == 1 { let (k, q) = if let Some((a, b)) = t[0].split_once('=') { let a = chat(a)?.thuan; (all.iter().position(|c| c.thuan == a).ok_or_else(|| format!("Không có {a} trong phương trình"))?, b) } else { (0, t[0]) }; let m = mol(q).ok_or_else(|| sai(q))?; return Ok(vec![(String::new(), (0..n).map(|i| Mol(m.0 * h[i] / h[k], m.1.clone()).ghi()).collect())]); }
    if t.len() > n { return Err("Nhiều số hơn số chất".into()); } Ok(vec![(String::new(), (0..n).map(|i| t.get(i).filter(|q| **q != "_").map_or(String::new(), |q| q.to_string())).collect())])
}

pub struct Ra { pub vat: Vec<Vec<Seg>>, pub nhac: String }
pub const CAO: f32 = 40.0; pub const HANG: f32 = 55.0;
fn ghi(b: &mut But, v: &[(char, f32, f32)], x: f32, y: f32, h: f32) -> f32 { let (l, w) = viet(v, h); let m = 0.85f32.min(h * 0.082 / b.pen.base); for q in l { let q: Vec<P> = q.iter().map(|p| [p[0] + x, p[1] + y]).collect(); b.chu_1(&q, m); } w }
fn thuong(s: &str) -> Vec<(char, f32, f32)> { s.chars().map(chi_so).collect() }
fn rong(v: &[(char, f32, f32)], h: f32) -> f32 { viet(v, h).1 }
fn dieu_kien(s: &str) -> Vec<(char, f32, f32)> { chat(s).ok().filter(|c| !c.mo && c.he.is_empty()).map_or_else(|| thuong(s), |c| c.chu) }

/// Gõ một dòng, ra các vật nét phấn: phương trình là một vật, mỗi hàng mol một vật.
/// Phần sau dấu `|` là số mol. `M CuSO4` tính khối lượng mol, `e Fe` viết cấu hình electron.
pub fn viet_dong(s: &str, at: P, pen: Pen) -> Result<Ra, String> {
    let s = crate::chu::compose(s.trim()); let pen = Pen { base: pen.base.min(6.0), ..pen }; if s.is_empty() { return Err("Chưa gõ gì".into()); }
    if let Some(r) = s.strip_prefix("e ") { return Ok(Ra { vat: vec![cau_hinh(r, at, pen)?], nhac: String::new() }); }
    if let Some(r) = s.strip_prefix("M ") { let c = chat(r)?; if c.mo { return Err("Công thức có chữ n, x nên chưa tính được M".into()); } let m: f32 = c.dem.iter().map(|d| khoi(&d.0).unwrap_or(0.0) * d.1 as f32).sum(); let mut b = But::new(pen, true); let mut v = vec![('M', 1.0, 0.0)]; v.extend(c.chu.iter().map(|q| (q.0, q.1 * 0.62, 0.22 + q.2 * 0.62))); v.extend(thuong(&format!(" = {} g/mol", so(m as f64)))); ghi(&mut b, &v, at[0], at[1], CAO); return Ok(Ra { vat: vec![b.out], nhac: String::new() }); }
    let mut q = s.split('|'); let mut p = doc(q.next().unwrap_or(""))?; let mut nhac = String::new();
    if p.trai.iter().chain(&p.phai).all(|c| c.he.is_empty()) { if du(&p) == Some(false) { match can_bang(&p) { Some(v) => { for (c, k) in p.trai.iter_mut().chain(p.phai.iter_mut()).zip(&v) { if *k > 1 { c.he = k.to_string(); } } nhac = "Đã tự cân bằng".into(); } None => nhac = "Chưa cân bằng được, kiểm tra lại công thức".into() } } }
    else if du(&p) == Some(false) { nhac = "Phương trình chưa cân bằng".into(); if let Some(v) = can_bang(&p) { nhac += &format!(", hệ số đúng: {}", v.iter().map(|k| k.to_string()).collect::<Vec<_>>().join(", ")); } }
    let mut rows = vec![]; for r in q { rows.extend(hang(&p, r)?); }
    let h = CAO; let nh = 30.0; let n = p.trai.len(); let all: Vec<&Chat> = p.trai.iter().chain(&p.phai).collect();
    let ch: Vec<Vec<(char, f32, f32)>> = all.iter().map(|c| { let mut v: Vec<(char, f32, f32)> = c.he.chars().map(|q| (q, 1.0, 0.0)).collect(); v.extend(&c.chu); if c.khi != ' ' { v.extend([(' ', 0.4, 0.0), (c.khi, 0.95, 0.0)]); } v }).collect();
    let w: Vec<f32> = ch.iter().map(|c| rong(c, h)).collect(); let cot: Vec<f32> = (0..all.len()).map(|i| rows.iter().map(|r| rong(&thuong(&r.1[i]), nh)).fold(w[i], f32::max)).collect(); let le = rows.iter().map(|r| if r.0.is_empty() { 0.0 } else { rong(&thuong(&r.0), 26.0) + 34.0 }).fold(0.0, f32::max);
    let (dk1, dk2) = (dieu_kien(&p.tren), dieu_kien(&p.duoi)); let ten = rong(&dk1, 24.0).max(rong(&dk2, 24.0)).max(66.0) + 34.0;
    let mut b = But::new(pen, true); let mut x = at[0] + le; let y = at[1]; let mut tam = vec![];
    for i in 0..all.len() {
        if i == n { let (a, e) = (x + 20.0, x + 20.0 + ten); let m = y + h * 0.56; if p.hai_chieu { for (s, y) in [(1.0, m - 6.0), (-1.0, m + 6.0)] { let (p0, p1) = if s > 0.0 { (a, e) } else { (e, a) }; b.net(&[[p0, y], [p1, y]], 0.8, 0); b.net(&[[p1, y], [p1 - 15.0 * s, y - 9.0 * s]], 0.8, 0); } } else { b.net(&[[a, m], [e, m]], 0.85, 0); for s in [-1.0, 1.0] { b.net(&[[e, m], [e - 15.0, m + 8.0 * s]], 0.85, 0); } }
            let d = if p.hai_chieu { 7.0 } else { 0.0 }; let k = 24.0; ghi(&mut b, &dk1, (a + e - 8.0 - rong(&dk1, k)) / 2.0, m - k - 12.0 - d, k); ghi(&mut b, &dk2, (a + e - 8.0 - rong(&dk2, k)) / 2.0, m + 10.0 + d, k); x = e + 20.0; }
        else if i > 0 { let c = [x + 25.0, y + h * 0.56]; b.net(&[[c[0] - 10.0, c[1]], [c[0] + 10.0, c[1]]], 0.85, 0); b.net(&[[c[0], c[1] - 10.0], [c[0], c[1] + 10.0]], 0.85, 0); x += 50.0; }
        ghi(&mut b, &ch[i], x + (cot[i] - w[i]) / 2.0, y, h); tam.push(x + cot[i] / 2.0); x += cot[i];
    }
    let mut vat = vec![b.out];
    for (k, (ten, o)) in rows.iter().enumerate() { let y = y + HANG * (k as f32 + 1.0) + (h - nh); let mut b = But::new(pen, true); if !ten.is_empty() { ghi(&mut b, &thuong(ten), at[0], y + 4.0, 26.0); } for (t, c) in o.iter().zip(&tam) { let v = thuong(t); let w = rong(&v, nh); ghi(&mut b, &v, c - w / 2.0, y, nh); } if !b.out.is_empty() { vat.push(b.out); } }
    if let Some(r) = vat.iter().map(|v| khung(v)).reduce(|mut a, b| { a.join(&b); a }) { let k = (crate::PAGE_W - 150.0 - at[0]) / (r.x1 - at[0]); if k < 1.0 { for g in vat.iter_mut().flatten() { let f = |p: P| [at[0] + (p[0] - at[0]) * k, at[1] + (p[1] - at[1]) * k]; g.a = f(g.a); g.b = f(g.b); g.r = g.r.map(|q| (q * k).max(0.9)); } } }
    Ok(Ra { vat, nhac })
}

/// Phân lớp theo thứ tự năng lượng, đã tính ngoại lệ Cr, Cu và nhóm 4d.
pub fn phan_lop(z: usize) -> Vec<(u8, char, u8)> {
    let mut left = z as i32; let mut o = vec![]; for (n, l, m) in [(1, 's', 2), (2, 's', 2), (2, 'p', 6), (3, 's', 2), (3, 'p', 6), (4, 's', 2), (3, 'd', 10), (4, 'p', 6), (5, 's', 2), (4, 'd', 10), (5, 'p', 6)] { if left <= 0 { break; } let k = left.min(m); left -= k; o.push((n as u8, l, k as u8)); }
    let mut dat = |v: &[(u8, char, u8)]| for &(n, l, k) in v { if let Some(q) = o.iter_mut().find(|q| q.0 == n && q.1 == l) { q.2 = k; } };
    match z { 24 => dat(&[(4, 's', 1), (3, 'd', 5)]), 29 => dat(&[(4, 's', 1), (3, 'd', 10)]), 41 => dat(&[(5, 's', 1), (4, 'd', 4)]), 42 => dat(&[(5, 's', 1), (4, 'd', 5)]), 44 => dat(&[(5, 's', 1), (4, 'd', 7)]), 45 => dat(&[(5, 's', 1), (4, 'd', 8)]), 46 => dat(&[(5, 's', 0), (4, 'd', 10)]), 47 => dat(&[(5, 's', 1), (4, 'd', 10)]), _ => {} }
    o.retain(|q| q.2 > 0); o.sort_by_key(|q| (q.0, "spd".find(q.1))); o
}
fn cau_hinh(s: &str, at: P, pen: Pen) -> Result<Vec<Seg>, String> {
    let s = s.trim(); let z = s.parse::<usize>().ok().or_else(|| NT.iter().position(|n| n.0 == s).map(|i| i + 1)).filter(|z| (1..=54).contains(z)).ok_or("Gõ kí hiệu nguyên tố hoặc số hiệu từ 1 đến 54, ví dụ: e Fe")?; let v = phan_lop(z); let mut b = But::new(pen, true);
    let mut t = thuong(&format!("{} (Z = {z}): ", NT[z - 1].0)); for (n, l, k) in &v { t.push(((b'0' + n) as char, 1.0, 0.0)); t.push((*l, 1.0, 0.0)); for q in k.to_string().chars() { t.push((q, 0.6, -0.5)); } t.push((' ', 0.7, 0.0)); } ghi(&mut b, &t, at[0], at[1], CAO);
    // ô lượng tử: phân lớp sau khí hiếm gần nhất
    let hiem = [2usize, 10, 18, 36].iter().copied().filter(|q| *q < z).max().unwrap_or(0); let loi = phan_lop(hiem); let ngoai: Vec<_> = v.iter().filter(|q| !loi.contains(q)).collect(); let (mut x, y, c) = (at[0] + 20.0, at[1] + HANG * 1.45, 42.0);
    for (n, l, k) in ngoai { let m = match l { 's' => 1, 'p' => 3, _ => 5 }; for i in 0..m { let a = x + i as f32 * c; b.net(&[[a, y], [a + c, y], [a + c, y + c], [a, y + c], [a, y]], 0.75, 0); for (j, up) in [(i, true), (i + m, false)] { if j < *k as usize { let e = a + c * if up { 0.33 } else { 0.67 }; let (p, q) = if up { (y + c - 8.0, y + 8.0) } else { (y + 8.0, y + c - 8.0) }; b.net(&[[e, p], [e, q]], 0.65, 0); let s = if up { 1.0 } else { -1.0 }; b.net(&[[e, q], [e - 5.0 * s, q + 9.0 * s]], 0.65, 0); } } }
        let ten = thuong(&format!("{n}{l}")); let w = rong(&ten, 26.0); ghi(&mut b, &ten, x + (m as f32 * c - w) / 2.0, y + c + 12.0, 26.0); x += m as f32 * c + 34.0; }
    Ok(b.out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Feel;
    const PEN: Pen = Pen { color: 0, base: 3.4, feel: Feel { contrast: 0.6, direction: false, kind: 0 } };
    fn cb(s: &str) -> Vec<i64> { can_bang(&doc(s).unwrap()).unwrap_or_default() }
    fn dem(s: &str) -> Vec<(String, i64)> { let mut v = chat(s).unwrap().dem; v.sort(); v }
    #[test] fn doc_chat() {
        assert_eq!(dem("Al2(SO4)3"), vec![("Al".into(), 2), ("O".into(), 12), ("S".into(), 3)]); assert_eq!(dem("CuSO4.5H2O"), vec![("Cu".into(), 1), ("H".into(), 10), ("O".into(), 9), ("S".into(), 1)]);
        for (s, q, n) in [("Fe3+", 3, 1), ("SO42-", -2, 4), ("NO3-", -1, 3), ("NH4+", 1, 4), ("SO4^2-", -2, 4), ("OH-", -1, 1), ("H3O+", 1, 3), ("O2-", -2, 1), ("Cr2O72-", -2, 7), ("MnO4-", -1, 4), ("Na+", 1, 1)] { let c = chat(s).unwrap(); assert_eq!(c.dien, q, "{s}"); assert_eq!(c.dem.iter().map(|d| d.1).max(), Some(n), "{s} {:?}", c.dem); }
        assert_eq!(chat("H2^").unwrap().khi, '↑'); assert_eq!(chat("BaSO4v").unwrap().khi, '↓'); assert!(chat("CnH2n+2").unwrap().mo); assert!(chat("FexOy").unwrap().mo); assert_eq!(chat("3/2O2").unwrap().he, "3/2"); assert_eq!(dem("CH3-CH=CH2"), vec![("C".into(), 3), ("H".into(), 6)]);
        for s in ["", "abc", "Fe)", "(OH", "Qz2", "Fe$"] { assert!(chat(s).is_err(), "{s}"); }
    }
    #[test] fn can_bang_dung() {
        assert_eq!(cb("Fe + HCl -> FeCl2 + H2"), [1, 2, 1, 1]); assert_eq!(cb("Fe+HCl->FeCl2+H2^"), [1, 2, 1, 1]); assert_eq!(cb("KMnO4 + HCl -> KCl + MnCl2 + Cl2^ + H2O"), [2, 16, 2, 2, 5, 8]); assert_eq!(cb("FeS2 + O2 ->[t0] Fe2O3 + SO2"), [4, 11, 2, 8]);
        assert_eq!(cb("MnO4- + Fe2+ + H+ -> Mn2+ + Fe3+ + H2O"), [1, 5, 8, 1, 5, 4]); assert_eq!(cb("C6H12O6 + O2 -> CO2 + H2O"), [1, 6, 6, 6]); assert_eq!(cb("Al + HNO3 -> Al(NO3)3 + N2O + H2O"), [8, 30, 8, 3, 15]); assert_eq!(cb("Ba2+ + SO42- -> BaSO4v"), [1, 1, 1]); assert_eq!(cb("CuSO4.5H2O -> CuSO4 + H2O"), [1, 1, 5]);
        assert!(cb("Fe -> Cu").is_empty()); assert_eq!(du(&doc("2H2 + O2 -> 2H2O").unwrap()), Some(true)); assert_eq!(du(&doc("H2 + 1/2O2 -> H2O").unwrap()), Some(true)); assert_eq!(du(&doc("H2 + O2 -> H2O").unwrap()), Some(false));
        let p = doc("N2 + 3H2 <=>[450, xt][t0] 2NH3").unwrap(); assert!(p.hai_chieu); assert_eq!(p.duoi, "t°"); assert_eq!(du(&p), Some(true)); assert_eq!(doc("CH2=CH2 + H2 -> CH3-CH3").unwrap().trai.len(), 2);
    }
    #[test] fn hang_mol() {
        let p = doc("Fe + 2HCl -> FeCl2 + H2^").unwrap(); let f = |s: &str| hang(&p, s).unwrap(); assert_eq!(f("0,1")[0].1, ["0,1", "0,2", "0,1", "0,1"]); assert_eq!(f("HCl=0,3")[0].1, ["0,15", "0,3", "0,15", "0,15"]); assert_eq!(f("x")[0].1, ["x", "2x", "x", "x"]); assert_eq!(f("HCl=x")[0].1, ["x/2", "x", "x/2", "x/2"]); assert_eq!(f("0,1 _ 0,1")[0].1, ["0,1", "", "0,1", ""]);
        let b = f("bd 0,1 0,3"); assert_eq!(b[1].1, ["0,1", "0,2", "0,1", "0,1"]); assert_eq!(b[2].1, ["0", "0,1", "0,1", "0,1"]); assert!(hang(&p, "bd 0,1").is_err()); assert!(hang(&p, "?").is_err()); assert!(hang(&p, "Cu=1").is_err());
    }
    #[test] fn viet_ra_bang() {
        let r = viet_dong("Fe + HCl -> FeCl2 + H2^ | bd 0,1 0,3", [200.0, 300.0], PEN).unwrap(); assert_eq!(r.vat.len(), 4); assert!(r.nhac.contains("cân bằng"));
        let r = viet_dong("K2Cr2O7 + HCl -> KCl + CrCl3 + Cl2 + H2O | bd 0,001234 0,5 0 0 0 0 | 0,00123", [1200.0, 300.0], PEN).unwrap(); let k = r.vat.iter().map(|v| khung(v).x1).fold(0.0, f32::max); assert!(k < crate::PAGE_W - 100.0, "{k}");
        for s in ["M CuSO4.5H2O", "e Fe", "e 24", "CnH2n+2 + (3n+1)/2O2 -> nCO2"] { let _ = viet_dong(s, [0.0; 2], PEN); } assert!(viet_dong("M H2SO4", [0.0; 2], PEN).is_ok()); assert!(viet_dong("e Xx", [0.0; 2], PEN).is_err());
        for s in ["->", "a", "+", "|", "Fe ->", "é", "->[", "(((", "^", "v", "e", "2", "Fe + -> |", "M ", "[]", "<=>", "9999999999999999999999H2 -> H2", "H99999999999999999999 -> H"] { let _ = viet_dong(s, [0.0; 2], PEN); }
    }
    #[test] fn cau_hinh_e() { let t = |z| phan_lop(z).iter().map(|q| format!("{}{}{}", q.0, q.1, q.2)).collect::<Vec<_>>().join(" "); assert_eq!(t(26), "1s2 2s2 2p6 3s2 3p6 3d6 4s2"); assert_eq!(t(24), "1s2 2s2 2p6 3s2 3p6 3d5 4s1"); assert_eq!(t(29), "1s2 2s2 2p6 3s2 3p6 3d10 4s1"); assert_eq!(t(17), "1s2 2s2 2p6 3s2 3p5"); }
}
