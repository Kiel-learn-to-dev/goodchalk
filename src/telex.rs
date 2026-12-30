//! Nhập toán khi bộ gõ tiếng Việt (UniKey, EVKey) đang bật.
//! Bộ gõ nuốt phím dấu rồi gửi phím xóa và chữ đã bỏ dấu: c, o, s thành "có"; s, i, n, x thành "sĩn".
//! Ở đây theo dõi đúng chữ bộ gõ đang thấy và suy ngược ra các phím người dùng đã bấm.
use crate::chu::split;

/// Phím xóa đi liền trước chữ trong chừng này mili giây là của bộ gõ, không phải người bấm.
const LIEN: u32 = 40;
/// Các từ có dấu hay gặp trong tên gọi tiếng Việt của chất.
const TU_VIET: &[&str] = &["rượu", "đường", "mía", "nho", "nhựa", "tơ", "sợi", "bột", "mạch", "hở", "vòng", "chất", "béo", "thuốc", "nổ", "giấm", "dấm", "gỗ", "cồn", "khí", "thủy", "tinh", "hữu", "cơ", "thiên", "nhiên", "tổng", "hợp", "dầu", "mỡ", "bông", "nhân", "tạo", "tằm", "sữa", "mật", "ong"];
#[derive(Clone, Debug, Default)]
pub struct Tu { /// chữ bộ gõ đang thấy, và các phím đã bấm
    v: Vec<char>, r: Vec<char>, /// như trên, lúc bắt đầu đợt sửa gần nhất
    v0: Vec<char>, r0: Vec<char>, xoa: usize, luc: u32, /// vừa bấm một chữ số hai lần, và lúc chữ gần nhất tới
    doi: bool, lc: u32, /// kiểu VNI: dấu là chữ số
    pub vni: bool, /// ô tên chất: chữ thường là tên, từ có nhiều chữ hoa hay chữ số là công thức
    pub ten: bool, /// biết chắc kiểu gõ (đúng: VNI, sai: Telex) thì suy theo đúng kiểu đó, không đoán theo chữ
    chac: Option<bool> }

/// Chữ gốc, dấu mũ và dấu thanh của cả từ (lấy dấu sau cùng).
fn tach(v: &[char]) -> (Vec<char>, Vec<char>, usize) { let mut b = vec![]; let (mut m, mut t) = (vec![], 0); for &c in v { match if c.is_ascii() { None } else { split(c) } { Some((g, k, n)) => { b.push(g); if k != ' ' { m.push(k); } if n > 0 { t = n; } } None => b.push(c) } } (b, m, t) }

