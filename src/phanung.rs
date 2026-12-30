//! Năng lượng, tốc độ, cân bằng, điện hóa, chuẩn độ: đọc ô nhập từng dòng rồi dựng hình và lời giải bằng nét phấn.
//! Tệp này giữ danh sách bài, phần đọc ô nhập và phần viết chữ; từng loại bài ở `nhiethoa`, `tocdo`, `dienhoa`, `chuando`.
//! Dòng có dấu `:` là một mục ("ΔH: −92"), dòng không có là phương trình hoặc chất. Thêm loại bài thì thêm một dòng ở `BAI`.
use crate::{geo::{Pen, P}, hinhmau::{khung, viet, But}, hoa::{self, Chat, Pt}, Seg};
use crate::{chuando, dienhoa, nhiethoa, tocdo};

/// `vat[0]` là nét hình, `vat[1]` là chữ trên hình, sau đó mỗi dòng lời giải một vật. Góc trên trái của cả khối là gốc tọa độ.
pub struct Ra { pub vat: Vec<Vec<Seg>>, pub nhac: String }
pub struct Bai { pub ten: &'static str, pub mau: &'static str, pub nhac: &'static str, pub(crate) ve: fn(&Nhap, Pen) -> Result<Ra, String> }

pub const BAI: [Bai; 14] = [
    Bai { ten: "Biến thiên enthalpy", mau: "CH4(g) + 2O2(g) -> CO2(g) + 2H2O(l)\nΔH:", nhac: "ΔH để trống: tính theo enthalpy tạo thành. Sửa số liệu: CH4(g): −74,6", ve: nhiethoa::enthalpy },
    Bai { ten: "Năng lượng hoạt hóa", mau: "2SO2(g) + O2(g) -> 2SO3(g)\nΔH:\nEa:\nEa xúc tác:", nhac: "Đơn vị kJ. Ea để trống: chỉ ghi kí hiệu. Xóa dòng cuối nếu không có xúc tác", ve: nhiethoa::hoat_hoa },
    Bai { ten: "Năng lượng liên kết", mau: "H-H + Cl-Cl -> 2H-Cl\nH-H: 436\nCl-Cl: 243\nH-Cl: 432", nhac: "Dòng đầu: số liên kết ở hai vế. Các dòng sau: năng lượng liên kết (kJ/mol) theo đề", ve: nhiethoa::lien_ket },
    Bai { ten: "Nồng độ theo thời gian", mau: "2N2O5 -> 4NO2 + O2\nBan đầu: 1 0 0", nhac: "Ban đầu: nồng độ (M) lần lượt của từng chất. Dạng đường cong là minh họa", ve: tocdo::nong_do },
    Bai { ten: "Tốc độ trung bình", mau: "2H2O2 -> 2H2O + O2\nChất: H2O2\nt: 0 3 6 9 12\nC: 1 0,707 0,5 0,354 0,25\nKhoảng: 0 6\nĐơn vị: h", nhac: "Nhập bảng số liệu t và C (M). Khoảng: hai thời điểm cần tính", ve: tocdo::so_lieu },
    Bai { ten: "Ảnh hưởng đến tốc độ", mau: "2H2O2 -> 2H2O + O2^\nKhí: O2\nYếu tố: xúc tác", nhac: "Yếu tố: xúc tác, nhiệt độ hoặc bề mặt", ve: tocdo::yeu_to },
    Bai { ten: "Tốc độ thuận, nghịch", mau: "N2(g) + 3H2(g) <=> 2NH3(g)", nhac: "Phản ứng bắt đầu từ các chất ở vế trái", ve: tocdo::thuan_nghich },
    Bai { ten: "Cân bằng hóa học", mau: "N2(g) + 3H2(g) <=> 2NH3(g)\nBan đầu: 1 3 0\nCân bằng: NH3 0,8", nhac: "Nồng độ (M). Cân bằng: nồng độ một chất lúc cân bằng", ve: tocdo::can_bang },
    Bai { ten: "Chuyển dịch cân bằng", mau: "N2(g) + 3H2(g) <=> 2NH3(g)\nBan đầu: 1 3 0\nCân bằng: NH3 0,8\nThêm: N2 0,6", nhac: "Dòng cuối chọn một: Thêm: N2 1, Bớt: NH3 0,3, Nén: 2 (thể tích giảm 2 lần), Giãn: 2", ve: tocdo::chuyen_dich },
    Bai { ten: "Pin Galvani", mau: "Zn - Cu", nhac: "Nhập hai điện cực: Zn - Cu, Fe - Ag, Zn - H2. Đổi thế: Zn: −0,763", ve: dienhoa::pin },
    Bai { ten: "Thế điện cực chuẩn", mau: "K Mg Al Zn Fe Ni Sn Pb H2 Cu Fe3+ Ag Au", nhac: "Nhập các kim loại cách nhau bằng dấu cách. Fe3+ là cặp Fe3+/Fe2+. Đổi thế: Zn: −0,763", ve: dienhoa::day },
    Bai { ten: "Điện phân dung dịch", mau: "CuSO4\nAnode: trơ\nI:\nt:", nhac: "Anode: trơ, hoặc Cu. I (A), t (s) để tính lượng chất. NaCl: thêm dòng Màng ngăn: có", ve: dienhoa::dung_dich },
    Bai { ten: "Điện phân nóng chảy", mau: "NaCl\nI:\nt:", nhac: "Ví dụ: NaCl, MgCl2, Al2O3, NaOH. I (A), t (s) để tính lượng chất", ve: dienhoa::nong_chay },
    Bai { ten: "Đường chuẩn độ", mau: "HCl: 0,1 M 20 mL\nNaOH: 0,1 M\nChỉ thị: phenolphthalein", nhac: "Dòng 1: dung dịch trong bình tam giác. Dòng 2: dung dịch trên buret", ve: chuando::ve },
];

/// Từ số này trở đi là các bài của nhóm "Nguyên tử, liên kết" trong `lienket`.
pub const LIEN_KET: usize = 100;
pub fn bai(k: usize) -> Option<&'static Bai> { if k >= LIEN_KET { crate::lienket::BAI.get(k - LIEN_KET) } else { BAI.get(k) } }
/// Dựng bài thứ `k` từ chữ trong ô nhập, góc trên trái ở gốc tọa độ.
pub fn dung(k: usize, t: &str, pen: Pen) -> Result<Ra, String> {
    let b = bai(k).ok_or("Không có bài này")?;
    let pen = Pen { base: pen.base.min(6.0), ..pen };
    let mut r = (b.ve)(&Nhap::doc(t)?, pen)?;
    let Some(k) = r.vat.iter().filter(|v| !v.is_empty()).map(|v| khung(v)).reduce(|mut a, b| { a.join(&b); a }) else { return Err("Chưa nhập".into()) };
    let z = ((crate::PAGE_W - 120.0) / (k.x1 - k.x0)).min(1.0);
    for g in r.vat.iter_mut().flatten() { let f = |p: P| [(p[0] - k.x0) * z, (p[1] - k.y0) * z]; g.a = f(g.a); g.b = f(g.b); if z < 1.0 { g.r = g.r.map(|q| (q * z).max(0.9)); } }
    Ok(r)
}

// ---- đọc ô nhập ----
pub struct Nhap { pub dau: Vec<String>, pub muc: Vec<(String, String)> }
/// Bỏ dấu, bỏ khoảng trắng, chữ thường: "Xúc tác" thành "xuctac", "ΔH" thành "dh".
pub fn gon(s: &str) -> String {
    let mut o = String::new();
    for c in crate::chu::compose(s).chars() { match c { 'đ' | 'Đ' | 'Δ' | '∆' => o.push('d'), c if c.is_whitespace() || matches!(c, '.' | '°' | '_') => {} c => { let c = if c.is_ascii() { c } else { crate::chu::split(c).map_or(c, |q| q.0) }; o.extend(c.to_lowercase()); } } }
    o
}
/// Số thập phân kiểu Việt Nam, nhận cả dấu chấm và phân số.
pub fn doc_so(s: &str) -> Result<f64, String> {
    let t = s.trim().replace(['−', '–'], "-").replace(',', "."); let f = |t: &str| t.trim().parse::<f64>().ok().filter(|v| v.is_finite() && v.abs() < 1e9);
    let v = match t.split_once('/') { Some((a, b)) => f(a).zip(f(b).filter(|b| *b != 0.0)).map(|(a, b)| a / b), None => f(&t) };
    v.ok_or_else(|| format!("Chưa đọc được số \"{}\"", s.trim()))
}
impl Nhap {
    fn doc(t: &str) -> Result<Nhap, String> {
        let t = crate::chu::compose(t).replace("≤>", "<=>").replace("≤", "<=").replace('⇌', "<=>").replace('→', "->"); let mut n = Nhap { dau: vec![], muc: vec![] };
        for l in t.lines().map(str::trim).filter(|l| !l.is_empty()) { match l.split_once(':') { Some((k, v)) => n.muc.push((k.trim().into(), v.trim().into())), None => n.dau.push(l.into()) } }
        Ok(n)
    }
    pub fn dong_dau(&self, thieu: &str) -> Result<&str, String> { if self.dau.len() > 1 { return Err(format!("Dòng \"{}\" thiếu dấu hai chấm", self.dau[1])); } self.dau.first().map(|s| s.as_str()).ok_or_else(|| thieu.to_string()) }
    /// Mục có mặt, kể cả khi để trống.
    pub fn co(&self, k: &[&str]) -> bool { self.muc.iter().any(|m| k.contains(&gon(&m.0).as_str())) }
    pub fn lay(&self, k: &[&str]) -> Option<&str> { self.muc.iter().find(|m| k.contains(&gon(&m.0).as_str())).map(|m| m.1.as_str()).filter(|v| !v.is_empty()) }
    pub fn so(&self, k: &[&str]) -> Result<Option<f64>, String> { self.lay(k).map(|v| doc_so(v.trim_end_matches(|c: char| c.is_alphabetic() || c == ' '))).transpose() }
    /// Các mục không thuộc `k`; mỗi loại bài tự quyết coi là số liệu hay báo lỗi.
    pub fn khac<'a>(&'a self, k: &'a [&str]) -> impl Iterator<Item = &'a (String, String)> { self.muc.iter().filter(move |m| !k.contains(&gon(&m.0).as_str())) }
    pub fn chi(&self, k: &[&str]) -> Result<(), String> { match self.khac(k).next() { Some(m) => Err(format!("Không dùng mục \"{}\" ở bài này", m.0)), None => Ok(()) } }
}
pub fn day_so(s: &str) -> Result<Vec<f64>, String> { s.split(|c: char| c.is_whitespace() || c == ';').filter(|q| !q.is_empty()).map(doc_so).collect() }

/// Viết số kiểu Việt Nam, tối đa `d` chữ số sau dấu phẩy, bỏ số 0 thừa.
pub fn so(v: f64, d: usize) -> String { let t = format!("{v:.d$}"); let t = if t.contains('.') { t.trim_end_matches('0').trim_end_matches('.') } else { &t }; if t == "-0" { return "0".into(); } t.replace('.', ",").replace('-', "−") }
/// Số có `n` chữ số có nghĩa.
pub fn nghia(v: f64, n: i32) -> String {
    if v == 0.0 { return "0".into(); } let e = v.abs().log10().floor() as i32;
    if !(-3..=5).contains(&e) { return format!("{}⋅10^{{{}}}", so(v / 10f64.powi(e), (n - 1).max(0) as usize), so(e as f64, 0)); } so(v, (n - 1 - e).clamp(0, 9) as usize)
}
pub fn co_ngoac(s: &str) -> String { if s.starts_with('−') { format!("({s})") } else { s.into() } }
/// Đủ số lẻ như trong bảng: −0,440 không bỏ số 0 cuối.
pub fn le(v: f64, d: usize) -> String { format!("{v:.d$}").replace('.', ",").replace('-', "−") }

// ---- phương trình ----
pub fn he_so(c: &Chat) -> Result<f64, String> { if c.he.is_empty() { return Ok(1.0); } doc_so(&c.he).ok().filter(|v| *v > 0.0).ok_or_else(|| format!("Hệ số \"{}\" phải là số", c.he)) }
/// Trạng thái ghi trong ngoặc: g, l, s, aq.
pub fn trang_thai(c: &Chat) -> String { let v: String = c.chu.iter().filter(|q| (q.1 - 0.62).abs() < 0.001 && q.2 == 0.0).map(|q| q.0).collect(); v.trim_matches(['(', ')']).to_string() }
/// Đọc phương trình, tự thêm hệ số nếu chưa ghi. Báo lỗi khi chưa cân bằng.
pub fn phuong_trinh(s: &str) -> Result<Pt, String> {
    let mut p = hoa::doc(s)?; if p.phai.is_empty() { return Err("Thiếu chất sản phẩm".into()); }
    match hoa::du(&p) { Some(true) => {} None => return Err("Công thức có chữ n, x nên không tính được".into()),
        Some(false) => { if p.trai.iter().chain(&p.phai).any(|c| !c.he.is_empty()) { return Err("Phương trình chưa cân bằng".into()); } let v = hoa::can_bang(&p).ok_or("Chưa cân bằng được, kiểm tra lại công thức")?; for (c, k) in p.trai.iter_mut().chain(p.phai.iter_mut()).zip(v) { if k > 1 { c.he = k.to_string(); } } } }
    for c in p.trai.iter().chain(&p.phai) { he_so(c)?; } Ok(p)
}
/// Công thức kèm trạng thái, viết lại theo cách gõ để đưa vào `‹›`.
pub fn ten(c: &Chat) -> String { let t = trang_thai(c); if t.is_empty() { c.thuan.clone() } else { format!("{}({t})", c.thuan) } }
pub fn ve_pt(v: &[Chat]) -> String { v.iter().map(|c| format!("{}‹{}›", c.he, ten(c))).collect::<Vec<_>>().join(" + ") }
pub fn tim_chat(v: &[&Chat], s: &str) -> Result<usize, String> { let a = hoa::chat(s)?.thuan; v.iter().position(|c| c.thuan == a).ok_or_else(|| format!("Không có {a} trong phương trình")) }

// ---- chữ và nét ----
type Chu = Vec<(char, f32, f32)>;
/// `_{..}` chỉ số dưới, `^{..}` chỉ số trên, `‹Cu2+›` công thức hóa học. Lồng nhau được.
pub fn chu(s: &str) -> Chu { let c: Vec<char> = s.chars().collect(); let mut i = 0; doan(&c, &mut i) }
fn doan(c: &[char], i: &mut usize) -> Chu {
    let mut o: Chu = vec![];
    while *i < c.len() { let q = c[*i]; *i += 1; match q {
        '}' => return o,
        '_' | '^' if c.get(*i) == Some(&'{') => { *i += 1; let (z, d) = if q == '_' { (0.62, 0.22) } else { (0.6, -0.5) }; o.extend(doan(c, i).into_iter().map(|v| (v.0, v.1 * z, d + v.2 * z))); }
        '‹' => { let e = c[*i..].iter().position(|q| *q == '›').map_or(c.len(), |k| *i + k); let t: String = c[*i..e].iter().collect(); *i = (e + 1).min(c.len()); match hoa::chat(&t) { Ok(k) => { o.extend(&k.chu); if k.khi != ' ' { o.push((k.khi, 0.95, 0.0)); } } Err(_) => o.extend(t.chars().map(|q| (q, 1.0, 0.0))) } }
        '-' => o.push(('−', 1.0, 0.0)), q => o.push((q, 1.0, 0.0)) } }
    o
}
pub fn rong(s: &str, h: f32) -> f32 { viet(&chu(s), h).1 }

/// Một mảnh trong dòng lời giải: chữ thường hoặc phân số.
pub enum Manh { C(String), Ps(String, String) }
pub struct Ban { pub net: But, pub chu: But, dong: Vec<Vec<Seg>>, pen: Pen, /// mép trên của dòng lời giải kế tiếp
    pub y: f32 }
impl Ban {
    pub fn moi(pen: Pen) -> Ban { Ban { net: But::new(pen, true), chu: But::new(pen, true), dong: vec![], pen, y: 0.0 } }
    pub fn ke(&mut self, v: &[P]) { self.net.net(v, 1.0, 0); }
    pub fn cham(&mut self, p: P, r: f32) { self.net.cham(p, r); }
    pub fn manh(&mut self, v: &[P]) { self.net.net(v, 0.6, 0); }
    pub fn dut(&mut self, v: &[P]) { self.net.net(v, 0.6, 1); }
    pub fn mui(&mut self, a: P, b: P, w: f32) { self.net.net(&[a, b], w, 0); let t = (a[1] - b[1]).atan2(a[0] - b[0]); let k = (11.0 + self.pen.base * 1.4).min((a[0] - b[0]).hypot(a[1] - b[1]) * 0.45); for s in [0.42f32, -0.42] { self.net.net(&[b, [b[0] + k * (t + s).cos(), b[1] + k * (t + s).sin()]], w, 0); } }
    fn viet(b: &mut But, s: &str, x: f32, y: f32, h: f32) -> f32 { let (l, w) = viet(&chu(s), h); let m = 0.85f32.min(h * 0.082 / b.pen.base); for q in l { let q: Vec<P> = q.iter().map(|p| [p[0] + x, p[1] + y]).collect(); b.chu_1(&q, m); } w }
    /// Chữ trên hình, `p` là giữa dòng theo chiều cao; `canh` −1: bắt đầu tại p, 0: giữa, 1: kết thúc tại p.
    pub fn ghi(&mut self, p: P, h: f32, s: &str, canh: i8) { let w = rong(s, h); let x = p[0] - match canh { -1 => 0.0, 0 => w / 2.0, _ => w }; Self::viet(&mut self.chu, s, x, p[1] - h / 2.0, h); }
    /// Thêm một dòng lời giải.
    pub fn loi(&mut self, x: f32, s: &str) { let mut b = But::new(self.pen, true); Self::viet(&mut b, s, x, self.y, 34.0); self.dong.push(b.out); self.y += 56.0; }
    pub fn loi_ps(&mut self, x: f32, v: &[Manh]) {
        let h = 34.0; let mut b = But::new(self.pen, true); let mut x = x; let y = self.y + 28.0;
        for m in v { match m { Manh::C(s) => x += Self::viet(&mut b, s, x, y, h) + 9.0, Manh::Ps(t, m) => { let (a, c) = (rong(t, h), rong(m, h)); let w = a.max(c) + 12.0; Self::viet(&mut b, t, x + (w - a) / 2.0, y - 30.0, h); Self::viet(&mut b, m, x + (w - c) / 2.0, y + 34.0, h); b.net(&[[x, y + h * 0.56 - 1.0], [x + w, y + h * 0.56 - 1.0]], 0.7, 0); x += w + 12.0; } } }
        self.dong.push(b.out); self.y += 124.0;
    }
    /// Dòng phương trình viết như ô Nhập PTHH: có điều kiện trên mũi tên.
    pub fn pt(&mut self, x: f32, dau: &str, s: &str) -> Result<(), String> { let mut b = But::new(self.pen, true); let w = if dau.is_empty() { 0.0 } else { Self::viet(&mut b, dau, x, self.y + 3.0, 34.0) + 16.0 }; let co_dk = s.contains('['); if co_dk { self.y += 14.0; for g in &mut b.out { g.a[1] += 14.0; g.b[1] += 14.0; } } let r = hoa::viet_dong(s, [x + w, self.y], self.pen)?; b.out.extend(r.vat.into_iter().flatten()); self.dong.push(b.out); self.y += if co_dk { 76.0 } else { 62.0 }; Ok(()) }
    pub fn xong(self, nhac: &str) -> Ra { let mut vat = vec![self.net.out, self.chu.out]; vat.extend(self.dong); Ra { vat, nhac: nhac.into() } }

