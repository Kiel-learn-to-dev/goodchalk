//! Ô soạn công thức: phân số, số mũ, căn, chỉ số nằm đúng chỗ ngay khi gõ. Không phụ thuộc Windows.
//! Ra vào bằng chuỗi một dòng như `y=((2x+1)/(x-1))`, nên nơi nào đọc được chuỗi là dùng được ô này.
//! Cú pháp chuỗi: `((a)/(b))`, `x^(n)`, `log_(a)`, `√(x)`, `√[n](x)`, `abs(x)`; ô còn trống là `□`.
type P = [f32; 2];
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Loai { Phan, Mu, Chi, Can, CanN, Tri }
use Loai::*;
#[derive(Clone, Debug, PartialEq)]
pub enum N { C(char), /// tên hàm, chữ đứng
    T(&'static str), B(Loai, Vec<Vec<N>>) }
use N::*;
const TEN: [&str; 14] = ["sin", "cos", "tan", "cot", "log", "exp", "ln", "lg", "max", "min", "lim", "sqrt", "abs", "pi"];

/// Chỗ con trỏ: dòng, đường đi vào các ô con (nút thứ mấy, ô con thứ mấy), và vị trí trong hàng.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Con { pub dong: usize, pub vao: Vec<(usize, usize)>, pub at: usize }
#[derive(Clone, Debug)]
pub struct Soan { pub d: Vec<Vec<N>>, pub con: Con, /// số dòng tối đa
    pub max: usize, /// giữ dấu cách, cho ô có cả chữ lẫn công thức
    pub cach: bool, /// vừa gom chữ sqrt, abs; và các ô mở bằng "sqrt(" đang chờ dấu đóng ngoặc
    vua: bool, kep: Vec<usize> }

fn dau(n: Option<&N>) -> bool { match n { None => true, Some(C(c)) => "+-*·:=<>≤≥≠([;,/→".contains(*c), _ => false } }
/// Số ngoặc mở chưa đóng trong một đoạn.
fn ho(r: &[N]) -> i32 { let mut k = 0; for n in r { match n { C('(' | '[' | '{') => k += 1, C(')' | ']' | '}') => k = (k - 1).max(0), _ => {} } } k }
/// Cả hàng nằm gọn trong một cặp ngoặc tròn.
fn goi(r: &[N]) -> bool { if r.len() < 2 || r[0] != C('(') || r[r.len() - 1] != C(')') { return false; } let mut k = 0; for (i, n) in r.iter().enumerate() { match n { C('(') => k += 1, C(')') => { k -= 1; if k == 0 { return i + 1 == r.len(); } } _ => {} } } false }
fn chuoi(r: &[N], con: bool) -> String {
    if r.is_empty() { return if con { "□".into() } else { String::new() }; } let mut o = String::new();
    for n in r { match n { C(c) => o.push(*c), T(t) => o += t, B(k, v) => { let s = |i: usize| chuoi(&v[i], true); o += &match k { Phan => format!("(({})/({}))", s(0), s(1)), Mu => format!("^({})", s(0)), Chi => format!("_({})", s(0)), Can => format!("√({})", s(0)), CanN => format!("√[{}]({})", s(0), s(1)), Tri => format!("abs({})", s(0)) } } } }
    let k = r.iter().fold(0, |k, n| match n { C('(') => k + 1, C(')') => (k - 1).max(0), _ => k }); for _ in 0..k { o.push(')'); } o
}

impl Soan {
    pub fn new(t: &str, max: usize) -> Soan { let mut s = Soan { d: vec![vec![]], con: Con::default(), max: max.max(1), cach: false, vua: false, kep: vec![] }; s.nap(t); s }
    /// Ô có cả chữ, ví dụ `d: qua A, B`.
    pub fn co_chu(t: &str, max: usize) -> Soan { let mut s = Soan { cach: true, ..Soan::new("", max) }; s.nap(t); s }
    pub fn chuoi(&self) -> String { self.d.iter().map(|r| chuoi(r, false)).collect::<Vec<_>>().join("\n") }
    /// Đưa con trỏ tới ô trống đầu tiên nếu còn.
    pub fn trong(&mut self) -> bool { let t = self.thu_tu().into_iter().find(|c| !c.vao.is_empty() && self.hang(c).is_empty()); match t { Some(c) => { self.con = c; true } None => false } }
    fn hang(&self, c: &Con) -> &Vec<N> { let mut r = &self.d[c.dong]; for (i, k) in &c.vao { let B(_, v) = &r[*i] else { unreachable!() }; r = &v[*k]; } r }
    fn sua(&mut self) -> &mut Vec<N> { let mut r = &mut self.d[self.con.dong]; for (i, k) in &self.con.vao { let B(_, v) = &mut r[*i] else { unreachable!() }; r = &mut v[*k]; } r }
    /// Loại ô đang đứng và ô con thứ mấy.
    fn o(&self) -> Option<(Loai, usize)> { let mut c = self.con.clone(); let (i, k) = c.vao.pop()?; match &self.hang(&c)[i] { B(l, _) => Some((*l, k)), _ => None } }
    fn ra(&mut self) { if let Some((i, _)) = self.con.vao.last().copied() { let r = self.sua(); if goi(r) { r.pop(); r.remove(0); } self.con.vao.pop(); self.con.at = i + 1; } }
    fn them(&mut self, n: N) { let at = self.con.at; self.sua().insert(at, n); self.con.at += 1; }
    fn cuoi_hang(&self) -> bool { self.con.at == self.hang(&self.con).len() }
    fn truoc(&self) -> &[N] { &self.hang(&self.con)[..self.con.at] }
    fn mo(&mut self, l: Loai, v: Vec<Vec<N>>, k: usize) { let i = self.con.at; let n = v[k].len(); self.them(B(l, v)); self.con.vao.push((i, k)); self.con.at = n; }

    /// Mọi chỗ đứng được của con trỏ, theo thứ tự đọc.
    pub fn thu_tu(&self) -> Vec<Con> {
        fn di(r: &[N], c: &Con, o: &mut Vec<Con>) { for i in 0..=r.len() { o.push(Con { at: i, ..c.clone() }); if let Some(B(_, v)) = r.get(i) { for (k, q) in v.iter().enumerate() { let mut d = c.clone(); d.vao.push((i, k)); di(q, &d, o); } } } }
        let mut o = vec![]; for (i, r) in self.d.iter().enumerate() { di(r, &Con { dong: i, ..Default::default() }, &mut o); } o
    }
    pub fn dich(&mut self, k: i32) {
        if k > 0 && self.cuoi_hang() && self.o().is_some_and(|o| !matches!(o, (Phan | CanN, 0))) { return self.ra(); }
        let v = self.thu_tu(); if let Some(i) = v.iter().position(|c| *c == self.con) { self.con = v[(i as i32 + k).clamp(0, v.len() as i32 - 1) as usize].clone(); }
    }
    pub fn dau_dong(&mut self) { self.con.vao.clear(); self.con.at = 0; }
    pub fn cuoi_dong(&mut self) { self.con.vao.clear(); self.con.at = self.d[self.con.dong].len(); }
    /// Lên, xuống: chỗ gần nhất nằm hẳn phía trên hay phía dưới. Hình có thể cũ hơn chữ vài phím, nên chỉ nhận chỗ còn tồn tại.
    pub fn len_xuong(&mut self, h: &Hinh, xuong: bool) {
        let Some(m) = h.cho.iter().find(|s| s.con == self.con) else { return }; let y = |s: &Cho| (s.y0 + s.y1) / 2.0; let e = (m.y1 - m.y0) * 0.35;
        let v = self.thu_tu(); if let Some(s) = h.cho.iter().filter(|s| v.contains(&s.con)).filter(|s| if xuong { y(s) > y(m) + e } else { y(s) < y(m) - e }).min_by(|a, b| { let g = |s: &Cho| (s.x - m.x).abs() + 2.0 * (y(s) - y(m)).abs(); g(a).total_cmp(&g(b)) }) { self.con = s.con.clone(); }
    }
    pub fn cham(&mut self, h: &Hinh, p: P) { let g = |s: &Cho| (s.x - p[0]).abs() + 3.0 * (s.y0 - p[1]).max(p[1] - s.y1).max(0.0) + (s.y1 - s.y0) * 0.02; let v = self.thu_tu(); if let Some(s) = h.cho.iter().filter(|s| v.contains(&s.con)).min_by(|a, b| g(a).total_cmp(&g(b))) { self.con = s.con.clone(); } }

    pub fn xoa(&mut self) {
        let at = self.con.at;
        if at > 0 {
            let r = self.sua(); if let B(_, v) = &r[at - 1] { if v.iter().all(|q| q.is_empty()) { r.remove(at - 1); self.con.at -= 1; } else { let k = v.iter().rposition(|q| !q.is_empty()).unwrap(); let n = v[k].len(); self.con.vao.push((at - 1, k)); self.con.at = n; } } else { r.remove(at - 1); self.con.at -= 1; }
        } else if let Some((i, k)) = self.con.vao.pop() {
            // đầu ô con: tháo ô ra, giữ lại những gì đã gõ
            let r = self.sua(); let B(_, v) = r.remove(i) else { return }; let n: usize = v[..k].iter().map(|q| q.len()).sum(); for (j, q) in v.into_iter().flatten().enumerate() { r.insert(i + j, q); } self.con.at = i + n;
        } else if self.con.dong > 0 { let r = self.d.remove(self.con.dong); self.con.dong -= 1; let q = &mut self.d[self.con.dong]; self.con.at = q.len(); q.extend(r); }
    }
    pub fn xoa_sau(&mut self) { let c = self.con.clone(); let v = self.thu_tu(); if let Some(n) = v.iter().position(|q| *q == c).and_then(|i| v.get(i + 1)) { self.con = n.clone(); if n.vao.len() > c.vao.len() { return; } self.xoa(); } }
    /// Xuống dòng; trả về false nếu đã đủ số dòng.
    pub fn xuong_dong(&mut self) -> bool { if self.d.len() >= self.max { return false; } while !self.con.vao.is_empty() { self.ra(); } let at = self.con.at; let q = self.sua().split_off(at); self.con.dong += 1; self.con.at = 0; self.d.insert(self.con.dong, q); true }

    /// Tử số của dấu chia vừa gõ: lùi tới phép cộng, trừ, dấu bằng hay ngoặc mở gần nhất.
    fn chia(&mut self) {
        let at = self.con.at; let r = self.sua(); let mut j = at; while j > 0 { match &r[j - 1] { C(')' | ']') => { let mut k = 0; let mut i = j; while i > 0 { i -= 1; match r[i] { C(')' | ']') => k += 1, C('(' | '[') => { k -= 1; if k == 0 { break; } } _ => {} } } if k != 0 { break; } j = i; } C('|') => match r[..j - 1].iter().rposition(|n| *n == C('|')) { Some(i) => j = i, None => break }, C(c) if "+-=<>≤≥≠;([{*:→ ".contains(*c) => break, _ => j -= 1 } }
        let mut t: Vec<N> = r.drain(j..at).collect(); if goi(&t) { t.pop(); t.remove(0); } self.con.at = j; let k = !t.is_empty() as usize; self.mo(Phan, vec![t, vec![]], k); if k == 1 { self.con.at = 0; }
    }
    fn ra_mu(&mut self) { if matches!(self.o(), Some((Mu | Chi, _))) && self.cuoi_hang() && ho(self.truoc()) == 0 && !dau(self.truoc().last()) { self.ra(); } }
    /// Gom chữ rời thành tên hàm.
    fn gom(&mut self) {
        let at = self.con.at; let r = self.sua(); let s: String = r[..at].iter().rev().take(4).map_while(|n| if let C(c) = n { Some(*c) } else { None }).collect::<Vec<_>>().into_iter().rev().collect();
        if let Some(t) = TEN.iter().find(|t| s.ends_with(**t)) { let n = t.len(); r.drain(at - n..at); self.con.at -= n; self.vua = matches!(*t, "sqrt" | "abs"); match *t { "sqrt" => self.mo(Can, vec![vec![]], 0), "abs" => self.mo(Tri, vec![vec![]], 0), "pi" => self.them(C('π')), t => self.them(T(t)) } }
    }
    /// Một phím: chữ thường, hoặc phím mẫu trên bàn phím nhỏ (xem `mau`).
    pub fn go(&mut self, c: char) {
        if self.d.iter().map(|r| chuoi(r, false).len()).sum::<usize>() > 500 || self.con.vao.len() > 12 { return; }
        let c = match c { '−' | '–' => '-', '×' | '·' => '*', '÷' => '/', 'ⁿ' => '^', c => c }; let vua = std::mem::take(&mut self.vua); let sau = self.con.vao.len(); self.kep.retain(|k| *k <= sau);
        // sqrt(x)+1: cặp ngoặc này là ranh giới của căn, không phải một phần biểu thức
        if c == '(' && vua && matches!(self.o(), Some((Can | Tri, 0))) && self.hang(&self.con).is_empty() { self.kep.retain(|k| *k < sau); self.kep.push(sau); return; }
        if let (')', Some(&k)) = (c, self.kep.last()) { while self.con.vao.len() > k && ho(self.truoc()) == 0 && self.cuoi_hang() { self.ra(); } if self.con.vao.len() == k && ho(self.truoc()) == 0 && self.cuoi_hang() { self.kep.pop(); self.ra(); return; } }
        match c {
            ' ' => if self.con.vao.is_empty() { if self.cach { self.them(C(' ')); } } else if matches!(self.o(), Some((Phan | CanN, 0))) { let (_, k) = self.con.vao.last_mut().unwrap(); *k = 1; self.con.at = self.hang(&self.con).len(); } else { self.ra() },
            // x^2/4 là (x^2)/4; muốn phân số nằm trong số mũ thì bấm phím phân số
            '/' => { self.ra_mu(); self.chia(); } 'Ⓕ' => self.chia(), '*' => { self.ra_mu(); self.them(C(c)); }
            '^' | 'Ⓟ' => { let at = self.con.at; if let Some(B(Mu, v)) = self.truoc().last() { let n = v[0].len(); self.con.vao.push((at - 1, 0)); self.con.at = n; } else { if matches!(self.truoc().last(), Some(B(Phan, _))) { let r = self.sua(); r.insert(at - 1, C('(')); r.insert(at + 1, C(')')); self.con.at += 2; } self.mo(Mu, vec![vec![]], 0); } }
            '²' | '³' => { self.go('^'); if self.hang(&self.con).is_empty() { self.them(C(if c == '²' { '2' } else { '3' })); } self.ra(); }
            '_' => self.mo(Chi, vec![vec![]], 0), '√' => self.mo(Can, vec![vec![]], 0), 'Ⓡ' => self.mo(CanN, vec![vec![], vec![]], 0), 'Ⓑ' => self.mo(Tri, vec![vec![]], 0),
            'Ⓛ' => { self.them(T("log")); self.mo(Chi, vec![vec![]], 0); } 'Ⓔ' => { self.them(C('e')); self.mo(Mu, vec![vec![]], 0); }
            'ⓢ' => self.them(T("sin")), 'ⓒ' => self.them(T("cos")), 'ⓣ' => self.them(T("tan")), 'ⓞ' => self.them(T("cot")), 'ⓛ' => self.them(T("ln")), 'ⓖ' => self.them(T("log")),
            '=' | '<' | '>' | '≤' | '≥' | ';' => {
                while ho(self.truoc()) == 0 && self.cuoi_hang() && !self.con.vao.is_empty() { self.ra(); }
                if c == '=' { if let Some(C(q @ ('<' | '>'))) = self.truoc().last().cloned() { let at = self.con.at; self.sua()[at - 1] = C(if q == '<' { '≤' } else { '≥' }); return; } } self.them(C(c)); }
            '+' | '-' => { self.ra_mu();
                // x²/25+y²/9: phương trình đường thẳng, elip không có tổng ở mẫu, cần thì gõ ngoặc
                while self.cach && matches!(self.o(), Some((Phan, 1))) && self.cuoi_hang() && ho(self.truoc()) == 0 && !dau(self.truoc().last()) { self.ra(); } self.them(C(c)); }
            ')' | ']' => {
                while ho(self.truoc()) == 0 && self.cuoi_hang() && !self.con.vao.is_empty() { self.ra(); } self.them(C(c));
                // x^(n+1): ngoặc chỉ để gom, gõ xong thì bỏ ngoặc và ra khỏi số mũ
                if matches!(self.o(), Some((Mu | Chi, _))) && self.cuoi_hang() && goi(self.truoc()) { self.ra(); } }
            c if !c.is_control() => { if self.cach && matches!(c, ':' | ',') && matches!(self.o(), Some((Chi, _))) && self.cuoi_hang() { self.ra(); } self.them(C(c)); if c.is_ascii_lowercase() { self.gom(); } } _ => {}
        }
    }
    /// Đọc chuỗi một dòng: dấu chia, số mũ, căn chỉ ăn một thừa số như khi tính, không ở lại trong ô.
    pub fn nap(&mut self, t: &str) {
        let v: Vec<char> = t.chars().collect(); let mut i = 0;
        while i < v.len() {
            if v[i] == '\n' { if !self.xuong_dong() { break; } i += 1; continue; } if v[i].is_whitespace() && !self.cach || v[i] == '□' { i += 1; if v[i - 1] == '□' { if let Some((_, _)) = self.con.vao.last() { if self.hang(&self.con).is_empty() { self.them(C('(')); } } } continue; }
            let ten = TEN.iter().find(|t| v[i..].iter().take(t.len()).copied().eq(t.chars())).copied(); let c = v[i];
            // thừa số trong ô đã trọn thì ra ngoài trước khi gõ tiếp
            while let Some((l, k)) = self.o() { let r = self.hang(&self.con); if r.is_empty() || ho(r) > 0 || (l == CanN && k == 0) || matches!(r.last(), Some(T(_))) || *r == [C('-')] { break; } let so = r.iter().enumerate().all(|(i, n)| matches!(n, C(c) if c.is_ascii_digit() || *c == '.' || *c == ',' || (i == 0 && *c == '-'))); if (so && (c.is_ascii_digit() || c == '.' || c == ',')) || (matches!(c, '^' | '²' | '³') && l != Mu) || c == '_' { break; } self.ra(); }
            if c.is_whitespace() { i += 1; if self.con.vao.is_empty() { self.them(C(' ')); } continue; }
            if let Some(t) = ten { i += t.len(); match t { "sqrt" => self.mo(Can, vec![vec![]], 0), "abs" => self.mo(Tri, vec![vec![]], 0), "pi" => self.them(C('π')), t => self.them(T(t)) } continue; }
            i += 1; match c {
                '√' if v.get(i) == Some(&'[') => { i += 1; self.mo(CanN, vec![vec![], vec![]], 0); }
                ']' if matches!(self.o(), Some((CanN, 0))) && ho(self.truoc()) == 0 => { self.con.vao.last_mut().unwrap().1 = 1; self.con.at = 0; }
                ')' => { self.them(C(')')); let tron = self.o().is_some() && goi(self.truoc()); if tron { self.ra(); }
                    // ((a)/(b)) là một phân số, ngoặc ngoài không cần
                    let at = self.con.at; let r = self.sua(); if at >= 3 && r[at - 1] == C(')') && r[at - 3] == C('(') && matches!(r[at - 2], B(Phan, _)) && !matches!(at.checked_sub(4).map(|i| &r[i]), Some(B(..))) { r.remove(at - 1); r.remove(at - 3); self.con.at -= 2; if self.o().is_some() && self.hang(&self.con).len() == 1 { self.ra(); } } }
                '<' | '>' | '=' | '^' | '/' | '²' | '³' | '_' | '√' | '−' | '–' | '·' | '×' => self.go(c), c => self.them(C(c)) }
        }
        while !self.con.vao.is_empty() { self.ra(); }
    }
    pub fn xoa_het(&mut self) { self.d = vec![vec![]]; self.con = Con::default(); }
    /// Dán một chuỗi vào chỗ con trỏ.
    pub fn dan_vao(&mut self, t: &str) { let s = if self.cach { Soan::co_chu(t, self.max) } else { Soan::new(t, self.max) }; for (i, r) in s.d.into_iter().enumerate() { if i > 0 && !self.xuong_dong() { break; } let (at, n) = (self.con.at, r.len()); self.sua().splice(at..at, r); self.con.at += n; } }
    /// Khuôn vẽ lên mặt phím.
    pub fn mau(c: char) -> Option<Soan> { let mut s = Soan::new("", 1); match c { 'Ⓕ' | '√' | 'Ⓡ' | 'Ⓑ' | 'Ⓛ' | 'Ⓔ' | 'ⓢ' | 'ⓒ' | 'ⓣ' | 'ⓞ' | 'ⓛ' | 'ⓖ' => s.go(c), 'Ⓟ' => { s.go('x'); s.go('^'); } '²' => { s.go('x'); s.go(c); } 'a'..='z' | 'A'..='Z' | 'π' => s.go(c), _ => return None } Some(s) }
}

// ---- dàn trang ----
#[derive(Clone, Debug)]
pub enum Ve { /// chữ: chân chữ ở y, cỡ chữ, nghiêng
    Chu(f32, f32, f32, bool, String), Net(Vec<P>, f32), Trong([f32; 4]) }
#[derive(Clone, Debug)]
pub struct Cho { pub con: Con, pub x: f32, pub y0: f32, pub y1: f32 }
/// Hình đã dàn, gốc ở góc trên trái.
#[derive(Clone, Debug, Default)]
pub struct Hinh { pub w: f32, pub h: f32, pub ve: Vec<Ve>, pub cho: Vec<Cho>, /// chân chữ dòng đầu
    pub chan: f32 }
#[derive(Default)]
struct Hop { w: f32, a: f32, d: f32, ve: Vec<Ve>, cho: Vec<Cho> }
impl Hop {
    fn nhan(&mut self, o: Hop, x: f32, y: f32) {
        for v in o.ve { self.ve.push(match v { Ve::Chu(a, b, s, i, t) => Ve::Chu(a + x, b + y, s, i, t), Ve::Net(p, w) => Ve::Net(p.iter().map(|p| [p[0] + x, p[1] + y]).collect(), w), Ve::Trong(r) => Ve::Trong([r[0] + x, r[1] + y, r[2] + x, r[3] + y]) }); }
        for c in o.cho { self.cho.push(Cho { x: c.x + x, y0: c.y0 + y, y1: c.y1 + y, con: c.con }); }
    }
}
const CO: [f32; 4] = [1.0, 0.82, 0.64, 0.56];
type Do<'a> = &'a mut dyn FnMut(&str, f32, bool) -> f32;
fn cung(x0: f32, x1: f32, y0: f32, y1: f32) -> Vec<P> { (0..=14).map(|i| { let t = i as f32 / 14.0; let u = 2.0 * t - 1.0; [x1 + (x0 - x1) * (1.0 - u * u).sqrt().powf(0.8), y0 + (y1 - y0) * t] }).collect() }
/// Chữ nằm trong một từ (ba chữ cái trở lên, hoặc có dấu tiếng Việt) thì viết đứng.
fn tu(r: &[N], i: usize) -> bool { let ch = |n: &N| matches!(n, C(c) if c.is_alphabetic() && !c.is_uppercase()); if !ch(&r[i]) { return false; } let a = r[..i].iter().rev().take_while(|n| ch(n)).count(); let b = r[i..].iter().take_while(|n| ch(n)).count(); a + b >= 2 && (a + b > 2 || r[i - a..i + b].iter().any(|n| matches!(n, C(c) if !c.is_ascii()))) }
fn hang(r: &[N], lv: usize, em0: f32, c: &Con, m: Do) -> Hop {
    let em = em0 * CO[lv.min(3)]; let mut o = Hop { a: em * 0.74, d: em * 0.24, ..Default::default() }; let net = (em0 * 0.055).max(1.2);
    if r.is_empty() { if c.vao.is_empty() { o.cho.push(Cho { con: c.clone(), x: 0.0, y0: -o.a, y1: o.d }); o.w = 2.0; } else { o.w = em * 0.62; o.ve.push(Ve::Trong([em * 0.04, -em * 0.66, em * 0.58, em * 0.08])); o.cho.push(Cho { con: c.clone(), x: em * 0.31, y0: -em * 0.62, y1: em * 0.04 }); } return o; }
    // dàn các ô con trước để biết ngoặc phải cao tới đâu
    let mut con: Vec<Option<Hop>> = r.iter().enumerate().map(|(i, n)| { let B(k, v) = n else { return None }; let sub = |j: usize, l: usize, m: Do| { let mut d = c.clone(); d.vao.push((i, j)); d.at = 0; hang(&v[j], l, em0, &d, m) }; Some(match k {
        Phan => { let (a, b) = (sub(0, lv + 1, m), sub(1, lv + 1, m)); let w = a.w.max(b.w) + em * 0.24; let ax = em * 0.27; let g = em * 0.12; let mut h = Hop { w: w + em * 0.12, ..Default::default() }; let (ya, yb) = (-ax - g - a.d, -ax + g + b.a); h.a = a.a - ya; h.d = b.d + yb; let x = em * 0.06; let (xa, xb) = (x + (w - a.w) / 2.0, x + (w - b.w) / 2.0); h.nhan(a, xa, ya); h.nhan(b, xb, yb); h.ve.push(Ve::Net(vec![[x, -ax], [x + w, -ax]], net)); h }
        Mu | Chi => sub(0, if lv == 0 { 2 } else { 3 }, m),
        Can | CanN => { let b = sub(v.len() - 1, lv, m); let g = em * 0.12; let mut h = Hop { a: b.a + g + net, d: b.d, ..Default::default() }; let mut x = 0.0; if *k == CanN { let q = sub(0, 3, m); let w = q.w; h.nhan(q, 0.0, -em * 0.42); x = (w - em * 0.22).max(0.0); } let (t, y) = (-b.a - g, b.d - em * 0.04); let x1 = x + em * 0.58; h.w = x1 + b.w + em * 0.1; h.ve.push(Ve::Net(vec![[x, -em * 0.22], [x + em * 0.13, -em * 0.3], [x + em * 0.3, y], [x1 - em * 0.06, t], [x1 + b.w + em * 0.06, t]], net)); h.nhan(b, x1, 0.0); h }
        Tri => { let b = sub(0, lv, m); let g = em * 0.16; let (a, d) = (b.a + em * 0.06, b.d + em * 0.02); let w = b.w + 2.0 * g; let mut h = Hop { w: w + em * 0.08, a, d, ..Default::default() }; for x in [em * 0.06, w] { h.ve.push(Ve::Net(vec![[x, -a], [x, d]], net)); } h.nhan(b, g + em * 0.03, 0.0); h } }) }).collect();
    let (mut up, mut dn) = (vec![em * 0.74; r.len()], vec![em * 0.24; r.len()]); let mut raise = vec![0.0; r.len()];
    for i in 0..r.len() { if let (B(k, _), Some(h)) = (&r[i], &con[i]) { match k { Mu => { let p = if i > 0 { up[i - 1] } else { em * 0.74 }; let y = (p - em * 0.32).max(h.d + em * 0.25); raise[i] = -y; up[i] = y + h.a; dn[i] = 0.0; } Chi => { let y = h.a * 0.55 + if i > 0 { (dn[i - 1] - em * 0.24).max(0.0) } else { 0.0 }; raise[i] = y; up[i] = em * 0.5; dn[i] = y + h.d; } _ => { up[i] = h.a; dn[i] = h.d; } } } 
        // ngoặc đóng cao bằng thứ nó ôm, để số mũ đứng đúng chỗ
        if matches!(r[i], C(')' | ']' | '|')) { let q = if r[i] == C('|') { r[..i].iter().rposition(|n| *n == C('|')) } else { let mut k = 0; (0..=i).rev().find(|&j| { match r[j] { C(')' | ']') => k += 1, C('(' | '[') => k -= 1, _ => {} } k == 0 }) }; if let Some(j) = q { let (a, d) = (j..i).fold((em * 0.74, em * 0.24), |s, k| (f32::max(s.0, up[k]), f32::max(s.1, dn[k]))); up[i] = a; dn[i] = d; up[j] = a; dn[j] = d; } } }
    let mut x = 0.0; let (a, d) = (em * 0.74, em * 0.2); let cho = |o: &mut Hop, i: usize, x: f32| o.cho.push(Cho { con: Con { at: i, ..c.clone() }, x, y0: -a, y1: d }); cho(&mut o, 0, 0.0);
    for i in 0..r.len() {
        let prev = r[..i].iter().rev().find(|n| **n != C(' '));
        match &r[i] {
            C(' ') => x += em * if dau(prev) && prev != Some(&C(',')) || r.get(i + 1).is_some_and(|n| matches!(n, C('+' | '-' | '=' | '*' | '<' | '>' | '≤' | '≥'))) { 0.04 } else { 0.26 },
            C(ch) => { let hai = !dau(prev); let (l, g) = match ch { '+' | '-' | '*' | ':' if hai => (0.2, 0.2), '=' | '<' | '>' | '≤' | '≥' | '≠' | '→' => (0.26, 0.26), ';' => (0.02, 0.3), ',' => (0.0, 0.04), _ => (0.0, 0.0) }; x += l * em;
                let cao = up[i] > em * 0.9 || dn[i] > em * 0.4; if cao && "()[]|".contains(*ch) { let w = em * 0.3; let (y0, y1) = (-up[i], dn[i]); let (u, v) = (x + w * 0.2, x + w * 0.85); o.ve.push(Ve::Net(match ch { '(' => cung(u, v, y0, y1), ')' => cung(v, u, y0, y1), '[' => vec![[v, y0], [u, y0], [u, y1], [v, y1]], ']' => vec![[u, y0], [v, y0], [v, y1], [u, y1]], _ => vec![[x + w / 2.0, y0], [x + w / 2.0, y1]] }, net)); x += w; }
                else { let it = ch.is_ascii_alphabetic() && !tu(r, i); let s = match ch { '-' => "−".into(), '*' => "·".into(), c => c.to_string() }; let w = m(&s, em, it); o.ve.push(Ve::Chu(x, 0.0, em, it, s)); x += w + if it { em * 0.03 } else { 0.0 }; } x += g * em; }
            T(t) => { if !dau(prev) { x += em * 0.14; } let w = m(t, em, false); o.ve.push(Ve::Chu(x, 0.0, em, false, t.to_string())); x += w; if !matches!(r.get(i + 1), None | Some(C('(') | B(Mu | Chi, _))) { x += em * 0.15; } }
            B(k, _) => { let h = con[i].take().unwrap(); let w = h.w; o.nhan(h, x, raise[i]); x += w; if matches!(k, Mu | Chi) { x += em * 0.05; if matches!(prev, Some(T(_))) && !matches!(r.get(i + 1), None | Some(C('('))) { x += em * 0.12; } } }
        }
        o.a = o.a.max(up[i]); o.d = o.d.max(dn[i]); cho(&mut o, i + 1, x);
    }
    o.w = x.max(2.0); o
}
impl Soan {
    /// Dàn cả ô với cỡ chữ `em`; `m` đo bề rộng chữ.
    pub fn dan(&self, em: f32, m: Do) -> Hinh {
        let mut o = Hop::default(); let mut y = 0.0; let mut w = 0.0f32; let mut chan = 0.0;
        for (i, r) in self.d.iter().enumerate() { let h = hang(r, 0, em, &Con { dong: i, ..Default::default() }, m); let k = ((em * 1.35 - h.a - h.d) / 2.0).max(em * 0.06); y += k + h.a; if i == 0 { chan = y; } let d = h.d; w = w.max(h.w); o.nhan(h, 0.0, y); y += d + k; }
        Hinh { w, h: y, ve: o.ve, cho: o.cho, chan }
    }
    pub fn cho<'a>(&self, h: &'a Hinh) -> Option<&'a Cho> { h.cho.iter().find(|c| c.con == self.con) }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn go(t: &str) -> Soan { let mut s = Soan::new("", 6); for c in t.chars() { match c { '→' => s.dich(1), '⌫' => s.xoa(), '\n' => { s.xuong_dong(); } c => s.go(c) } } s }
    #[test] fn typing_like_geogebra() {
        for (t, want) in [("sqrt(x)+1", "√(x)+1"), ("abs(x-1)+x", "abs(x-1)+x"), ("sqrt((x^2)+1)-2", "√((x^(2))+1)-2"), ("abs(sqrt(x^2)-1)x", "abs(√(x^(2))-1)x"), ("√(x+1)(x+2)", "√((x+1)(x+2))"), ("y=x^3-3x+1", "y=x^(3)-3x+1"), ("y=(2x+1)/x-1", "y=((2x+1)/(x-1))"), ("2x+1/3→+x", "2x+((1)/(3))+x"), ("x^2/4 +y^2/9 =1", "((x^(2))/(4))+((y^(2))/(9))=1"), ("e^(x+1)-2", "e^(x+1)-2"), ("e^-x+1", "e^(-x)+1"), ("sqrtx+1 -2", "√(x+1)-2"), ("sinx/2", "((sinx)/(2))"), ("log_2 x", "log_(2)x"), ("Ⓛ3→x", "log_(3)x"), ("Ⓡ3→x", "√[3](x)"), ("Ⓑx-1→+2", "abs(x-1)+2"), ("x²+1", "x^(2)+1"), ("1/2<=x", "((1)/(2))≤x"), ("(1/2)^3", "(((1)/(2)))^(3)"), ("sin(x^2)", "sin(x^(2))"), ("Ⓕ1→2", "((1)/(2))"), ("x/", "((x)/(□))"), ("2(x+1", "2(x+1)"), ("|x|/2", "((|x|)/(2))"), ("x/2;y", "((x)/(2));y"), ("2π[0;pi/2]", "2π[0;((π)/(2))]")] { assert_eq!(go(t).chuoi(), want, "{t}"); }
        assert_eq!(go("x/2⌫⌫").chuoi(), "x"); assert_eq!(go("x^2⌫⌫⌫").chuoi(), ""); assert_eq!(go("sin⌫").chuoi(), ""); assert_eq!(go("x/2→⌫⌫⌫3").chuoi(), "x3"); assert_eq!(go("x+1\n⌫y").chuoi(), "x+1y"); assert!(go("1/").trong() && !go("1/2").trong());
    }
    /// Chuỗi ra rồi đọc lại phải y nguyên; đọc chuỗi gõ tay cho đúng thứ tự phép tính.
    #[test] fn reads_back_its_own_text() {
        for t in ["y=((2x+1)/(x-1))", "x^(((1)/(2)))+3", "√[3](x^(2)-1)x", "log_(2)(x+1)-abs(x)", "((((1)/(x))+1)/(2))", "2sinx+√(((x)/(3)))", "x^(2)+y^(2)=((1)/(4))\nx≥0", "sin(((x)/(2)))", "(((1)/(2)))^(3)", "((1)/((x+1)(x-2)))", "e^(-x^(2))", "sin^(2)x"] { let a = Soan::new(t, 6); let s = a.chuoi(); assert_eq!(Soan::new(&s, 6).d, a.d, "{t} -> {s}"); assert_eq!(Soan::new(&s, 6).chuoi(), s); }
        for (t, w) in [("y=x/2+1", "y=((x)/(2))+1"), ("x^2x", "x^(2)x"), ("1/2x", "((1)/(2))x"), ("√x+1", "√(x)+1"), ("1/sin(x)+2", "((1)/(sin(x)))+2"), ("2x^10-1", "2x^(10)-1"), ("(x+1)/(x-1)-2", "((x+1)/(x-1))-2"), ("x²/4", "((x^(2))/(4))"), ("1/x^2+1", "((1)/(x^(2)))+1")] { assert_eq!(Soan::new(t, 6).chuoi(), w, "{t}"); }
    }
    #[test] fn giu_dau_cach_khi_co_chu() {
        for (t, w) in [("d: qua A, B", "d: qua A, B"), ("d: x/2 - y = 1", "d: ((x)/(2)) - y = 1"), ("tâm I, bán kính 3/2", "tâm I, bán kính ((3)/(2))"), ("(E): x^2/25 + y^2/9 = 1", "(E): ((x^(2))/(25)) + ((y^(2))/(9)) = 1"), ("A(1; 1/2)\nd: √3x + 1 = 0", "A(1; ((1)/(2)))\nd: √(3)x + 1 = 0")] { let s = Soan::co_chu(t, 6); assert_eq!(s.chuoi(), w); assert_eq!(Soan::co_chu(w, 6).d, s.d); }
        let mut s = Soan::co_chu("", 2); for c in "d: x^2/4 + y = 1".chars() { s.go(c); } assert_eq!(s.chuoi(), "d: ((x^(2))/(4))+ y = 1");
        for (t, w) in [("x^2/25+y^2/9=1", "((x^(2))/(25))+((y^(2))/(9))=1"), ("x/3-y/2=1", "((x)/(3))-((y)/(2))=1"), ("A(1/-2;1/(2+3))", "A(((1)/(-2));((1)/(2+3)))")] { let mut s = Soan::co_chu("", 2); for c in t.chars() { s.go(c); } assert_eq!(s.chuoi(), w); }
    }
    #[test] fn caret_reaches_every_place() {
        let mut s = Soan::new("x^2+1/2\n√(x/3)-log_2(5)", 6); let n = s.thu_tu(); let h = s.dan(26.0, &mut |t, e, _| t.chars().count() as f32 * e * 0.5); assert_eq!(h.cho.len(), n.len()); for c in &n { assert!(h.cho.iter().any(|q| q.con == *c)); }
        for c in &h.cho { let mut q = s.clone(); q.cham(&h, [c.x, (c.y0 + c.y1) / 2.0]); let g = h.cho.iter().find(|z| z.con == q.con).unwrap(); assert!((g.x - c.x).abs() < 2.0); }
        s.con = Con::default(); for _ in 0..60 { s.dich(1); } assert_eq!(s.con.dong, 1); assert!(s.con.vao.is_empty()); for _ in 0..80 { s.dich(-1); } assert_eq!(s.con, Con::default()); s.len_xuong(&h, true); assert!(s.con != Con::default());
    }
    #[test] fn random_keys_never_break() {
        let k: Vec<char> = "x1/^()+-=√²ⒻⓅⓇⒷⓁⒺ_|[];sincogt→←⌫⌦↵↑↓ □".chars().collect(); let mut r = 7u32;
        for _ in 0..300 { let mut s = Soan::new("", 3); let mut h = Hinh::default(); for _ in 0..60 { r = r.wrapping_mul(1664525).wrapping_add(1013904223); match k[(r >> 16) as usize % k.len()] { '→' => s.dich(1), '←' => s.dich(-1), '⌫' => s.xoa(), '⌦' => s.xoa_sau(), '↵' => { s.xuong_dong(); } c @ ('↑' | '↓') => { if r & 3 == 0 { h = s.dan(20.0, &mut |t, e, _| t.len() as f32 * e * 0.4); } if r & 4 == 0 { s.len_xuong(&h, c == '↓'); } else { s.cham(&h, [(r % 200) as f32, (r % 90) as f32]); } } c => s.go(c) } assert!(s.thu_tu().contains(&s.con)); } let c = s.chuoi(); let mut b = Soan::new(&c, 3); let _ = b.trong(); }
    }
}