impl Tu {
    pub fn moi(vni: bool) -> Tu { Tu { vni, ..Default::default() } }
    pub fn het(&mut self) { *self = Tu { vni: self.vni, ten: self.ten, chac: self.chac, ..Default::default() }; }
    /// Chữ như bộ gõ đang thấy, dùng cho ô có cả chữ tiếng Việt.
    pub fn chu(&self) -> String { self.v.iter().collect() }
    /// Ô có cả chữ: "góc", "chiếu" giữ dấu; AS, SA, A1 là tên điểm và ax, y1 là biểu thức nên lấy lại phím đã bấm.
    pub fn chu_toan(&self) -> String {
        let (b, m, _) = tach(&self.v); let ten = !b.is_empty() && b.iter().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit()); let phim: String = self.r.iter().collect();
        if (ten || (b.len() == 1 && m.is_empty()) || matches!(phim.as_str(), "sin" | "tan" | "sqrt" | "abs" | "max")) && self.v != self.r { if ten { phim.to_uppercase() } else { phim } } else { self.chu() }
    }
    /// Ô có cả công thức hóa học lẫn chữ tiếng Việt: "Số liệu", "cộng hóa trị", "Thêm" giữ dấu; CO2, Ca2+, As thì lấy lại phím đã bấm.
    pub fn chu_hoa(&self) -> Option<String> {
        let (mut b, m, t) = tach(&self.v); let mut dau = !m.is_empty() || t > 0; for c in &mut b { let g = match c { 'đ' => 'd', 'Đ' => 'D', _ => continue }; *c = g; dau = true; }
        if !dau || b.len() > 7 || !b.iter().all(|c| c.is_ascii_alphabetic()) || b[1..].iter().any(|c| c.is_ascii_uppercase()) { return None; }
        let viet = if b.len() == 1 { b[0].is_ascii_lowercase() && m == ['^'] } else { b[0].is_ascii_lowercase() || crate::nguyento::tim(&b.iter().collect::<String>()).is_none() }; viet.then(|| self.chu())
    }
    /// Ô tên chất: chữ có dấu đang đúng phần đầu của một từ trong tên gọi tiếng Việt thì giữ dấu, còn lại là các phím đã bấm.
    pub fn chu_ten(&self, r: String) -> String { if self.viet() { self.chu() } else { r.replace('đ', "dd").replace('Đ', "DD") } }
    fn viet(&self) -> bool {
        let v: Vec<char> = self.chu().to_lowercase().chars().collect(); if v.iter().all(|c| c.is_ascii()) { return false; } if self.chu().chars().filter(|c| c.is_uppercase()).count() > 1 && tach(&self.v).1.is_empty() { return false; } let ro = |c: char| if c.is_ascii() { None } else { split(c) }.unwrap_or((c, ' ', 0)); let (_, _, t) = tach(&v);
        TU_VIET.iter().any(|k| { let k: Vec<char> = k.chars().collect(); let (_, _, tk) = tach(&k); v.len() <= k.len() && (t == 0 || t == tk) && v.iter().zip(&k).all(|(a, b)| { let (a, b) = (ro(*a), ro(*b)); a.0 == b.0 && (a.1 == ' ' || a.1 == b.1) }) })
    }
    /// Các phím sinh ra chữ đang có, dùng khi người dùng xóa bớt chữ cuối của một từ có dấu.
    fn phim_lai(&self) -> Vec<char> {
        let mut o = vec![]; let mut t = 0; for &c in &self.v { if c == 'đ' { o.extend(['d', if self.vni { '9' } else { 'd' }]); continue; } let Some((g, k, n)) = (if c.is_ascii() { None } else { split(c) }) else { o.push(c); continue }; o.push(g); if n > 0 { t = n; }
            match k { ' ' => {} '^' => o.push(if self.vni { '6' } else { g }), '+' => o.push(if self.vni { '7' } else { 'w' }), '˘' => o.push(if self.vni { '8' } else { 'w' }), _ => o.push(if self.vni { '9' } else { g }) } }
        if t > 0 { o.push(if self.vni { (b'0' + t as u8) as char } else { ['s', 'f', 'r', 'x', 'j'][t - 1] }); } o
    }
    pub fn dang(&self) -> bool { !self.v.is_empty() }
    /// Phím đã sinh ra dấu này. Kiểu gõ không báo ra ngoài, nên nhận theo chữ: trong công thức không ai bấm f, r, j để bỏ dấu.
    fn phim_dau(&mut self, b: &[char], t: usize, hoa: bool) -> char {
        if let Some(vni) = self.chac { self.vni = vni; if vni { return (b'0' + t as u8) as char; }
            // F, S sau một nguyên tố là nguyên tố mới; As, Os, Ar, Er, Ir là một kí hiệu
            return match t { 1 if hoa && b.last() != Some(&'A') && self.r0.last() != Some(&'A') && b != ['O'] => 'S', 2 if hoa => 'F', _ => ['s', 'f', 'r', 'x', 'j'][t.clamp(1, 5) - 1] }; }
        // sau dấu ngoặc vuông chắc chắn là Telex; tên chất có đủ f, r, x, j: glycerol, axit. Riêng O2, O3 là chữ số
        if self.r0.first().is_some_and(|c| matches!(c, '[' | ']')) || (self.ten && !hoa && !(b == ['O'] && matches!(t, 2 | 3))) { return ['s', 'f', 'r', 'x', 'j'][t.clamp(1, 5) - 1]; }
        // Ar, As, Er là kí hiệu nguyên tố; A3, A1, E3 không có trong công thức
        if hoa { if let Some(k) = match (b, t) { (['A'], 1) => Some('s'), (['A' | 'E'], 3) => Some('r'), _ => None } { self.vni = false; return k; } }
        if hoa && !self.ten {
            // dấu huyền là F hay số 2: theo sau là chữ hoa thì là số 2 (Na2O), là chữ số thì là F (CaF2). Na2, Li2 không đứng một mình nên là NaF, LiF
            let c = b.iter().rev().take(2).rev().collect::<String>(); let f = match tach(&self.v).0.get(b.len()) { Some('2'..='7') => true, None => matches!(c.as_str(), "Na" | "Li" | "Rb" | "Ag"), _ => false };
            if t == 2 && f { self.vni = false; return 'F'; }
            // không có B3
            if t == 3 && b.len() > 1 && b.last() == Some(&'B') { return 'r'; }
        }
        let w: String = b.iter().collect::<String>().to_ascii_lowercase(); let co = |v: &[&str]| v.iter().any(|q| w.ends_with(q));
        if matches!(t, 2 | 3 | 5) || (hoa && t == 4) || (!hoa && t == 1 && co(&["sin", "tan", "cot"]) && w.len() == self.r0.len()) { self.vni = true; }
        // cos, abs, max, FeS chỉ có nghĩa ở kiểu Telex: người dùng vừa đổi kiểu gõ
        else if if hoa { t == 1 && (!co(&["o"]) || co(&["co"])) } else { (t == 1 && co(&["co", "ab"])) || (t == 4 && co(&["ma"])) } { self.vni = false; }
        if self.vni && t > 0 { return (b'0' + t as u8) as char; }
        match t { 4 => 'x', 1 if hoa && !(b.len() == 1 && matches!(b[0], 'A' | 'O' | 'I')) => 'S', _ => 's' }
    }
    fn phim_mu(&self, b: &[char], m: char, hoa: bool) -> char { if self.vni { return match m { '^' => '6', '+' => '7', '˘' => '8', _ => '9' }; } match m { '^' => { let c = b.iter().rev().find(|c| matches!(c.to_ascii_lowercase(), 'a' | 'e' | 'o')).copied().unwrap_or('o'); if hoa { c.to_ascii_uppercase() } else { c.to_ascii_lowercase() } } '+' | '˘' => 'w', _ => b.iter().copied().find(|c| c.eq_ignore_ascii_case(&'d')).unwrap_or('d') } }
    fn suy(&mut self, hoa: bool) -> Vec<char> {
        let hoa = if self.ten { let v = tach(&self.v).0; v.iter().any(|c| c.is_ascii_digit()) || v.iter().filter(|c| c.is_uppercase()).count() > 1 || (self.chac.is_some() && matches!(v[..], [a, b] if a.is_ascii_uppercase() && crate::nguyento::tim(&format!("{a}{b}")).is_some())) } else { hoa };
        let (b0, m0, t0) = tach(&self.v0); let (b, m, t) = tach(&self.v); let r0 = self.r0.clone(); let co = |k: Option<char>, n: usize| { let mut r = r0.clone(); r.extend(k); r.extend(b[n.min(b.len())..].iter()); r };
        if t == 0 && m.is_empty() && !self.v0.is_empty() && self.v.starts_with(&self.v0) { return co(None, b0.len()); }
        if self.v0.is_empty() || (t == 0 && m.is_empty() && t0 == 0 && m0.is_empty()) {
            // bộ gõ gửi trọn từ một lần thì dấu coi như bấm cuối
            let mut r = b.clone(); if self.v == ['ư'] { return vec!['w']; } for k in &m { let k = self.phim_mu(&b, *k, hoa); r.push(k); } if t > 0 { let k = self.phim_dau(&b, t, hoa); r.push(k); } return r;
        }
        if t == t0 && m == m0 && b.len() >= b0.len() { return co(None, b0.len()); }
        if t == 0 && m.is_empty() {
            // bộ gõ trả lại nguyên phím (từ không có trong tiếng Việt), hoặc bấm dấu hai lần để bỏ dấu
            // sin22, O11: bấm số hai lần thì bộ gõ chỉ để lại một số, nhưng người dùng cần cả hai
            if self.chac != Some(false) && self.v == r0 && r0.last().is_some_and(|k| k.is_ascii_digit()) { let mut r = r0; r.extend(self.v.last()); self.doi = true; return r; }
            // đoán F hay số 2 mà bộ gõ trả lại phím thật thì theo phím thật
            if self.chac.is_none() && hoa && t0 == 2 && r0.len() == b0.len() + 1 && matches!(r0.last(), Some('F' | '2')) && self.v.starts_with(&b0) && matches!(self.v.get(b0.len()), Some('F' | '2')) { self.vni = self.v[b0.len()] == '2'; return self.v.clone(); }
            let dau = |a: &[char], b: &[char]| a.len() >= b.len() && a.iter().zip(b).all(|(x, y)| x.eq_ignore_ascii_case(y)); if dau(&self.v, &r0) || dau(&r0, &self.v) { return self.v.clone(); }
            if b.starts_with(&b0) && b.len() > b0.len() { let k = b[b0.len()]; return if r0.last() == Some(&k) { co(None, b0.len() + 1) } else { co(None, b0.len()) }; } return b;
        }
        let k = if t != t0 && t > 0 { Some(self.phim_dau(&b0, t, hoa)) } else if t < t0 && t == 0 { None } else { m.iter().find(|k| m.iter().filter(|q| q == k).count() > m0.iter().filter(|q| q == k).count()).map(|k| self.phim_mu(&b0, *k, hoa)) };
        co(k, b0.len())
    }
    /// Một ký tự vừa tới lúc `ms`. Trả về các phím của cả từ đang nhập để đặt lại từ đầu từ; `None` là phím này không thuộc từ nào.
    /// `hoa`: công thức hóa học, chữ cái sau thường là chữ hoa.
    pub fn nhan(&mut self, c: char, ms: u32, hoa: bool) -> Option<String> {
        if c == '\u{8}' {
            if self.v.is_empty() { return None; } if self.xoa == 0 { self.v0 = self.v.clone(); self.r0 = self.r.clone(); }
            self.xoa += 1; self.luc = ms; self.v.pop(); self.r.pop(); if self.v.is_empty() { self.r.clear(); } else if self.ten && self.v.iter().all(|c| c.is_ascii()) { self.r = self.v.clone(); } else if self.ten && self.viet() { self.r = self.phim_lai(); } return Some(self.r.iter().collect());
        }
        let roi = matches!(c, '\u{300}' | '\u{301}' | '\u{303}' | '\u{309}' | '\u{323}' | '\u{302}' | '\u{306}' | '\u{31b}'); if !(c.is_alphanumeric() || (roi && self.dang())) { self.het(); return None; }
        // Telex đổi phím [ ] thành ơ ư mà không gửi phím xóa trước
        if (hoa || self.ten) && matches!(c, 'ơ' | 'ư') && (self.xoa == 0 || ms.wrapping_sub(self.luc) > LIEN) { self.xoa = 0; self.v.push(c); self.r.push(if c == 'ơ' { '[' } else { ']' }); self.v0 = self.v.clone(); self.r0 = self.r.clone(); return Some(self.r.iter().collect()); }
        // người dùng tự xóa rồi nhập tiếp: phần còn lại là gốc mới
        if self.xoa > 0 && ms.wrapping_sub(self.luc) > LIEN { self.v0 = self.v.clone(); self.r0 = self.r.clone(); } self.xoa = 0;
        if std::mem::take(&mut self.doi) && ms.wrapping_sub(self.lc) > LIEN / 2 { self.v0 = self.v.clone(); self.r0 = self.r.clone(); } self.lc = ms;
        // chữ số tới nguyên vẹn sau một từ bỏ dấu được thì không phải kiểu VNI
        if self.chac.is_none() && matches!(c, '1'..='5') && self.v == self.r && self.v0 != self.v && ["sin", "tan", "a", "e", "y", "o"].contains(&self.chu().to_ascii_lowercase().as_str()) { self.vni = false; }
        if roi { let s: String = self.v.iter().chain([&c]).collect(); self.v = crate::chu::compose(&s).chars().collect(); } else { self.v.push(c); } self.r = self.suy(hoa); Some(self.r.iter().collect())
    }
}