    /// Hai trục có mũi tên, gốc tại `o`, dài `w` và `h`.
    pub fn truc(&mut self, o: P, w: f32, h: f32, x: &str, y: &str) {
        self.mui([o[0], o[1]], [o[0], o[1] - h], 0.8); self.mui(o, [o[0] + w, o[1]], 0.8); self.ghi([o[0] + 16.0, o[1] - h - 6.0], 28.0, y, -1); self.ghi([o[0] + w + 12.0, o[1]], 28.0, x, -1);
    }
    pub fn vach(&mut self, p: P, ngang: bool, s: &str) { if ngang { self.manh(&[[p[0], p[1] - 6.0], [p[0], p[1] + 6.0]]); self.ghi([p[0], p[1] + 28.0], 24.0, s, 0); } else { self.manh(&[[p[0] - 6.0, p[1]], [p[0] + 6.0, p[1]]]); self.ghi([p[0] - 14.0, p[1]], 24.0, s, 1); } }
    /// Ghi tên ở cuối các đường cong, tách ra khi hai đường sát nhau.
    pub fn ten_duong(&mut self, x: f32, mut v: Vec<(f32, String)>) { v.sort_by(|a, b| a.0.total_cmp(&b.0)); let g = 36.0; for _ in 0..40 { for i in 1..v.len() { let d = g - (v[i].0 - v[i - 1].0); if d > 0.0 { v[i].0 += d / 2.0; v[i - 1].0 -= d / 2.0; } } } for (y, s) in v { self.ghi([x + if y > -44.0 { 80.0 } else { 14.0 }, y], 27.0, &s, -1); } }
}
/// Bước chia đẹp cho khoảng dài `d`, chừng `n` vạch.
pub fn buoc(d: f64, n: f64) -> f64 { let r = d / n; let m = 10f64.powf(r.log10().floor()); for k in [1.0, 2.0, 5.0] { if k * m >= r * 0.999 { return k * m; } } 10.0 * m }

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Feel;
    const PEN: Pen = Pen { color: 0, base: 3.4, feel: Feel { contrast: 0.6, direction: false, kind: 0 } };
    #[test] fn moi_bai_mau() { for (i, b) in BAI.iter().enumerate() { let r = dung(i, b.mau, PEN).unwrap_or_else(|e| panic!("{}: {e}", b.ten)); assert!(!r.vat[0].is_empty() && r.vat.iter().flatten().all(|g| g.a[0].is_finite() && g.a[1].is_finite() && g.b[0] <= crate::PAGE_W), "{}", b.ten); } }
    /// Gõ bậy vào mọi bài thì báo lỗi chứ không sập.
    #[test] fn nhap_bay() {
        let mut r = 7u32; let mut rnd = |n: usize| { r = r.wrapping_mul(1664525).wrapping_add(1013904223); (r >> 12) as usize % n }; let k: Vec<char> = "0123456789,-+:()<=>^v HClNaOSuFegM\n².−".chars().collect();
        for (i, b) in BAI.iter().enumerate() { for _ in 0..1500 { let mut c: Vec<char> = b.mau.chars().collect(); for _ in 0..1 + rnd(5) { let p = rnd(c.len().max(1)); match rnd(3) { 0 if !c.is_empty() => { c.remove(p.min(c.len() - 1)); } 1 if !c.is_empty() => { let q = p.min(c.len() - 1); c[q] = k[rnd(k.len())]; } _ => c.insert(p.min(c.len()), k[rnd(k.len())]) } } let t: String = c.iter().collect(); if let Ok(r) = dung(i, &t, PEN) { let n: usize = r.vat.iter().map(|v| v.len()).sum(); assert!(n < 60000, "{n} nét: {t}"); assert!(r.vat.iter().flatten().all(|g| g.a[0].is_finite() && g.a[1].is_finite()), "{t}"); } } }
    }
    #[test] fn viet_so() { assert_eq!(so(-890.5, 1), "−890,5"); assert_eq!(so(-0.0001, 2), "0"); assert_eq!(nghia(0.0184, 3), "0,0184"); assert_eq!(gon("Xúc tác"), "xuctac"); assert_eq!(gon("ΔH"), "dh"); assert_eq!(gon("Đơn vị"), "donvi"); assert_eq!(doc_so("−0,763"), Ok(-0.763)); assert_eq!(co_ngoac("−2"), "(−2)"); }
}