/// Từ đọc được thành công thức: 2Na, CaF2, SO4. `so1`: chấp nhận số 1 đứng riêng (mã SMILES có C1, O1).
fn doc_duoc(w: &str, so1: bool) -> bool {
    let c: Vec<char> = w.strip_suffix('v').unwrap_or(w).chars().collect(); let mut i = 0; while i < c.len() && c[i].is_ascii_digit() { i += 1; } if i == c.len() { return true; }
    while i < c.len() {
        if !c[i].is_ascii_uppercase() { return false; } let hai = c.get(i + 1).filter(|q| q.is_ascii_lowercase()).map(|q| format!("{}{q}", c[i]));
        i += match hai { Some(h) => { if crate::nguyento::tim(&h).is_none() { return false; } 2 } None => { if crate::nguyento::tim(&c[i].to_string()).is_none() { return false; } 1 } };
        let d = i; while i < c.len() && c[i].is_ascii_digit() { i += 1; } if i > d && (c[d] == '0' || (!so1 && i == d + 1 && c[d] == '1')) { return false; }
    } true
}
/// Kết quả của một phím ở ô công thức: từ đang nhập, và cách đọc kia nếu chưa rõ người dùng bấm gì (NaF hay Na2).
#[derive(Clone, Debug, PartialEq)]
pub struct Doc { pub tu: String, pub kia: Option<String> }
/// Ô công thức hóa học: suy song song theo Telex và theo VNI. Biết kiểu gõ thì lấy đúng kiểu đó;
/// chưa biết mà cả hai cách đọc đều là công thức thì báo để hỏi người dùng, không tự chọn.
#[derive(Clone, Debug)]
pub struct Go { pub doan: Tu, /// như `doan` nhưng luôn coi là công thức, dùng cho công thức nhập ở ô tên chất
    ct: Tu, t: Tu, v: Tu, /// kiểu gõ đã biết; `may`: do máy cho biết (UniKey đang chạy), không phải do người dùng chọn
    pub kieu: Option<bool>, pub may: bool, luc: u32 }
impl Go {
    pub fn moi(vni: bool, kieu: Option<bool>, may: bool) -> Go { let m = |k: bool| Tu { vni: k, chac: Some(k), ..Default::default() }; Go { doan: Tu::moi(kieu.unwrap_or(vni)), ct: Tu::moi(vni), t: m(false), v: m(true), kieu, may, luc: 0 } }
    pub fn het(&mut self) { self.doan.het(); self.ct.het(); self.t.het(); self.v.het(); }
    pub fn ten(&mut self, k: bool) { self.doan.ten = k; self.t.ten = k; self.v.ten = k; }
    /// Bấm dấu cách mà từ lạ thì bộ gõ trả lại nguyên phím rồi mới gửi dấu cách: KIO3 không phải là bấm số 3 hai lần.
    /// Trả về từ đã sửa để ghi lại.
    pub fn tra_lai(&mut self, c: char, ms: u32) -> Option<String> {
        if c.is_alphanumeric() || c == '\u{8}' || !self.v.doi || self.kieu == Some(false) || ms.wrapping_sub(self.v.lc) > LIEN / 2 { return None; } self.v.doi = false; self.v.r.pop(); Some(self.v.v.iter().collect())
    }
    /// Như `Tu::nhan`, cho ô công thức (`hoa`) và ô tên chất.
    pub fn nhan(&mut self, c: char, ms: u32, hoa: bool) -> Option<Doc> {
        // phím dấu của kiểu này tới nguyên vẹn ngay sau chữ đang có dấu thì bộ gõ đang ở kiểu kia
        let x = &self.doan; if x.xoa == 0 || ms.wrapping_sub(x.luc) > LIEN { if x.v.last().is_some_and(|c| !c.is_ascii() && split(*c).is_some_and(|q| q.2 > 0)) && ms.wrapping_sub(self.luc) > LIEN / 2 { match c { '1'..='5' => { self.kieu = Some(false); self.may = false; } 's' | 'f' | 'r' | 'x' | 'j' | 'S' | 'F' | 'R' | 'X' | 'J' => { self.kieu = Some(true); self.may = false; } _ => {} } } }
        self.luc = ms; let ct = self.ct.nhan(c, ms, true); let (d, t, v) = (self.doan.nhan(c, ms, hoa), self.t.nhan(c, ms, hoa), self.v.nhan(c, ms, hoa)); let (d, t, v) = (d?, t?, v?);
        let ten = self.doan.ten; if ten && self.doan.viet() { return Some(Doc { tu: self.doan.chu(), kia: None }); } if !ten && self.viet_hoa().is_some() && t != v { return Some(Doc { tu: if self.kieu == Some(true) { v } else { t }, kia: None }); }
        let sua = |r: String| if ten { r.replace('đ', "dd").replace('Đ', "DD") } else { r }; let (d, t, v) = (sua(d), sua(t), sua(v)); if t == v { return Some(Doc { tu: t, kia: None }); }
        let (mut a, mut b) = (doc_duoc(&t, ten), doc_duoc(&v, ten)); if ten && a && b && doc_duoc(&v, false) { a = doc_duoc(&t, false); b = true; }
        if let Some(k) = self.kieu { if self.may || a == b || if k { b } else { a } { return Some(Doc { tu: if k { v } else { t }, kia: None }); } self.kieu = None; }
        Some(match (a, b) { (true, false) => Doc { tu: t, kia: None }, (false, true) => { let hoi = ten && t.chars().all(|c| c.is_ascii_alphabetic()); Doc { tu: v, kia: hoi.then_some(t) } }, (true, true) => { let d = ct.unwrap_or(d); if t == "Ir" || (ten && !doc_duoc(&v, false)) || (d != t && d != v) { Doc { tu: v, kia: Some(t) } } else { Doc { tu: d, kia: None } } }, _ => Doc { tu: d, kia: None } })
    }
    /// Trong hai cách đọc, `a` có phải là cách của VNI: có nhiều chữ số hơn.
    pub fn la_vni(a: &str, b: &str) -> bool { let n = |s: &str| s.chars().filter(|c| c.is_ascii_digit()).count(); n(a) > n(b) }
    /// Từ đang nhập là chữ tiếng Việt trong ô số liệu Hóa.
    pub fn viet_hoa(&self) -> Option<String> { self.doan.chu_hoa() }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Bộ gõ giả: từ các phím của một từ ra chữ hiện trên màn, theo cách của UniKey.
    fn hien(k: &str, vni: bool, kiem: bool) -> String {
        let (mut o, mut t, mut bo) = (String::new(), 0usize, false); let goc = |c: char| matches!(c, 'a' | 'e' | 'i' | 'o' | 'u' | 'y' | 'A' | 'E' | 'I' | 'O' | 'U' | 'Y');
        let dat = |o: &str, t: usize| -> String { let v: Vec<char> = o.chars().collect(); let i = v.iter().position(|c| split(*c).is_some_and(|q| goc(q.0))).unwrap_or(0); let j = if v.get(i + 1).is_some_and(|c| goc(*c)) && v.len() > i + 2 { i + 1 } else { i }; v.iter().enumerate().map(|(k, c)| if k == j && t > 0 { crate::chu::compose(&format!("{c}{}", ['\u{301}', '\u{300}', '\u{309}', '\u{303}', '\u{323}'][t - 1])) } else { c.to_string() }).collect() };
        for c in k.chars() {
            let d = if vni { c.to_digit(10).filter(|d| (1..=5).contains(d)).map(|d| d as usize) } else { "sfrxj".find(c.to_ascii_lowercase()).map(|i| i + 1) }; let co = o.chars().any(|c| split(c).is_some_and(|q| goc(q.0)));
            if let (Some(d), true, false) = (d, co, bo) { if t == d { t = 0; bo = true; o.push(c); } else { t = d; } continue; }
            if !bo { if let Some(l) = o.chars().last() { let mu = if vni { match (l, c) { ('a' | 'e' | 'o', '6') => Some('\u{302}'), ('o' | 'u', '7') => Some('\u{31b}'), ('a', '8') => Some('\u{306}'), _ => None } } else { match (l.to_ascii_lowercase(), c.to_ascii_lowercase()) { ('a', 'a') | ('e', 'e') | ('o', 'o') => Some('\u{302}'), ('o' | 'u', 'w') => Some('\u{31b}'), ('a', 'w') => Some('\u{306}'), _ => None } }; if let Some(m) = mu { o.pop(); o += &crate::chu::compose(&format!("{l}{m}")); continue; } } }
            o.push(c);
            // kiểm tra chính tả: từ quá lạ thì trả nguyên phím
            if kiem && o.chars().count() > 4 { return k.into(); }
        }
        dat(&o, t)
    }
    /// Bấm các phím qua bộ gõ giả, trả về chuỗi mà ô nhập hiểu được.
    fn qua(k: &str, vni: bool, kiem: bool, nho: &mut Tu, hoa: bool) -> String {
        let mut o = String::new(); let (mut tu, mut cu) = (String::new(), String::new()); let mut dau = 0; let mut ms = 0u32;
        for c in k.chars() { ms += 120; if !c.is_ascii_alphanumeric() { tu.clear(); cu.clear(); } let mut gui = vec![]; if c.is_ascii_alphanumeric() { tu.push(c); let m = hien(&tu, vni, kiem); let n = m.chars().zip(cu.chars()).take_while(|(a, b)| a == b).count(); for _ in n..cu.chars().count() { gui.push('\u{8}'); } gui.extend(m.chars().skip(n)); cu = m; } else { gui.push(c); }
            for g in gui { ms += 1; if !nho.dang() { dau = o.len(); } match nho.nhan(g, ms, hoa) { Some(r) => { o.truncate(dau); o += &r; } None => o.push(g) } } }
        o
    }
    #[test] fn formulas_survive_the_vietnamese_keyboard() {
        assert_eq!((hien("cosx", false, false), hien("sinx", false, false), hien("sin2", true, false)), ("cõ".into(), "sĩn".into(), "sìn".into()));
        for k in ["y=cosx", "y=sinx", "y=tanx+cotx", "y=sin2x-cos2x", "y=xsinx", "y=log(x+1)", "y=lnx/x", "y=x^2-3x+2", "y=ax^2+bx+c", "y=e^x", "y=exp(x)", "y=sqrt(x+1)", "y=cos^2x", "y=2cosxsinx", "y=sinxcosx", "y=tanxtanx", "y=sin(x)cos(x)", "max(x)", "yx+xy", "log_2x", "y=abs(x-1)", "x+y<=4", "y=xcos3x", "y=cosx/sinx"] { for kiem in [false, true] {
            assert_eq!(qua(k, false, kiem, &mut Tu::default(), false), k, "Telex, kiểm tra chính tả {kiem}"); } }
        for k in ["y=cosx", "y=sinx", "y=sin2x-cos2x", "y=x^2-3x+2", "y=tan3x", "y=tan5x", "y=sin22x", "y=sin11x+a33", "y=sin2x+tan4x", "y=e2", "y=log2", "y=sin2x+a1"] { assert_eq!(qua(k, true, false, &mut Tu::default(), false), k, "VNI"); }
        for k in ["FeS+O2", "CaSO4", "CuSO4+NaOH"] { assert_eq!(qua(k, false, false, &mut Tu::default(), true), k); } for k in ["CO2+H2O", "Fe2O3+CO", "FeSO4", "NaNO3"] { assert_eq!(qua(k, true, false, &mut Tu::default(), true), k); }
    }
    #[test] fn words_keep_their_marks_but_names_do_not() {
        let q = |k: &str, vni: bool| { let mut n = Tu::moi(vni); let mut o = String::new(); let mut cu = String::new(); let mut ms = 0; for i in 1..=k.len() { ms += 120; let m = hien(&k[..i], vni, false); let g = m.chars().zip(cu.chars()).take_while(|(a, b)| a == b).count(); for _ in g..cu.chars().count() { n.nhan('\u{8}', ms, false); } for c in m.chars().skip(g) { n.nhan(c, ms, false); } cu = m; o = n.chu_toan(); } o };
        for (k, v, w) in [("gosc", false, "góc"), ("go1c", true, "góc"), ("AS", false, "AS"), ("SAX", false, "SAX"), ("A1", true, "A1"), ("ax", false, "ax"), ("y2", true, "y2"), ("asp", false, "áp"), ("AB", false, "AB")] { assert_eq!(q(k, v), w, "{k}"); }
    }
    /// Bấm `k` qua bộ gõ giả vào ô công thức; trả về chữ trong ô và các chỗ phải hỏi lại.
    fn bam(k: &str, vni: bool, kiem: bool, kieu: Option<bool>, ten: bool) -> (String, Vec<String>) {
        let mut n = Go::moi(false, kieu, kieu.is_some()); n.ten(ten); let (mut o, mut hoi) = (String::new(), vec![]); let (mut tu, mut cu) = (String::new(), String::new()); let (mut dau, mut ms) = (0, 0u32); let mut kia = None;
        for c in k.chars() { ms += 120; let mut gui = vec![]; if c.is_ascii_alphanumeric() { tu.push(c); let m = hien(&tu, vni, kiem); let q = m.chars().zip(cu.chars()).take_while(|(a, b)| a == b).count(); for _ in q..cu.chars().count() { gui.push('\u{8}'); } gui.extend(m.chars().skip(q)); cu = m; } else {
                // từ lạ: trả lại nguyên phím trước dấu cách
                if kiem && tu.len() > 3 && cu != tu { let q = tu.chars().zip(cu.chars()).take_while(|(a, b)| a == b).count(); for _ in q..cu.chars().count() { gui.push('\u{8}'); } gui.extend(tu.chars().skip(q)); } tu.clear(); cu.clear(); gui.push(c); }
            for g in gui { ms += 1; if let Some(w) = n.tra_lai(g, ms) { o.truncate(dau); o += &w; } if !g.is_alphanumeric() && g != '\u{8}' { hoi.extend(kia.take()); } if !n.doan.dang() { dau = o.len(); } match n.nhan(g, ms, !ten) { Some(r) => { o.truncate(dau); o += &r.tu; kia = r.kia; } None => o.push(g) } } }
        hoi.extend(kia); (o.trim_end().into(), hoi)
    }
    const DE_DINH: &[&str] = &["NaF", "LiF", "KF", "HF", "CaF2", "BaF2", "AgF", "AlF3", "FeF3", "FeS", "FeS2", "CaS", "Na2S", "As", "As2O3", "Cs", "Os", "Xe", "XeF2", "XeF4", "Ar", "Er", "Ir", "Na2SO4", "Fe2O3", "Fe3O4", "Al2O3", "CO2", "SO2", "SO3", "NO2", "N2O5", "H2SO4", "NaNO3", "Ca2", "NaBr", "CaBr2", "FeBr3", "AlBr3", "KIO3", "HIO4", "OF2", "SOF2", "NaOH", "CH3COOH", "CH3COONa", "HCOOH", "C6H12O6", "C12H22O11", "KMnO4", "K2Cr2O7", "P2O5", "TiO2", "SiO2", "BeF2", "I2", "I3", "COS", "NaAsO2", "GaAs", "Li2O", "Li2S", "NiS", "CoS", "CoF3", "UF6", "UO2F2"];
    #[test] fn biet_kieu_go_thi_dung_het() {
        let mut sai = vec![]; for k in DE_DINH { for (vni, kiem) in [(false, false), (false, true), (true, false), (true, true)] { for ten in [false, true] { let q = bam(&format!("{k} "), vni, kiem, Some(vni), ten); if q != (k.to_string(), vec![]) { sai.push(format!("{k} vni {vni} kiem {kiem} ten {ten}: {q:?}")); } } } } assert!(sai.is_empty(), "{} {sai:#?}", sai.len());
    }
    /// Chưa biết kiểu gõ: hoặc ra đúng, hoặc phải hỏi và một trong hai cách đọc là đúng.
    #[test] fn chua_biet_kieu_go_thi_khong_sai_ma_im() {
        let mut sai = vec![]; for k in DE_DINH { for (vni, kiem) in [(false, false), (false, true), (true, false), (true, true)] { for ten in [false, true] { let (o, hoi) = bam(&format!("{k} "), vni, kiem, None, ten); if o != *k && !hoi.iter().any(|h| h == k) { sai.push(format!("{k} vni {vni} kiem {kiem} ten {ten}: {o} {hoi:?}")); } } } } assert!(sai.is_empty(), "{} {sai:#?}", sai.len());
        assert_eq!(bam("NaF", false, false, None, false), ("NaF".into(), vec![])); assert_eq!(bam("Ir", false, false, None, false).1.len(), 1); assert_eq!(bam("NaF", false, false, Some(false), false), ("NaF".into(), vec![]));
    }
    #[test] fn ten_chat_khi_biet_hay_chua_biet_kieu_go() {
        let ds: Vec<String> = crate::huuco::CHAT.iter().flat_map(|c| [c.0, c.1]).chain(crate::hopchat::POLYMER.iter().flat_map(|c| [c.0, c.1])).filter(|t| t.is_ascii()).flat_map(|t| [t.to_string(), t.to_lowercase()]).collect(); let mut sai = vec![];
        for k in &ds { for (vni, kiem) in [(false, false), (false, true), (true, false)] { for kieu in [None, Some(vni)] { let (q, hoi) = bam(k, vni, kiem, kieu, true); let ten = |s: &str| crate::hopchat::ten(s); if q != *k && !hoi.iter().any(|h| k.contains(h.as_str())) && (ten(&q) != ten(k) || ten(k).is_none()) { sai.push(format!("{k} -> {q} vni {vni} {kiem} {kieu:?}")); } } } } assert!(sai.is_empty(), "{} {:#?}", sai.len(), sai);
    }
    #[test] fn chemistry_boxes_keep_vietnamese_words() {
        let q = |k: &str, vni: bool| { let mut n = Tu::moi(vni); let mut o = String::new(); let mut cu = String::new(); let mut ms = 0; for i in (1..=k.len()).filter(|&i| k.is_char_boundary(i)) { ms += 120; let m = hien(&k[..i], vni, false); let g = m.chars().zip(cu.chars()).take_while(|(a, b)| a == b).count(); let mut r = None; for _ in g..cu.chars().count() { r = n.nhan('\u{8}', ms, true); } for c in m.chars().skip(g) { r = n.nhan(c, ms, true); } cu = m; o = n.chu_hoa().or(r).unwrap_or_default(); } o };
        for (k, v, w) in [("coongj", false, "cộng"), ("co6ng5", true, "cộng"), ("hoas", false, "hóa"), ("trij", false, "trị"), ("Soos", false, "Số"), ("So61", true, "Số"), ("Vex", false, "Vẽ"), ("oo", false, "ô"), ("hinhf", false, "hình"), ("Theem", false, "Thêm"), ("Bowts", false, "Bớt"), ("đooi", false, "đôi"), ("Đaij", false, "Đại"),
            ("CO2", true, "CO2"), ("Ca2", true, "Ca2"), ("Na", false, "Na"), ("As", false, "As"), ("Ar", false, "Ar"), ("Er", false, "Er"), ("O2", true, "O2"), ("CH4", true, "CH4"), ("C2H4", true, "C2H4"), ("BeCl2", true, "BeCl2"), ("SO3", true, "SO3")] { assert_eq!(q(k, v), w, "{k}"); }
    }
    #[test] fn ten_chat_qua_bo_go() {
        let ds = crate::huuco::CHAT.iter().flat_map(|c| [c.0, c.1]).chain(crate::hopchat::POLYMER.iter().flat_map(|c| [c.0, c.1])).filter(|t| t.is_ascii()).flat_map(|t| [t.to_string(), t.to_lowercase()]).chain(["C4H8O2", "CH3COOH", "C2H5OH", "CC(=O)O", "Gly-Ala-Val"].map(String::from));
        let mut sai = vec![]; for k in ds { for (vni, kiem) in [(false, false), (false, true), (true, false)] { let q = qua(&k, vni, kiem, &mut Tu { ten: true, ..Default::default() }, false); if q != k && (crate::hopchat::ten(&q) != crate::hopchat::ten(&k) || crate::hopchat::ten(&k).is_none()) { sai.push(format!("{k} -> {q} vni {vni} {kiem}")); } } } assert!(sai.is_empty(), "{} {:#?}", sai.len(), sai);
    }
    #[test] fn ten_viet_giu_dau() {
        // từng phím qua bộ gõ giả, lấy chữ hiện trong ô sau mỗi phím
        let q = |k: &str, vni: bool| { let mut n = Tu { ten: true, vni, ..Default::default() }; let mut o = vec![]; let mut cu = String::new(); let mut ms = 0; for i in 1..=k.len() { ms += 120; let m = hien(&k[..i], vni, false); let g = m.chars().zip(cu.chars()).take_while(|(a, b)| a == b).count();
            let mut r = None; for _ in g..cu.chars().count() { ms += 1; r = n.nhan('\u{8}', ms, false); } for c in m.chars().skip(g) { ms += 1; r = n.nhan(c, ms, false); } cu = m; o.push(n.chu_ten(r.unwrap())); } o };
        for (k, v, w) in [("tow", false, "tơ"), ("to7", true, "tơ"), ("nhuwaj", false, "nhựa"), ("goox", false, "gỗ"), ("mias", false, "mía"), ("mia1", true, "mía"), ("ddt", false, "ddt"), ("DDT", false, "DDT"), ("glycerol", false, "glycerol"), ("axit", false, "axit"), ("toluene", false, "toluene"), ("Rutin", false, "Rutin")] { assert_eq!(q(k, v).pop().unwrap(), w, "{k}"); }
        let mut n = Tu { ten: true, ..Default::default() }; let mut o = String::new(); for (c, ms) in [('D', 0), ('\u{8}', 100), ('Đ', 101), ('T', 200)] { o = n.nhan(c, ms, false).unwrap(); } assert_eq!(n.chu_ten(o), "DDT");
        // xóa bớt rồi nhập tiếp
        let mut n = Tu { ten: true, ..Default::default() }; let mut o = String::new(); let mut ms = 0; for (i, c) in "đường\u{8}\u{8}\u{8}ờng".chars().enumerate() { ms = i as u32 * 100; o = n.nhan(c, ms, false).unwrap(); } assert_eq!((n.chu_ten(o), ms), ("đường".into(), 1000));
        let mut n = Tu { ten: true, ..Default::default() }; let mut o = String::new(); for (i, c) in "đường\u{8}\u{8}\u{8}t".chars().enumerate() { o = n.nhan(c, i as u32 * 100, false).unwrap(); } assert_eq!(n.chu_ten(o), "dduwt");
        // tên không dấu thì lúc nào cũng hiện đúng phím đã bấm
        for c in crate::huuco::CHAT.iter().chain(crate::hopchat::POLYMER).chain(crate::hopchat::DUONG).chain(crate::hopchat::BEO) { for t in [c.0, c.1].iter().flat_map(|t| t.split(|c: char| !c.is_ascii_alphabetic())).filter(|t| t.len() > 2) { let v = q(t, false); if !["Pyrrole", "Caffeine"].contains(&t) { assert_eq!(v.last().unwrap(), t); } } }
    }
    #[test] fn ngoac_vuong_qua_telex() {
        let m = |v: &str| { let mut t = Tu::default(); let mut o = String::new(); for (i, c) in v.chars().enumerate() { if let Some(r) = t.nhan(c, i as u32 * 100, true) { o = r; } } o }; assert_eq!(m("ơCu"), "[Cu");
        let mut t = Tu::default(); let mut o = None; for (c, ms) in [('ơ', 0), ('C', 100), ('\u{8}', 200), ('\u{8}', 201), ('ở', 202), ('C', 203)] { o = t.nhan(c, ms, true); } assert_eq!(o.unwrap(), "[Cr");
    }
    /// Đổi kiểu gõ giữa chừng.
    #[test] fn switching_between_vni_and_telex() {
        for kiem in [false, true] { let mut n = Tu::moi(true);
            for (k, vni) in [("y=cosx+sinx", false), ("y=sin2x+tan4x", true), ("y=max(x)+tanx", false), ("y=tan3x", true), ("y=abs(x)-sinx", false), ("y=sin1+a4", true), ("y=sin2x+tanx", false), ("y=cosxsinx", false)] { assert_eq!(qua(k, vni, kiem, &mut n, false), k, "VNI {vni}"); n.het(); }
            for (k, vni) in [("Fe2O3+CO2", true), ("FeS+CuSO4", false), ("CO2+C12H22O11", true), ("CaS+O2", false)] { assert_eq!(qua(k, vni, false, &mut n, true), k, "VNI {vni}"); n.het(); } }
    }
    #[test] fn florua_va_bromua() {
        for cu in [false, true] { for kiem in [false, true] {
            for k in ["NaF", "LiF", "CaF2", "XeF2", "FeF3", "BaF2", "SiF4", "AlF3", "NaBr", "LiBr", "CaBr2", "FeBr3", "NaF+AgNO3", "NaCl", "FeS", "CaSO4"] { assert_eq!(qua(k, false, kiem, &mut Tu::moi(cu), true), k, "Telex {cu} {kiem}"); }
            for k in ["Na2O", "Na2SO4", "Li2O", "Na2CO3", "Ca2+", "Fe2O3", "CO2", "Al2O3", "Al2(SO4)3", "NaBr", "Fe2+", "O2", "O3"] { assert_eq!(qua(k, true, kiem, &mut Tu::moi(cu), true), k, "VNI {cu} {kiem}"); } } }
    }
    /// Quen bấm hai lần để bỏ dấu, tự xóa rồi nhập lại, và bộ gõ gửi trọn từ một lần.
    #[test] fn other_habits() {
        let mut n = Tu::default(); assert_eq!(qua("coss", false, false, &mut n, false), "cos"); n.het();
        let m = |v: &[(char, u32)]| { let mut t = Tu::default(); let mut o = None; for (c, ms) in v { o = t.nhan(*c, *ms, false); } o.unwrap() };
        let x = '\u{8}'; let sinx = [('s', 0), ('i', 100), ('n', 200), (x, 300), (x, 301), ('ĩ', 302), ('n', 303)]; assert_eq!(m(&sinx), "sinx");
        let mut v = sinx.to_vec(); v.push((x, 900)); assert_eq!(m(&v), "sin"); v.push(('2', 1200)); assert_eq!(m(&v[..]), "sin2");
        assert_eq!(m(&[('c', 0), ('o', 100), (x, 200), (x, 201), ('c', 202), ('ó', 203)]), "cos"); assert_eq!(m(&[('c', 0), ('ó', 1)]), "cos"); assert_eq!(m(&[('c', 0), ('o', 90), ('\u{301}', 180)]), "cos");
    }
}
