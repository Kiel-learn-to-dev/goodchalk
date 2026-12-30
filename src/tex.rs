//! Đọc file .tex thành các khối đề: tiêu đề, câu hỏi, đoạn văn, phương án, bảng, công thức.
//! Không dựng lại LaTeX: lệnh trình bày thì bỏ qua, lệnh lạ thì vẫn giữ chữ bên trong và ghi vào `unknown`.
use std::collections::{BTreeSet, HashMap};
pub mod tikz;
mod chem;
mod mach;

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Sty { pub bold: bool, /// chữ nhấn: đề mục, nhãn câu
    pub hi: bool, pub under: bool }
#[derive(Clone, Debug, PartialEq)]
pub enum In { Word(String, Sty), Sp, Math(Vec<M>, bool), Br, Tab(Table), Fig(Option<String>), Vary(Vary), Pic(tikz::Pic) }
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Cls { Ord, Bin, Rel, Open, Close, Punct }
#[derive(Clone, Debug, PartialEq)]
pub enum M {
    Ch(char, Cls), /// tên hàm viết đứng; đúng khi chỉ số nằm dưới (lim, max)
    Op(String, bool), Txt(Vec<In>), /// kiểu: 0 theo chỗ đứng, 1 to, 2 nhỏ, 3 không gạch (tổ hợp)
    Frac(Vec<M>, Vec<M>, u8), Sqrt(Vec<M>, Vec<M>), Scr { b: Box<M>, sup: Vec<M>, sub: Vec<M>, lim: bool },
    Acc(char, Vec<M>), Del(char, Vec<M>, char), Row(Vec<M>), Tab(Table), Sp(f32), Over { b: Vec<M>, top: Vec<M>, bot: Vec<M> }, Arrow(char, Vec<M>, Vec<M>), Boxed(Vec<M>), Strike(Vec<M>),
}
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Table { pub rows: Vec<Vec<Vec<In>>>, pub cols: Vec<char>, /// kẻ dọc trước mỗi cột, thêm một ở cuối
    pub vl: Vec<bool>, pub hl: Vec<bool>, pub l: char, pub r: char, /// khoảng cách cột theo cỡ chữ
    pub gap: f32, /// ô gộp: hàng, cột, số cột, số hàng
    pub span: Vec<[usize; 4]>, /// kẻ ngang một phần: trên hàng nào, từ cột nào tới hết cột nào
    pub part: Vec<[usize; 3]> }
/// Bảng biến thiên hoặc bảng xét dấu soạn bằng tkz-tab.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Vary { pub heads: Vec<(Vec<In>, f32)>, pub xs: Vec<Vec<In>>, pub rows: Vec<VRow> }
#[derive(Clone, Debug, PartialEq)]
pub enum VRow { Line(Vec<Vec<In>>), Var(Vec<(String, Vec<Vec<In>>)>) }
#[derive(Clone, Debug, PartialEq)]
pub enum Bl { Title(Vec<In>), /// bắt đầu một câu, kèm nhãn
    Q(Vec<In>), P { lead: Vec<In>, ins: Vec<In>, center: bool, indent: u8 }, Ch { opts: Vec<Vec<In>>, tf: bool, cols: usize }, /// hình đứng bên phải, lời đề phía sau viết bên trái hình
    Side(Vec<In>), EndSide }
#[derive(Default, Debug)]
pub struct Doc { pub b: Vec<Bl>, pub unknown: BTreeSet<String>, /// số lời giải đã giấu
    pub solutions: usize, /// số hình TikZ chưa vẽ được hoặc vẽ thiếu
    pub tikz: usize }

type Macros = HashMap<String, (usize, Option<String>, String)>;
const QENV: [(&str, &str); 18] = [("ex", "Câu"), ("bt", "Bài"), ("vd", "Ví dụ"), ("cau", "Câu"), ("bai", "Bài"), ("question", "Câu"), ("baitap", "Bài"), ("exercise", "Bài"), ("problem", "Bài"), ("vidu", "Ví dụ"), ("example", "Ví dụ"), ("exam", "Câu"), ("cauhoi", "Câu"), ("baitoan", "Bài"), ("cauTN", "Câu"), ("cautn", "Câu"), ("bts", "Bài"), ("luyentap", "Bài")];

/// Mở đầu của phần không chép lên bảng.
const ANSWER: [&str; 7] = ["đáp án", "lời giải", "hướng dẫn giải", "đáp số", "hướng dẫn chấm", "trả lời", "bảng đáp án"];

/// Bỏ chú thích `%`, trừ `\%` và phần trong verbatim.
fn strip(s: &str) -> String {
    let mut o = String::new();
    for l in s.lines() { let b: Vec<char> = l.chars().collect(); let mut i = 0; let mut cut = false; while i < b.len() { if b[i] == '\\' { o.push(b[i]); if let Some(c) = b.get(i + 1) { o.push(*c); } i += 2; continue; } if b[i] == '%' { cut = true; break; } o.push(b[i]); i += 1; } if !cut || b[..i].iter().all(|c| c.is_whitespace()) && !cut { o.push('\n'); } }
    o
}
pub fn parse(src: &str) -> Doc {
    let src = strip(&crate::chu::compose(src.trim_start_matches('\u{feff}'))); let mut p = P { s: src.chars().collect(), ..Default::default() }; p.mac = std::rc::Rc::new(collect_macros(&src));
    let body = match (src.find("\\begin{document}"), src.rfind("\\end{document}")) { (Some(a), Some(b)) if a < b => src[a + 16..b].to_string(), (Some(a), _) => src[a + 16..].to_string(), _ => src.clone() };
    let title = ["\\title{", "\\title["].iter().find_map(|k| src.find(k)).map(|i| { let mut q = p.sub(&src[i + 6..]); q.opt(); q.arg() });
    p.s = body.chars().collect(); p.title = title; p.envq = QENV.iter().any(|q| body.contains(&format!("\\begin{{{}}}", q.0))) || body.contains("\\question"); p.text(); p.para();
    let mut d = p.d; d.unknown.retain(|u| u.len() > 1); hide_answers(&mut d); ensure_questions(&mut d); d
}
fn collect_macros(s: &str) -> Macros {
    let mut m = Macros::new();
    for k in ["\\newcommand", "\\renewcommand", "\\providecommand", "\\DeclareMathOperator", "\\def"] {
        let mut at = 0; while let Some(i) = s[at..].find(k) {
            at += i + k.len(); if s[at..].starts_with(|c: char| c.is_ascii_alphabetic()) { continue; } let mut q = P { s: s[at..].chars().take(6000).collect(), ..Default::default() }; if q.peek() == Some('*') { q.i += 1; } q.ws();
            let name = if q.peek() == Some('{') { q.arg() } else { q.i += 1; format!("\\{}", q.name()) }; let name = name.trim().trim_start_matches('\\').to_string(); if name.is_empty() { continue; }
            let (n, d) = if k == "\\def" { let mut n = 0; while let Some(c) = q.peek() { if c == '{' { break; } if c == '#' { n += 1; } q.i += 1; } (n, None) } else { (q.opt().and_then(|t| t.trim().parse().ok()).unwrap_or(0), q.opt()) };
            q.ws(); if q.peek() != Some('{') { continue; } let mut b = q.arg(); if k.ends_with("Operator") { b = format!("\\operatorname{{{b}}}"); }
            // định nghĩa lại các lệnh đã hiểu sẵn chỉ là chuyện trình bày
            if n <= 9 && !["choice", "choiceTF", "loigiai", "True", "item", "labelenumi", "labelenumii", "arraystretch", "baselinestretch", "headrulewidth", "footrulewidth", "heva", "hoac", "thesection", "thesubsection", "shortans"].contains(&name.as_str()) { m.insert(name, (n, d, b)); }
        }
    }
    // môi trường và kiểu đề mục do người soạn đặt: khóa có dấu hai chấm nên không trùng tên lệnh
    let mut at = 0; while let Some(i) = s[at..].find("\\newtheorem") { at += i + 11; let mut q = P { s: s[at..].chars().take(400).collect(), ..Default::default() }; if q.peek() == Some('*') { q.i += 1; } let n = q.arg(); q.opt(); let l = q.arg(); if !l.trim().is_empty() { m.insert(format!("thm:{}", n.trim()), (0, None, l.trim().into())); } }
    for k in ["\\newenvironment", "\\renewenvironment"] { let mut at = 0; while let Some(i) = s[at..].find(k) { at += i + k.len(); let mut q = P { s: s[at..].chars().take(6000).collect(), ..Default::default() }; if q.peek() == Some('*') { q.i += 1; } let n = q.arg(); let c = q.opt().and_then(|t| t.trim().parse().ok()).unwrap_or(0usize); let d = q.opt(); let (a, b) = (q.arg(), q.arg()); if c <= 9 { m.insert(format!("env:{}", n.trim()), (c, d, format!("{a}\u{1}{b}"))); } } }
    m
}

#[derive(Default)]
struct P { s: Vec<char>, i: usize, mac: std::rc::Rc<Macros>, fuel: usize, depth: usize, d: Doc, cur: Vec<In>, sty: Sty, center: bool, indent: u8, lead: Vec<In>, inq: bool, envq: bool, count: HashMap<String, i32>, title: Option<String>, list: u8, cont: i32 }
impl P {
    fn sub(&self, s: &str) -> P { P { s: s.chars().collect(), mac: self.mac.clone(), fuel: self.fuel, depth: self.depth + 1, sty: self.sty, envq: self.envq, inq: true, list: self.list, count: self.count.clone(), ..Default::default() } }
    fn peek(&self) -> Option<char> { self.s.get(self.i).copied() }
    fn ws(&mut self) { while self.peek().is_some_and(|c| c.is_whitespace()) { self.i += 1; } }
    fn at(&self, t: &str) -> bool { t.chars().enumerate().all(|(k, c)| self.s.get(self.i + k) == Some(&c)) }
    /// Tên lệnh ngay sau dấu `\`.
    fn name(&mut self) -> String {
        let a = self.i; while self.peek().is_some_and(|c| c.is_ascii_alphabetic() || c == '@') { self.i += 1; }
        if self.i == a { self.i = (self.i + 1).min(self.s.len()); let c: String = self.s[a..self.i].iter().collect(); return c; }
        let n = self.s[a..self.i].iter().collect(); if self.peek() == Some('*') { self.i += 1; } n
    }
    /// Một đối số: `{...}`, một lệnh, hoặc một ký tự.
    fn arg(&mut self) -> String {
        self.ws(); let Some(c) = self.peek() else { return String::new() };
        if c == '\\' { self.i += 1; return format!("\\{} ", self.name()); } if c != '{' { if c == '}' { return String::new(); } self.i += 1; return c.into(); }
        self.group('{', '}')
    }
    fn group(&mut self, o: char, c: char) -> String {
        self.i += 1; let a = self.i; let (mut n, mut br) = (1, 0);
        while let Some(q) = self.peek() { if q == '\\' { self.i += 2; continue; } if o == '[' { if q == '{' { br += 1; } else if q == '}' { br -= 1; if br < 0 { break; } } } if q == o { n += 1; } if q == c && br == 0 { n -= 1; if n == 0 { break; } } self.i += 1; }
        self.i = self.i.min(self.s.len()); let r = self.s[a.min(self.i)..self.i].iter().collect(); self.i = (self.i + 1).min(self.s.len()); r
    }
    fn opt(&mut self) -> Option<String> { let a = self.i; self.ws(); if self.peek() == Some('[') { Some(self.group('[', ']')) } else { self.i = a; None } }
    fn try_arg(&mut self) -> Option<String> { let a = self.i; self.ws(); if self.peek() == Some('{') { Some(self.group('{', '}')) } else { self.i = a; None } }
    /// Nội dung môi trường, con trỏ đang đứng ngay sau `\begin{name}`.
    fn body(&mut self, name: &str) -> String {
        let a = self.i; let (b, e) = (format!("\\begin{{{name}}}"), format!("\\end{{{name}}}")); let mut n = 1;
        while self.i < self.s.len() { if self.peek() == Some('\\') { if self.at(&b) { n += 1; } else if self.at(&e) { n -= 1; if n == 0 { let r = self.s[a..self.i].iter().collect(); self.i += e.chars().count(); return r; } } self.i += 2; } else { self.i += 1; } }
        self.i = self.s.len(); self.s[a..].iter().collect()
    }
    /// Thay lệnh do người soạn tự định nghĩa. Đúng nếu đã thay.
    fn expand(&mut self, n: &str) -> bool {
        let m = self.mac.clone(); let Some((k, d, b)) = m.get(n) else { return false }; if self.fuel > 20000 || self.s.len() > 4_000_000 { return false; } self.fuel += 1;
        let mut a: Vec<String> = vec![]; if *k > 0 { if let Some(d) = d { a.push(self.opt().unwrap_or(d.clone())); } while a.len() < *k { a.push(self.arg()); } }
        let mut o = String::new(); let mut it = b.chars().peekable(); while let Some(c) = it.next() { if c == '#' { if let Some(v) = it.peek().and_then(|q| q.to_digit(10)) { it.next(); if let Some(v) = a.get((v as usize).wrapping_sub(1)) { o.push_str(v); } continue; } } o.push(c); }
        // lệnh gọi chính nó thì dừng, tránh lặp vô tận
        if o.contains(&format!("\\{n}")) && o.split(&format!("\\{n}")).skip(1).any(|t| !t.starts_with(|c: char| c.is_ascii_alphabetic())) { return false; }
        // tách khỏi chữ phía sau nếu phần thay kết thúc bằng một lệnh
        if o.rsplit('\\').next().is_some_and(|t| o.contains('\\') && !t.is_empty() && t.chars().all(|c| c.is_ascii_alphabetic())) { o.push(' '); }
        self.s.splice(..self.i, o.chars()); self.i = 0; true
    }
    fn inl(&mut self, raw: &str) -> Vec<In> {
        if self.depth > 60 { return vec![]; } let mut q = self.sub(raw); q.text(); q.trim(); let mut o = vec![];
        for b in q.d.b { let mut v = match b { Bl::P { mut lead, ins, .. } => { if !lead.is_empty() { lead.push(In::Sp); } lead.extend(ins); lead } Bl::Title(v) | Bl::Q(v) => v, Bl::Ch { opts, .. } => opts.concat(), Bl::Side(v) => v, Bl::EndSide => continue }; o.append(&mut v); o.push(In::Br); }
        o.extend(q.cur); if matches!(o.last(), Some(In::Br)) { o.pop(); } self.d.unknown.extend(q.d.unknown); self.d.solutions += q.d.solutions; self.d.tikz += q.d.tikz; self.fuel = q.fuel; o
    }
    fn trim(&mut self) { while matches!(self.cur.last(), Some(In::Sp | In::Br)) { self.cur.pop(); } while matches!(self.cur.first(), Some(In::Sp | In::Br)) { self.cur.remove(0); } }
    fn word(&mut self, c: char) { let s = self.sty; if let Some(In::Word(w, t)) = self.cur.last_mut() { if *t == s { w.push(c); return; } } self.cur.push(In::Word(c.into(), s)); }
    fn sp(&mut self) { if !matches!(self.cur.last(), None | Some(In::Sp | In::Br)) { self.cur.push(In::Sp); } }
    fn warn(&mut self, c: &str) { self.d.unknown.insert(format!("\\{c}")); }
    /// Đọc một đoạn mã khác như thể nó nằm ngay tại đây.
    fn run(&mut self, raw: &str) {
        if self.depth > 60 { return; } let s = std::mem::replace(&mut self.s, raw.chars().collect()); let i = std::mem::replace(&mut self.i, 0); self.depth += 1; self.text(); self.depth -= 1; self.s = s; self.i = i;
    }
    /// Hình `fig` đứng bên phải, lời `t` viết bên trái. Không có `t` thì những gì tiếp theo trong câu viết bên trái.
    fn beside(&mut self, fig: &str, t: Option<&str>) {
        let v = self.inl(fig); let one = v.iter().filter(|x| matches!(x, In::Pic(_) | In::Fig(_) | In::Vary(_) | In::Tab(_))).count() == 1 && v.len() < 12; self.para();
        if !one { if let Some(t) = t { self.run(t); self.para(); } self.cur.extend(v); self.para(); return; }
        self.d.b.push(Bl::Side(v)); if let Some(t) = t { self.run(t); self.para(); self.d.b.push(Bl::EndSide); }
    }
    fn styled(&mut self, raw: &str, f: impl Fn(&mut Sty)) {
        // tên phần đề bao giờ cũng đứng riêng một dòng
        let t: String = raw.trim_start().chars().take(9).collect::<String>().to_uppercase(); if t.starts_with("PHẦN ") && t[7..].starts_with(['I', 'V', 'A', 'B', 'C', '1', '2', '3', '4']) && !self.cur.is_empty() && !matches!(self.cur.last(), Some(In::Word(..))) { self.para(); }
        let cau = raw.trim_start(); if self.list == 0 && !self.envq && !self.cur.is_empty() && ["Câu ", "Bài ", "Câu~", "Bài~"].iter().any(|k| cau.strip_prefix(k).is_some_and(|r| r.starts_with(|c: char| c.is_ascii_digit() || c == '\\'))) && matches!(self.cur.last(), Some(In::Sp | In::Br)) { self.para(); }
        let old = self.sty; f(&mut self.sty); self.run(raw); self.sty = old; }

    /// Chốt đoạn đang gom. Nhận ra "Câu 1." và bốn phương án A. B. C. D. gõ tay.
    fn para(&mut self) {
        self.trim(); let mut v = std::mem::take(&mut self.cur); let mut lead = std::mem::take(&mut self.lead); if v.is_empty() && lead.is_empty() { return; }
        let w = |k: usize, v: &[In]| if let Some(In::Word(w, _)) = v.get(k) { w.to_lowercase() } else { String::new() };
        if self.list == 0 && lead.is_empty() && !self.center {
            let k = match (w(0, &v).as_str(), w(2, &v).as_str()) { ("bài", "tập") | ("ví", "dụ") => 4, ("câu" | "bài" | "question", _) => 2, _ => 0 };
            if k > 0 && w(k, &v).starts_with(|c: char| c.is_ascii_digit()) && matches!(v.get(k - 1), Some(In::Sp)) {
                let end = v.iter().take(k + 7).enumerate().skip(k).take_while(|(_, x)| matches!(x, In::Word(..) | In::Sp)).find(|(_, x)| matches!(x, In::Word(w, _) if w.ends_with(['.', ':', ')']))).map_or(k, |x| x.0);
                let mut rest = v.split_off(end + 1); while matches!(rest.first(), Some(In::Sp | In::Br)) { rest.remove(0); } self.d.b.push(Bl::Q(hi(v))); self.inq = true; v = rest;
            }
        }
        let mut cut = vec![]; for (k, x) in v.iter().enumerate() { if let In::Word(w, _) = x { let want = [["A.", "A)"], ["B.", "B)"], ["C.", "C)"], ["D.", "D)"]]; if cut.len() < 4 && want[cut.len()].iter().any(|t| w == t || (w.starts_with(t) && k > 0 || w.starts_with(t) && cut.is_empty())) && (k == 0 || matches!(v[k - 1], In::Sp | In::Br)) { cut.push(k); } } }
        let mut ch = None; if cut.len() == 4 { let mut o = vec![]; for q in cut.iter().rev() { let mut t = v.split_off(*q); if let In::Word(w, _) = &mut t[0] { w.drain(..2); if w.is_empty() { t.remove(0); } } let e = |x: &In| matches!(x, In::Sp | In::Br); while t.first().is_some_and(e) { t.remove(0); } while t.last().is_some_and(e) { t.pop(); } o.insert(0, t); } while matches!(v.last(), Some(In::Sp | In::Br)) { v.pop(); } ch = Some(o); }
        if !v.is_empty() || !lead.is_empty() { lead = hi(lead); self.d.b.push(Bl::P { lead, ins: v, center: self.center, indent: self.indent }); }
        if let Some(opts) = ch { self.d.b.push(Bl::Ch { opts, tf: false, cols: 0 }); }
    }
    fn display(&mut self, m: Vec<M>) { self.para(); self.d.b.push(Bl::P { lead: vec![], ins: vec![In::Math(m, true)], center: true, indent: self.indent }); }
    fn question(&mut self, label: String) { self.para(); let v = self.inl(&label); self.d.b.push(Bl::Q(hi(v))); }
    fn title(&mut self, raw: &str) { self.para(); let v = self.inl(raw); if !v.is_empty() { self.d.b.push(Bl::Title(hi(v))); } if self.list == 0 { self.inq = false; } }
    fn choices(&mut self, opts: Vec<String>, tf: bool, cols: usize) { self.para(); let opts: Vec<_> = opts.iter().map(|o| self.inl(o)).collect(); if !opts.is_empty() { self.d.b.push(Bl::Ch { opts, tf, cols }); } }

    fn text(&mut self) {
        while let Some(c) = self.peek() {
            match c {
                '\\' => { self.i += 1; let n = self.name(); if !self.expand(&n) { self.cmd(&n); } }
                '$' => { let two = self.at("$$"); self.i += 1 + two as usize; let raw = self.until(if two { "$$" } else { "$" }); let m = self.mlist(&raw); if two { self.display(m); } else if !m.is_empty() { self.cur.push(In::Math(m, raw.contains("\\displaystyle"))); } }
                '{' => { let r = self.group('{', '}'); let s = self.sty; self.run(&r); self.sty = s; }
                '}' | '&' => self.i += 1,
                '~' => { self.i += 1; self.sp(); }
                '\n' => { self.i += 1; let mut n = 1; while self.peek().is_some_and(|c| c.is_whitespace()) { if self.peek() == Some('\n') { n += 1; } self.i += 1; } if n > 1 { self.para(); } else { self.sp(); } }
                _ if c.is_whitespace() => { self.i += 1; self.sp(); }
                '-' if self.at("---") => { self.i += 3; self.word('—'); } '-' if self.at("--") => { self.i += 2; self.word('–'); }
                '`' => { self.i += if self.at("``") { 2 } else { 1 }; self.word('“'); } '\'' if self.at("''") => { self.i += 2; self.word('”'); }
                _ => { self.i += 1; self.word(c); }
            }
        }
    }
    fn until(&mut self, e: &str) -> String { let a = self.i; let mut n = 0; while let Some(c) = self.peek() { if c == '\\' && !e.starts_with('\\') { self.i += 2; continue; } if n == 0 && self.at(e) { let r = self.s[a..self.i].iter().collect(); self.i += e.chars().count(); return r; } if c == '\\' { self.i += 2; continue; } if c == '{' { n += 1; } if c == '}' { n = (n - 1).max(0); } self.i += 1; } self.i = self.s.len(); self.s[a..].iter().collect() }

    fn cmd(&mut self, n: &str) {
        match n {
            "begin" => { let e = self.arg(); let e = e.trim().to_string(); self.env(&e); }
            "end" => { self.arg(); }
            "(" => { let r = self.until("\\)"); let m = self.mlist(&r); self.cur.push(In::Math(m, r.contains("\\displaystyle"))); }
            "[" => { let r = self.until("\\]"); let m = self.mlist(&r); self.display(m); }
            "ensuremath" => { let r = self.arg(); let m = self.mlist(&r); self.cur.push(In::Math(m, false)); }
            "\\" | "newline" | "linebreak" => { self.opt(); if !matches!(self.cur.last(), None | Some(In::Br)) { self.cur.push(In::Br); } }
            "par" | "medskip" | "bigskip" | "smallskip" | "newpage" | "clearpage" | "pagebreak" | "hrule" => { if n == "pagebreak" { self.opt(); } self.para(); }
            "textbf" | "bf" if n == "textbf" => { let r = self.arg(); self.styled(&r, |s| s.bold = true); }
            "underline" | "uline" => { let r = self.arg(); self.styled(&r, |s| s.under = true); }
            "textit" | "emph" | "textsl" | "textrm" | "textsf" | "texttt" | "textsc" | "text" | "mbox" | "hbox" | "textnormal" | "textup" | "fbox" | "centerline" | "textsuperscript" | "MakeUppercase" => { let r = self.arg(); self.styled(&r, |_| ()); }
            "bfseries" | "bf" => self.sty.bold = true, "mdseries" | "normalfont" => self.sty = Sty::default(),
            "textcolor" | "colorbox" | "href" => { self.opt(); self.arg(); let r = self.arg(); self.styled(&r, |_| ()); }
            "section" | "subsection" | "subsubsection" | "chapter" | "part" | "paragraph" | "subparagraph" if !(n == "part" && self.inq) => { self.opt(); let r = self.arg(); self.title(&r); }
            "part" => { self.para(); let k = self.bump("part", None); self.lead = vec![In::Word(format!("{})", alph(k)), Sty::default())]; }
            "maketitle" => { if let Some(t) = self.title.take() { self.title(&t); } }
            "question" => { self.opt(); self.count.remove("part"); self.inq = true; let k = self.bump("question", None); self.question(format!("Câu {k}.")); }
            "item" => { let o = self.opt(); self.para(); let l = o.unwrap_or("–".into()); self.lead = self.inl(&l); }
            "choice" | "choiceTF" | "choiceTFt" | "choiceTFn" | "choiceTFh" | "motcot" | "haicot" | "boncot" | "bonpa" | "choicew" | "choicex" => {
                let c = self.opt().and_then(|o| o.trim().parse().ok()).unwrap_or(0); let mut v = vec![]; while v.len() < 6 { match self.try_arg() { Some(a) => v.push(a), None => break } } self.choices(v, n.contains("TF"), match n { "motcot" => 1, "haicot" => 2, "boncot" => 4, _ => c });
            }
            "shortans" | "dapso" | "ANS" | "dso" | "DapSo" | "trloi" | "shortanswer" | "answer" => { self.opt(); self.try_arg(); self.d.solutions += 1; }
            "loigiai" | "huongdan" | "dapan" | "hdg" | "HDG" | "indapan" | "inputansbox" | "indapanTF" | "key" => { self.opt(); if self.try_arg().is_some() { self.d.solutions += 1; } }
            "True" | "TRUE" | "itemch" => {}
            "stepcounter" | "refstepcounter" => { let k = self.arg(); self.bump(k.trim(), None); }
            "newcounter" => { let k = self.arg(); self.opt(); self.count.insert(k.trim().to_string(), 0); }
            "arabic" | "alph" | "Alph" | "roman" | "Roman" => { let k = self.arg(); let v = self.count.get(k.trim()).copied().unwrap_or(1); for c in number(&format!("\\{n}*"), v).chars() { self.word(c); } }
            _ if n.starts_with("the") && self.count.contains_key(&n[3..]) => { let v = self.count[&n[3..]]; for c in v.to_string().chars() { self.word(c); } }
            "TNTN" => self.title("PHẦN I. Trắc nghiệm nhiều phương án lựa chọn"), "TNTF" => self.title("PHẦN II. Trắc nghiệm đúng sai"), "TNSA" | "TNTLN" => self.title("PHẦN III. Trả lời ngắn"), "TNTL" => self.title("PHẦN IV. Tự luận"),
            "dongcham" | "dotlineEX" | "dotline" | "dotlinefull" | "dongke" | "kegiay" => { self.opt(); self.try_arg(); }
            "schemestart" => { let r = self.until("\\schemestop"); self.scheme(&r); } "schemestop" => {}
            "immini" | "imminiL" | "immini2" | "imminil" | "imminir" => { self.opt(); let (a, b) = (self.arg(), self.arg()); self.beside(&b, Some(&a)); }
            "includegraphics" => { self.opt(); let f = self.arg(); self.cur.push(In::Fig(Some(f.trim().to_string()))); }
            "tikz" => { let o = self.opt().map(|o| format!("[{o}]")).unwrap_or_default(); let r = match self.try_arg() { Some(r) => r, None => { let a = self.i; self.until(";"); self.s[a..self.i].iter().collect() } }; self.picture(&format!("{o}{r}")); }
            "ce" => { let r = self.arg(); let m = self.ce(&r); self.cur.push(In::Math(m, false)); } "chemfig" => { self.opt(); let r = self.arg(); self.chemfig(&r); }
            "pu" => { let r = self.arg(); let m = self.pu(&r); self.cur.push(In::Math(m, false)); }
            "SI" | "qty" | "num" | "si" | "unit" | "ang" | "numlist" => { let m = self.si(n); self.cur.push(In::Math(m, false)); }
            "quad" | "qquad" | "hfill" | "hspace" | "enspace" | " " | "," | ";" | ":" | "thinspace" | "xspace" | "\n" => { if n == "hspace" { self.arg(); } self.sp(); }
            "ldots" | "dots" | "textellipsis" | "dotfill" => self.word('…'),
            "%" | "&" | "#" | "_" | "{" | "}" | "$" => self.word(n.chars().next().unwrap()), "textbackslash" => self.word('/'), "textdegree" | "degree" => self.word('°'),
            "centering" => { self.para(); self.center = true; }
            "setcounter" => { let (a, b) = (self.arg(), self.arg()); if let Ok(v) = b.trim().parse() { self.count.insert(a.trim().into(), v); } }
            "addtocounter" => { let (a, b) = (self.arg(), self.arg()); if let Ok(v) = b.trim().parse::<i32>() { *self.count.entry(a.trim().into()).or_default() += v; } }
            // bỏ hẳn cùng đối số
            "vspace" | "label" | "ref" | "eqref" | "cite" | "pagestyle" | "thispagestyle" | "input" | "include" | "usepackage" | "color" | "pagecolor" | "hypersetup" | "phantom" | "hphantom" | "vphantom" | "caption" | "footnote" | "rule" | "setlength" | "addtolength" | "fontsize" | "renewcommand" | "newcommand" | "providecommand" | "DeclareMathOperator" | "geometry" | "graphicspath" | "Opensolutionfile" | "Closesolutionfile" | "usetikzlibrary" | "captionof" | "addcontentsline" | "title" | "author" | "date" | "fancyhead" | "fancyfoot" | "chead" | "lhead" | "rhead" | "titleformat" | "newtheorem" | "tikzset" | "setlist" => { self.opt(); while self.try_arg().is_some() || self.opt().is_some() {} }
            "def" => { while let Some(c) = self.peek() { if c == '{' { break; } self.i += 1; } self.arg(); }
            "noindent" | "indent" | "raggedright" | "raggedleft" | "allowdisplaybreaks" | "large" | "Large" | "LARGE" | "huge" | "Huge" | "small" | "footnotesize" | "scriptsize" | "tiny" | "normalsize" | "itshape" | "it" | "rm" | "sffamily" | "rmfamily" | "ttfamily" | "selectfont" | "protect" | "/" | "!" | "@" | "relax" | "vfill" | "null" | "leavevmode" | "displaystyle" | "itemsep" | "tableofcontents" | "hienthiloigiaiex" | "hienthiloigiaibt" | "anloigiai" | "tatloigiai" | "hienloigiai" | "listofex" | "arraybackslash" | "tabcolsep" | "bigbreak" | "goodbreak" | "break" | "nopagebreak" | "samepage" | "leftskip" | "parindent" | "parskip" | "linespread" | "strut" | "columnbreak" | "hline" | "sloppy" | "upshape" | "listofexercises" | "makeatletter" | "makeatother" | "allowbreak" | "nobreak" | "boldmath" | "today" | "em" | "doublespacing" | "onehalfspacing" | "singlespacing" => {}
            _ => {
                if let Some(c) = accent(n) { let a = self.arg(); let s = crate::chu::compose(&format!("{}{c}{}", a.chars().next().map(String::from).unwrap_or_default(), a.chars().skip(1).collect::<String>())); for c in s.chars() { self.word(c); } return; }
                // ký hiệu Toán gõ ngoài $...$
                if symbol(n).is_some() || matches!(n, "frac" | "dfrac" | "sqrt" | "vec" | "overline") { let a = self.i; if matches!(n, "frac" | "dfrac") { self.arg(); self.arg(); } else if matches!(n, "sqrt" | "vec" | "overline") { self.opt(); self.arg(); } let r = format!("\\{n} {}", self.s[a..self.i].iter().collect::<String>()); let m = self.mlist(&r); self.cur.push(In::Math(m, false)); return; }
                self.warn(n);
            }
        }
    }
    fn bump(&mut self, k: &str, from: Option<i32>) -> i32 { let v = self.count.entry(k.into()).or_default(); if let Some(f) = from { *v = f - 1; } *v += 1; *v }

    fn env(&mut self, e: &str) {
        let base = e.trim_end_matches('*');
        if let Some((_, name)) = QENV.iter().find(|q| q.0 == base) {
            let r = self.body(e); let k = self.bump(base, None); let (l, inq, ind) = (std::mem::replace(&mut self.list, 1), std::mem::replace(&mut self.inq, true), std::mem::take(&mut self.indent)); self.question(format!("{name} {k}.")); self.count.remove("part");
            let mut r = r.trim_start(); while r.starts_with('[') { r = r.split_once(']').map_or("", |x| x.1).trim_start(); } self.run(r); self.para(); self.list = l; self.inq = inq; self.indent = ind; self.center = false; return;
        }
        if let Some((_, _, l)) = self.mac.clone().get(&format!("thm:{base}")).filter(|_| !matches!(base, "loigiai" | "solution" | "answer" | "proof" | "giai" | "bailam")) {
            let low = l.to_lowercase(); if ANSWER.iter().any(|k| low.starts_with(k)) { self.body(e); self.d.solutions += 1; return; }
            let r = self.body(e); let mut q = self.sub(&r); let note = q.opt(); let r: String = q.s[q.i..].iter().collect(); let k = self.bump(&format!("thm:{base}"), None); let own = ["câu", "bài", "ví dụ", "question"].iter().any(|k| low.starts_with(k));
            if own { let (l0, inq, ind) = (std::mem::replace(&mut self.list, 1), std::mem::replace(&mut self.inq, true), std::mem::take(&mut self.indent)); self.question(format!("{l} {k}.")); self.run(&r); self.para(); self.list = l0; self.inq = inq; self.indent = ind; } else { self.para(); let n = note.map_or(String::new(), |n| format!(" ({n})")); self.run(&format!("\\textbf{{{l} {k}{n}.}} {r}")); self.para(); } return;
        }
        if let Some((k, d, b)) = self.mac.clone().get(&format!("env:{base}")).filter(|_| self.fuel < 20000 && !matches!(base, "loigiai" | "solution" | "answer" | "proof" | "giai" | "bailam" | "enumEX" | "listEX" | "tikzpicture" | "document")) {
            self.fuel += 1; let r = self.body(e); let mut q = self.sub(&r); let mut a = vec![]; if *k > 0 { if let Some(d) = d { a.push(q.opt().unwrap_or(d.clone())); } while a.len() < *k { a.push(q.arg()); } } let r: String = q.s[q.i..].iter().collect(); let mut o = b.clone(); for (i, v) in a.iter().enumerate() { o = o.replace(&format!("#{}", i + 1), v); } let (x, y) = o.split_once('\u{1}').unwrap_or((&o, "")); if !x.contains(&format!("\\begin{{{base}}}")) { let t = format!("{x} {r}{y}"); let c = self.center; self.run(&t); self.center = c; return; } self.run(&r); return;
        }
        match base {
            "equation" | "displaymath" | "math" => { let r = self.body(e); let m = self.mlist(&r); self.display(m); }
            "align" | "gather" | "multline" | "eqnarray" | "flalign" | "alignat" => { if base == "alignat" { self.arg(); } let r = self.body(e); let t = self.grid(&r, "", true, base != "gather" && base != "multline", '.', '.'); self.display(vec![M::Tab(t)]); }
            "tabular" | "tabularx" | "longtable" | "array" | "tabulary" => { self.opt(); if base == "tabularx" || base == "tabulary" { self.arg(); } let c = self.arg(); let r = self.body(e); let mut t = self.grid(&r, &c, false, false, '.', '.'); if t.cols.is_empty() { t.cols.push('l'); } self.cur.push(In::Tab(t)); }
            "tikzpicture" => { let r = self.body(e); match self.vary(&r) { Some(v) => self.cur.push(In::Vary(v)), None => self.picture(&r) } }
            "axis" => { let r = self.body(e); self.picture(&format!("\\begin{{axis}}{r}\\end{{axis}}")); }
            "circuitikz" => { let r = self.body(e); self.picture(&r); }
            "tikzcd" | "pspicture" => { self.body(e); self.d.tikz += 1; self.cur.push(In::Fig(None)); }
            "loigiai" | "solution" | "huongdan" | "dapan" | "answer" | "answers" | "proof" | "giai" | "bailam" => { self.body(e); self.d.solutions += 1; }
            "comment" | "filecontents" => { self.body(e); }
            "center" | "figure" | "table" | "wrapfigure" | "wraptable" | "flushright" | "titlepage" => { self.opt(); if base.starts_with("wrap") { self.arg(); self.opt(); self.arg(); let r = self.body(e); self.beside(&r, None); return; } let r = self.body(e); self.para(); let c = std::mem::replace(&mut self.center, true); self.run(&r); self.para(); self.center = c; }
            "minipage" | "multicols" => { while self.opt().is_some() {} self.arg(); let r = self.body(e);
                // hai minipage cạnh nhau, một bên là hình: hình đứng bên phải lời đề
                if base == "minipage" { let at = self.i; loop { self.ws(); if self.peek() == Some('~') { self.i += 1; } else if let Some(h) = ["\\hfill", "\\quad", "\\qquad"].iter().find(|h| self.at(h)) { self.i += h.len(); } else { break; } } if self.at("\\begin{minipage}") { self.i += 16; while self.opt().is_some() {} self.arg(); let q = self.body(e); let fig = |s: &str| ["\\begin{tikzpicture}", "\\includegraphics", "\\begin{circuitikz}"].iter().any(|k| s.contains(k)); if fig(&q) != fig(&r) { if fig(&q) { self.beside(&q, Some(&r)); } else { self.beside(&r, Some(&q)); } return; } } self.i = at; } let c = self.center; if base == "multicols" { self.para(); } self.run(&r); if base == "multicols" { self.para(); } self.center = c; self.sp(); }
            "choices" | "oneparchoices" | "checkboxes" | "oneparcheckboxes" => { let r = self.body(e); let v = items(&r, &["choice", "CorrectChoice", "correctchoice"]); self.choices(v, false, 0); }
            "enumerate" | "itemize" | "description" | "tasks" | "enumEX" | "listEX" | "parts" | "subparts" | "itemchoice" | "choicelist" => self.list(e, base),
            "document" | "questions" => { self.opt(); }
            _ => { while self.opt().is_some() {} if self.d.b.len() < 100_000 { let r = self.body(e); let c = self.center; self.para(); self.run(&r); self.para(); self.center = c; } }
        }
    }
    fn list(&mut self, e: &str, base: &str) {
        let mut o = self.opt().unwrap_or_default(); let mut cols = 0; if base == "tasks" { self.ws(); if self.peek() == Some('(') { cols = self.group('(', ')').trim().parse().unwrap_or(0); } } if matches!(base, "enumEX" | "listEX") { cols = self.arg().trim().parse().unwrap_or(0); } if o.is_empty() { o = self.opt().unwrap_or_default(); }
        let r = self.body(e); let its = items(&r, &["item", "task", "part", "subpart"]); self.para(); let mut from = 1; let mut tpl = String::new();
        for kv in commas(&o) { let kv = kv.trim(); match kv.split_once('=') { Some(("start", v)) => from = v.trim().parse().unwrap_or(1), Some((k, v)) if k.trim().starts_with("label") => { let v = v.trim(); tpl = v.strip_prefix('{').and_then(|v| v.strip_suffix('}')).unwrap_or(v).into(); } Some(_) => {} None if kv == "resume" => from = self.cont + 1, None => if !kv.is_empty() && kv.chars().count() < 40 && !["noitemsep", "nosep", "leftmargin", "inline"].contains(&kv) { tpl = short(kv); } } }
        let top = self.list == 0 && !self.inq; let bullet = matches!(base, "itemize" | "description"); let named = tpl.contains("Câu") || tpl.contains("Bài") || tpl.contains("Ví dụ");
        if tpl.is_empty() { tpl = if base == "tasks" || matches!(base, "enumEX" | "listEX" | "parts") || (base == "enumerate" && self.list > 0) { "\\alph*)" } else if bullet { "–" } else { "\\arabic*." }.into(); }
        let ask = (top && !self.envq && !bullet && tpl.contains("arabic")) || (named && self.list == 0);
        // danh sách A. B. C. D. chính là các phương án
        if tpl.contains("\\Alph") && (2..=6).contains(&its.len()) && !its.iter().any(|t| t.contains("\\begin{enumerate}")) { return self.choices(its, false, cols); }
        if cols > 1 && its.len() > 1 { let ops: Vec<_> = its.iter().enumerate().map(|(k, t)| { let mut v = self.inl(&number(&tpl, from + k as i32)); v = hi(v); v.push(In::Sp); v.extend(self.inl(t)); v }).collect(); self.d.b.push(Bl::Ch { opts: ops, tf: false, cols: cols + 100 }); return; }
        let ind = self.indent; self.list += 1; if !ask && self.list > 1 { self.indent += 1; }
        for (k, t) in its.iter().enumerate() {
            let k = from + k as i32; self.cont = k; let mut t = t.trim_start(); let mut own = None; if t.starts_with('[') { if let Some((a, b)) = t[1..].split_once(']') { own = Some(a.to_string()); t = b; } }
            let l = own.unwrap_or_else(|| number(&tpl, k));
            if ask { self.inq = true; self.question(if named { l } else { format!("Câu {k}.") }); } else { self.para(); let v = self.inl(&l); self.lead = v; }
            self.run(t); self.para();
        }
        self.list -= 1; self.indent = ind; if ask { self.inq = false; }
    }
    /// Lưới ô ngăn bởi `&` và `\\`, dùng chung cho bảng, ma trận và hệ phương trình.
    fn grid(&mut self, raw: &str, spec: &str, math: bool, pair: bool, l: char, r: char) -> Table {
        let mut t = Table { l, r, gap: if math { 0.9 } else { 0.6 }, ..Default::default() }; let mut bar = false; let q: Vec<char> = expand_spec(spec); let mut k = 0;
        while k < q.len() { match q[k] { '|' => bar = true, c @ ('l' | 'c' | 'r' | 'X' | 'p' | 'm' | 'b' | 'L' | 'C' | 'R') => { t.cols.push(match c { 'c' | 'C' => 'c', 'r' | 'R' => 'r', _ => 'l' }); t.vl.push(bar); bar = false; } '{' => { let mut n = 0; while k < q.len() { if q[k] == '{' { n += 1; } if q[k] == '}' { n -= 1; if n == 0 { break; } } k += 1; } } _ => {} } k += 1; } t.vl.push(bar);
        let (mut line, mut rows) = (false, cells(raw)); if rows.last().is_some_and(|r| r.len() == 1 && r[0].trim().is_empty()) { rows.pop(); }
        for row in rows {
            let mut v = vec![]; for (c, s) in row.iter().enumerate() { let mut s = s.trim(); if c == 0 { loop { let z = s; for h in ["\\hline", "\\toprule", "\\midrule", "\\bottomrule"] { if let Some(x) = s.strip_prefix(h) { line = true; s = x.trim_start(); } } if s.starts_with("\\cline") || s.starts_with("\\cmidrule") { let (a, b) = s.split_once('}').unwrap_or((s, "")); if let Some((x, y)) = a.split_once('{').and_then(|x| x.1.split_once('-')) { if let (Ok(x), Ok(y)) = (x.trim().parse::<usize>(), y.trim().parse::<usize>()) { t.part.push([t.rows.len(), x.max(1) - 1, y]); } } s = b.trim_start(); } if s == z { break; } } }
                let (mut x, mut span, mut deep) = (s.to_string(), 1usize, 1usize); for _ in 0..2 { for h in ["\\multicolumn", "\\multirow"] { let y = x.trim_start().to_string(); if let Some(z) = y.strip_prefix(h) { let mut q = self.sub(z); if h == "\\multirow" { q.opt(); } let n = q.arg(); if h == "\\multirow" { q.opt(); } q.arg(); if h == "\\multirow" { q.opt(); } let c = q.arg(); let n = n.trim().parse::<i32>().unwrap_or(1).unsigned_abs().clamp(1, 30) as usize; if h == "\\multicolumn" { span = n; } else { deep = n; } x = c; } } } if span * deep > 1 { t.span.push([t.rows.len(), v.len(), span, deep]); }
                v.push(if math { let m = self.mlist(&x); if m.is_empty() { vec![] } else { vec![In::Math(m, true)] } } else { self.inl(&x) }); for _ in 1..span.min(20) { v.push(vec![]); } }
            if v.iter().all(|c| c.is_empty()) && line && t.rows.len() + 1 > 1 && row.len() == 1 { t.hl.push(true); line = false; continue; } while t.hl.len() < t.rows.len() { t.hl.push(false); } if t.hl.len() == t.rows.len() { t.hl.push(line); } line = false; t.rows.push(v);
        }
        t.hl.resize(t.rows.len() + 1, false); if line { *t.hl.last_mut().unwrap() = true; } let n = t.rows.iter().map(|r| r.len()).max().unwrap_or(0);
        if t.cols.len() > n && n > 0 { let e = t.vl.last().copied().unwrap_or(false); t.cols.truncate(n); t.vl.truncate(n); t.vl.push(e); }
        while t.cols.len() < n { let c = if pair { if t.cols.len() % 2 == 0 { 'r' } else { 'l' } } else { 'c' }; t.cols.push(c); t.vl.push(false); } t.vl.resize(t.cols.len() + 1, false); if pair { t.gap = 0.24; } t
    }

    // ---- công thức ----
    fn mlist(&mut self, raw: &str) -> Vec<M> {
        if self.depth > 60 { return vec![]; } let mut p = self.sub(raw); let mut o: Vec<M> = vec![];
        while let Some(c) = p.peek() { p.i += 1; match c {
            _ if c.is_whitespace() => {}
            '\\' => { let n = p.name(); if !p.expand(&n) { p.mcmd(&n, &mut o); } }
            '{' => { p.i -= 1; let r = p.group('{', '}'); let v = p.mlist(&r); o.push(M::Row(v)); }
            '^' | '_' => { p.ws(); let r = p.arg(); let v = if matches!(r.trim(), "*" | "\\ast" | "\\star") { vec![M::Ch('*', Cls::Ord)] } else { p.mlist(&r) }; script(&mut o, c == '^', v); }
            '\'' => { let mut n = 1; while p.peek() == Some('\'') { n += 1; p.i += 1; } script(&mut o, true, vec![M::Ch(['′', '″', '‴'][n.min(3) - 1], Cls::Ord)]); }
            '~' => o.push(M::Sp(0.3)), '}' | '&' | '$' => {}
            ',' if o.last().is_some_and(|m| matches!(m, M::Ch(c, _) if c.is_ascii_digit())) && p.peek().is_some_and(|c| c.is_ascii_digit()) => o.push(M::Ch(',', Cls::Ord)),
            _ => o.push(ch(c)),
        } }
        self.d.unknown.extend(std::mem::take(&mut p.d.unknown)); self.fuel = p.fuel; o
    }
    fn delim(&mut self) -> char { self.ws(); let Some(c) = self.peek() else { return '.' }; self.i += 1; if c != '\\' { return match c { '<' => '⟨', '>' => '⟩', c => c }; } match self.name().as_str() { "{" | "lbrace" => '{', "}" | "rbrace" => '}', "|" | "Vert" | "lVert" | "rVert" => '∥', "langle" => '⟨', "rangle" => '⟩', "lfloor" => '⌊', "rfloor" => '⌋', "lceil" => '⌈', "rceil" => '⌉', "vert" | "lvert" | "rvert" => '|', "lbrack" => '[', "rbrack" => ']', "uparrow" => '↑', "downarrow" => '↓', _ => '.' } }
    fn margs(&mut self) -> Vec<M> { let r = self.arg(); self.mlist(&r) }
    fn mcmd(&mut self, n: &str, o: &mut Vec<M>) {
        if let Some((c, k)) = symbol(n) { o.push(if "∑∏∫∬".contains(c) { M::Op(c.into(), !"∫∬".contains(c)) } else { M::Ch(c, k) }); return; }
        match n {
            "frac" | "dfrac" | "tfrac" | "cfrac" | "binom" | "dbinom" | "tbinom" => { let (a, b) = (self.margs(), self.margs()); let bin = n.ends_with("binom"); let f = M::Frac(a, b, if bin { 3 } else { match n { "dfrac" | "cfrac" => 1, "tfrac" => 2, _ => 0 } }); o.push(if bin { M::Del('(', vec![f], ')') } else { f }); }
            "sqrt" => { let k = self.opt().map(|k| self.mlist(&k)).unwrap_or_default(); let a = self.margs(); o.push(M::Sqrt(k, a)); }
            "vec" | "overrightarrow" | "vv" | "vt" | "overleftarrow" => { let a = self.margs(); o.push(M::Acc(if n == "overleftarrow" { '←' } else { '→' }, a)); }
            "overline" | "bar" => { let a = self.margs(); o.push(M::Acc('¯', a)); } "underline" => { let a = self.margs(); o.push(M::Acc('_', a)); }
            "widehat" | "hat" | "wideparen" | "overarc" | "arc" => { let a = self.margs(); o.push(M::Acc(if n.ends_with("hat") { '^' } else { '⌢' }, a)); } "widetilde" | "tilde" => { let a = self.margs(); o.push(M::Acc('~', a)); }
            "dot" | "ddot" => { let a = self.margs(); o.push(M::Acc(if n == "dot" { '.' } else { ':' }, a)); }
            "overbrace" | "underbrace" => { let a = self.margs(); o.push(M::Acc(if n == "overbrace" { '⏞' } else { '⏟' }, a)); }
            "left" => { let l = self.delim(); let a = self.i; let mut d = 1; let mut e = self.i; while self.i < self.s.len() { if self.peek() == Some('\\') { let q = self.i; self.i += 1; let w = self.name(); if w == "left" { d += 1; } if w == "right" { d -= 1; if d == 0 { e = q; break; } } } else { self.i += 1; } } if d > 0 { e = self.s.len(); } let raw: String = self.s[a..e].iter().collect(); let r = if d == 0 { self.delim() } else { '.' }; let v = self.mlist(&raw); o.push(M::Del(l, v, r)); }
            "right" => { self.delim(); } "middle" => { let c = self.delim(); o.push(M::Ch(if c == '|' { '∣' } else { c }, Cls::Rel)); }
            "limits" | "nolimits" | "displaylimits" => if let Some(M::Op(_, l)) = o.last_mut() { *l = n != "nolimits"; },
            "text" | "textrm" | "mbox" | "textbf" | "textit" | "hbox" | "textnormal" | "textup" | "textsf" => { let r = self.arg(); let v = self.inl_keep(&r); o.push(M::Txt(v)); }
            "mathbb" | "Bbb" => { let r = self.arg(); for c in r.trim().chars() { o.push(M::Ch(match c { 'R' => 'ℝ', 'N' => 'ℕ', 'Z' => 'ℤ', 'Q' => 'ℚ', 'C' => 'ℂ', c => c }, Cls::Ord)); } }
            "mathrm" | "mathbf" | "mathit" | "mathcal" | "mathscr" | "mathfrak" | "mathsf" | "boldsymbol" | "bm" | "pmb" | "ensuremath" | "mathop" | "mathbin" | "mathrel" | "mathord" | "smash" | "mathstrut" => { let v = self.margs(); if n == "mathop" { if let [M::Txt(t)] = &v[..] { if let [In::Word(w, _)] = &t[..] { o.push(M::Op(w.clone(), true)); return; } } } o.push(M::Row(v)); }
            "operatorname" => { let r = self.arg(); o.push(M::Op(r.trim().into(), false)); }
            "sin" | "cos" | "tan" | "cot" | "log" | "ln" | "lg" | "exp" | "arcsin" | "arccos" | "arctan" | "deg" | "dim" | "ker" | "arg" | "sinh" | "cosh" | "tanh" | "sec" | "csc" | "hom" => o.push(M::Op(n.into(), false)), "tg" | "cotg" | "arccot" => o.push(M::Op(n.into(), false)),
            "lim" | "max" | "min" | "sup" | "inf" | "det" | "gcd" | "limsup" | "liminf" | "Pr" => o.push(M::Op(n.into(), true)),
            "heva" | "hoac" => { let r = self.arg(); let mut t = self.grid(&r, "", true, false, if n == "heva" { '{' } else { '[' }, '.'); t.cols.iter_mut().for_each(|c| *c = 'l'); t.gap = 0.1; o.push(M::Tab(t)); }
            "begin" => { let e = self.arg(); let e = e.trim(); let b = e.trim_end_matches('*'); let sp = if matches!(b, "array" | "alignedat") { self.opt(); self.arg() } else { self.opt(); String::new() }; let raw = self.body(e);
                let (l, r) = match b { "pmatrix" => ('(', ')'), "bmatrix" => ('[', ']'), "vmatrix" => ('|', '|'), "Vmatrix" => ('∥', '∥'), "Bmatrix" => ('{', '}'), "cases" | "dcases" => ('{', '.'), _ => ('.', '.') };
                let mut t = self.grid(&raw, &sp, true, matches!(b, "aligned" | "align" | "split" | "alignedat" | "eqnarray"), l, r); if b.ends_with("cases") { t.cols.iter_mut().for_each(|c| *c = 'l'); } if b == "array" && t.cols.len() > 1 && t.cols[0] == 'r' && t.cols[1] == 'l' { t.gap = 0.25; } o.push(M::Tab(t)); }
            "end" => { self.arg(); }
            "overset" | "stackrel" => { let (ra, rb) = (self.arg(), self.arg()); let b = self.mlist(&rb); if let Some(c) = match ra.trim() { "\\frown" | "\\smallfrown" => Some('⌢'), "\\to" | "\\rightarrow" | "\\longrightarrow" => Some('→'), _ => None } { o.push(M::Acc(c, b)); return; } let a = self.mlist(&ra); o.push(M::Over { b, top: a, bot: vec![] }); } "underset" => { let (a, b) = (self.margs(), self.margs()); o.push(M::Over { b, top: vec![], bot: a }); }
            "xrightarrow" | "xleftarrow" | "xlongequal" | "xRightarrow" => { let b = self.opt().map(|b| self.mlist(&b)).unwrap_or_default(); let a = self.margs(); o.push(M::Arrow(if n == "xleftarrow" { '←' } else { '→' }, a, b)); }
            "not" => { self.ws(); let c = self.peek(); let v = if c == Some('\\') { self.i += 1; let w = self.name(); let mut t = vec![]; self.mcmd(&w, &mut t); t } else { self.i += 1; c.map(ch).into_iter().collect() }; o.push(match v[..] { [M::Ch('=', _)] => M::Ch('≠', Cls::Rel), [M::Ch('∈', _)] => M::Ch('∉', Cls::Rel), [M::Ch('⊂', _)] => M::Ch('⊄', Cls::Rel), _ => M::Strike(v) }); }
            "cancel" | "bcancel" | "xcancel" => { let a = self.margs(); o.push(M::Strike(a)); } "boxed" | "fbox" => { let a = self.margs(); o.push(M::Boxed(a)); }
            "pmod" => { let mut a = self.margs(); a.insert(0, M::Op("mod".into(), false)); a.insert(1, M::Sp(0.2)); o.push(M::Sp(0.3)); o.push(M::Del('(', a, ')')); } "bmod" | "mod" => o.push(M::Op("mod".into(), false)),
            "," | "thinspace" => o.push(M::Sp(0.17)), ":" | ">" | "medspace" => o.push(M::Sp(0.22)), ";" | "thickspace" => o.push(M::Sp(0.28)), " " | "\n" | "enspace" => o.push(M::Sp(0.3)), "quad" => o.push(M::Sp(1.0)), "qquad" => o.push(M::Sp(2.0)), "hspace" => { self.arg(); o.push(M::Sp(0.5)); }
            "\\" | "newline" => o.push(M::Sp(1.0)),
            "|" => o.push(M::Ch('∥', Cls::Ord)), "{" | "lbrace" => o.push(M::Ch('{', Cls::Open)), "}" | "rbrace" => o.push(M::Ch('}', Cls::Close)), "langle" | "rangle" => o.push(M::Ch(if n == "langle" { '⟨' } else { '⟩' }, Cls::Ord)),
            "%" | "#" | "$" | "&" | "_" => o.push(M::Ch(n.chars().next().unwrap(), Cls::Ord)),
            "ce" => { let r = self.arg(); let v = self.ce(&r); o.push(M::Row(v)); } "pu" => { let r = self.arg(); let v = self.pu(&r); o.push(M::Row(v)); } "SI" | "qty" | "num" | "si" | "unit" | "ang" => { let v = self.si(n); o.push(M::Row(v)); }
            "textcolor" => { self.opt(); self.arg(); let v = self.margs(); o.push(M::Row(v)); } "color" | "label" | "tag" | "phantom" | "hphantom" | "vphantom" | "vspace" => { self.opt(); self.arg(); }
            "displaystyle" | "textstyle" | "scriptstyle" | "!" | "big" | "Big" | "bigg" | "Bigg" | "bigl" | "bigr" | "Bigl" | "Bigr" | "biggl" | "biggr" | "Biggl" | "Biggr" | "bigm" | "Bigm" | "biggm" | "nonumber" | "notag" | "mathchoice" | "allowbreak" | "nolinebreak" | "rm" | "bf" | "it" | "cal" | "strut" | "relax" | "/" | "True" | "hfill" | "hline" | "centering" | "null" | "allowdisplaybreaks" | "large" | "Large" | "small" => {}
            _ => self.warn(n),
        }
    }
    /// Chữ trong công thức: giữ khoảng trắng ở hai đầu.
    fn inl_keep(&mut self, r: &str) -> Vec<In> { let mut v = self.inl(r); if r.starts_with([' ', '~']) { v.insert(0, In::Sp); } if r.trim_start().len() > 0 && r.ends_with([' ', '~']) { v.push(In::Sp); } v }
    /// Công thức hóa học kiểu mhchem: số sau nguyên tố là chỉ số dưới.
    fn ce(&mut self, raw: &str) -> Vec<M> {
        let q: Vec<char> = raw.chars().collect(); let mut o: Vec<M> = vec![]; let mut i = 0; let up = |s: &str| M::Txt(vec![In::Word(s.into(), Sty::default())]); let grab = |i: &mut usize| -> String { let mut s = String::new(); if q.get(*i) == Some(&'{') { *i += 1; while *i < q.len() && q[*i] != '}' { s.push(q[*i]); *i += 1; } *i += 1; } else { while *i < q.len() && (q[*i].is_ascii_digit() || q[*i] == '+' || q[*i] == '-') { s.push(q[*i]); *i += 1; } } s }; let mut tail = false;
        while i < q.len() { let c = q[i]; let rest: String = q[i..q.len().min(i + 4)].iter().collect(); match c {
            '$' => { i += 1; let mut t = String::new(); while i < q.len() && q[i] != '$' { t.push(q[i]); i += 1; } i += 1; let v = self.mlist(&t); o.extend(v); }
            _ if rest.starts_with("->") || rest.starts_with("<=>") || rest.starts_with("<->") || rest.starts_with("<-") => { let two = rest.starts_with("<=>") || rest.starts_with("<->"); let back = rest.starts_with("<-") && !two; i += if two { 3 } else { 2 }; if q.get(i) == Some(&'>') { i += 1; } let mut a = vec![vec![], vec![]]; for s in &mut a { if q.get(i) == Some(&'[') { i += 1; let mut t = String::new(); while i < q.len() && q[i] != ']' { t.push(q[i]); i += 1; } i += 1; let plain = t.contains(['$', '\\']) || t.contains("t^") || t.chars().any(|c| c.is_lowercase() && !"aeghilnorstu".contains(c)) && !t.contains(char::is_uppercase); *s = if plain { words(self.mlist(&t.replace('$', ""))) } else { self.ce(&t) }; } } let b = a.pop().unwrap(); let a = a.pop().unwrap(); o.push(if two && a.is_empty() && b.is_empty() { M::Ch('⇌', Cls::Rel) } else { M::Arrow(if two { '⇌' } else if back { '←' } else { '→' }, a, b) }); tail = false; }
            '^' if tail => { i += 1; let s = grab(&mut i); let v = s.chars().map(|c| M::Ch(if c == '-' { '−' } else { c }, Cls::Ord)).collect(); if s.is_empty() { o.push(M::Ch('↑', Cls::Ord)); } else { script(&mut o, true, v); } }
            '^' => { i += 1; o.push(M::Ch('↑', Cls::Ord)); } '_' => { i += 1; let s = grab(&mut i); let v = self.mlist(&s); script(&mut o, false, v); }
            '\\' => { let s: String = q[i..].iter().collect(); let s = s.split_whitespace().next().unwrap_or("").to_string(); i += s.chars().count().max(1); let v = self.mlist(&s); o.extend(v); }
            '0'..='9' => { let mut s = String::new(); while i < q.len() && q[i].is_ascii_digit() { s.push(q[i]); i += 1; } let v = s.chars().map(|c| M::Ch(c, Cls::Ord)).collect::<Vec<_>>(); if tail { script(&mut o, false, v); } else { o.extend(v); o.push(M::Sp(0.08)); } }
            '+' | '-' if tail && q.get(i + 1).is_none_or(|c| c.is_whitespace()) && i > 0 && !q[i - 1].is_whitespace() => { i += 1; script(&mut o, true, vec![M::Ch(if c == '-' { '−' } else { '+' }, Cls::Ord)]); }
            '+' => { i += 1; o.push(M::Ch('+', Cls::Bin)); tail = false; } '-' => { i += 1; o.push(M::Ch('−', Cls::Ord)); } '=' => { i += 1; o.push(M::Ch('=', Cls::Ord)); } '#' => { i += 1; o.push(M::Ch('≡', Cls::Ord)); } ' ' => { i += 1; tail = false; } '(' | '[' => { i += 1; o.push(M::Ch(c, Cls::Ord)); tail = false; } ')' | ']' => { i += 1; o.push(M::Ch(c, Cls::Ord)); tail = true; }
            'v' if q.get(i + 1).is_none_or(|c| c.is_whitespace()) && (i == 0 || q[i - 1].is_whitespace()) => { i += 1; o.push(M::Ch('↓', Cls::Ord)); }
            _ if c.is_alphabetic() => { let mut s = String::from(c); i += 1; while i < q.len() && q[i].is_lowercase() && c.is_uppercase() { s.push(q[i]); i += 1; } o.push(up(&s)); tail = true; }
            _ => { i += 1; o.push(M::Ch(if c == '*' { '⋅' } else { c }, Cls::Ord)); } } }
        o
    }
    /// Đơn vị kiểu \pu: `25 g/mol`, `mol L-1`, `1.6e-19 C`.
    fn pu(&mut self, r: &str) -> Vec<M> {
        let mut o = vec![]; for (k, w) in r.split_whitespace().enumerate() { if k > 0 { o.push(M::Sp(0.25)); } let c: Vec<char> = w.chars().collect(); if c.first().is_some_and(|c| c.is_ascii_digit() || *c == '-') { let t = match w.split_once(['e', 'E']) { Some((a, b)) => format!("{a}\\cdot 10^{{{b}}}"), None => w.to_string() }; o.extend(self.mlist(&t.replace('.', "{,}"))); continue; }
            let mut t = String::new(); let mut i = 0; while i < c.len() { if c[i] == '\\' { let a = i; i += 1; while i < c.len() && c[i].is_ascii_alphabetic() { i += 1; } t.extend(&c[a..i]); t.push(' '); continue; } if (c[i] == '-' || c[i].is_ascii_digit()) && i > 0 && c[i - 1].is_alphabetic() { let a = i; i += 1; while i < c.len() && c[i].is_ascii_digit() { i += 1; } t += &format!("^{{{}}}", c[a..i].iter().collect::<String>()); continue; } if c[i] == '.' { t += "\\cdot "; } else { t.push(c[i]); } i += 1; } let v = self.mlist(&join_unit(&t)); o.push(M::Row(v)); } o
    }
    fn si(&mut self, n: &str) -> Vec<M> {
        self.opt(); let a = self.arg(); let two = matches!(n, "SI" | "qty"); let (num, unit) = if two { let b = self.arg(); (Some(a), Some(b)) } else if n == "num" { (Some(a), None) } else if n == "ang" { return self.mlist(&format!("{a}^\\circ")); } else { (None, Some(a)) };
        let mut o = vec![]; if let Some(a) = num { let a = match a.split_once('e') { Some((m, e)) => format!("{}\\cdot 10^{{{e}}}", m.trim()), None => a }; let a = a.replace("+-", "\\pm ").replace('x', "\\times "); o.extend(self.mlist(&a.replace('.', "{,}"))); }
        if let Some(u) = unit { let mut s = u.replace('.', "\\cdot "); let list = [("per", "/"), ("kilogram", "kg"), ("kilo", "k"), ("centi", "c"), ("milli", "m"), ("micro", "\\mu "), ("nano", "n"), ("pico", "p"), ("mega", "M"), ("giga", "G"), ("deci", "d"), ("hecto", "h"), ("meter", "m"), ("metre", "m"), ("second", "s"), ("minute", "\\text{ph}"), ("hour", "h"), ("day", "\\text{ngày}"), ("gram", "g"), ("newton", "N"), ("joule", "J"), ("watt", "W"), ("volt", "V"), ("ampere", "A"), ("ohm", "\\Omega "), ("kelvin", "K"), ("celsius", "^\\circ C"), ("degreeCelsius", "^\\circ C"), ("hertz", "Hz"), ("pascal", "Pa"), ("bar", "bar"), ("mole", "mol"), ("mol", "mol"), ("molar", "M"), ("liter", "l"), ("litre", "l"), ("squared", "^2"), ("cubed", "^3"), ("percent", "\\%"), ("coulomb", "C"), ("tesla", "T"), ("weber", "Wb"), ("henry", "H"), ("farad", "F"), ("becquerel", "Bq"), ("electronvolt", "eV"), ("eV", "eV"), ("degree", "^\\circ "), ("cm", "cm"), ("mm", "mm"), ("km", "km"), ("kg", "kg"), ("m", "m"), ("s", "s"), ("g", "g"), ("kJ", "kJ"), ("mL", "mL"), ("L", "L"), ("N", "N"), ("J", "J"), ("W", "W"), ("V", "V"), ("A", "A"), ("K", "K"), ("Pa", "Pa"), ("Hz", "Hz")];
            // square, cubic, tothe đứng trước hoặc có đối số
            let c: Vec<char> = s.chars().collect(); let mut t = String::new(); let mut i = 0; let mut pre = ""; while i < c.len() { if c[i] != '\\' { t.push(c[i]); i += 1; continue; } let a = i + 1; i += 1; while i < c.len() && c[i].is_ascii_alphabetic() { i += 1; } let n: String = c[a..i].iter().collect(); match n.as_str() { "square" => { pre = "^2"; continue; } "cubic" => { pre = "^3"; continue; } "tothe" => { t.push('^'); continue; } _ => {} } match list.iter().find(|x| x.0 == n) { Some(x) => { t += x.1; let small = ["kilo", "centi", "milli", "micro", "nano", "pico", "mega", "giga", "deci", "hecto", "per"].contains(&n.as_str()); let next = c.get(i) == Some(&'\\') && !small; if !small && !pre.is_empty() { t += pre; pre = ""; } if next { let r: String = c[i + 1..].iter().take_while(|c| c.is_ascii_alphabetic()).collect(); if !matches!(r.as_str(), "per" | "squared" | "cubed" | "tothe") { t += "\\cdot "; } } } None => { t += &format!("\\{n} "); } } } s = t; if !o.is_empty() { o.push(M::Sp(0.2)); } let v = self.mlist(&join_unit(&s)); o.push(M::Row(v)); }
        o
    }
    /// Bảng biến thiên soạn bằng tkz-tab.
    fn picture(&mut self, raw: &str) { match if self.depth > 40 { None } else { tikz::read(self, raw) } { Some(p) => { if p.odd { self.d.tikz += 1; } self.cur.push(In::Pic(p)); } None => { self.d.tikz += 1; self.cur.push(In::Fig(None)); } } }
    fn vary(&mut self, raw: &str) -> Option<Vary> {
        let i = raw.find("\\tkzTabInit")?; let mut p = self.sub(&raw[i + 11..]); p.opt(); let (a, b) = (p.arg(), p.arg()); let mut v = Vary::default();
        for h in commas(&a) { let (t, k) = h.rsplit_once('/').unwrap_or((&h, "1")); let t = self.inl(t.trim()); v.heads.push((t, k.trim().parse().unwrap_or(1.0))); } for x in commas(&b) { let x = self.inl(x.trim()); v.xs.push(x); }
        while p.i < p.s.len() { if p.peek() != Some('\\') { p.i += 1; continue; } p.i += 1; match p.name().as_str() {
            "tkzTabLine" => { let r = p.arg(); let c = commas(&r).iter().map(|s| self.inl(s.trim())).collect(); v.rows.push(VRow::Line(c)); }
            "tkzTabVar" => { p.opt(); let r = p.arg(); let c = commas(&r).iter().map(|s| { let q = slashes(s); (q[0].trim().to_string(), q[1..].iter().map(|t| self.inl(t.trim())).collect()) }).collect(); v.rows.push(VRow::Var(c)); }
            _ => {} } }
        if v.xs.len() < 2 || v.heads.is_empty() { None } else { Some(v) }
    }
}
/// Trong nhãn mũi tên, chữ thường liền nhau như `xt`, `as` viết như chữ chứ không như tích các biến.
fn words(v: Vec<M>) -> Vec<M> { let mut o: Vec<M> = vec![]; for (k, m) in v.iter().enumerate() { if k > 0 && matches!(v[k - 1], M::Ch(',', _)) { o.push(M::Sp(0.2)); } o.push(m.clone()); } o }
fn hi(mut v: Vec<In>) -> Vec<In> { for x in &mut v { if let In::Word(_, s) = x { s.hi = true; } } v }
fn accent(n: &str) -> Option<char> { Some(match n { "'" => '\u{301}', "`" => '\u{300}', "~" => '\u{303}', "^" => '\u{302}', "h" => '\u{309}', "d" => '\u{323}', "u" => '\u{306}', "H" => return None, _ => return None }) }
pub fn alph(k: i32) -> char { (b'a' + ((k - 1).clamp(0, 25)) as u8) as char }
fn roman(k: i32) -> String { let mut k = k; let mut s = String::new(); for (v, r) in [(10, "x"), (9, "ix"), (5, "v"), (4, "iv"), (1, "i")] { while k >= v { s += r; k -= v; } } s }
fn number(t: &str, k: i32) -> String {
    let mut s = t.to_string(); for (n, v) in [("\\arabic", k.to_string()), ("\\alph", alph(k).to_string()), ("\\Alph", alph(k).to_ascii_uppercase().to_string()), ("\\roman", roman(k)), ("\\Roman", roman(k).to_uppercase())] { for e in ["*", "{enumi}", "{enumii}", "{enumiii}"] { s = s.replace(&format!("{n}{e}"), &v); } } s
}
/// Nhãn viết tắt kiểu `[a)]`, `[1.]`.
fn short(s: &str) -> String { if s.contains('\\') && s.contains('*') { return s.into(); } let c: Vec<char> = s.chars().collect(); let alone = |k: usize| (k == 0 || !c[k - 1].is_alphabetic()) && c.get(k + 1).is_none_or(|d| !d.is_alphabetic()); for (q, r) in [('1', "\\arabic*"), ('a', "\\alph*"), ('A', "\\Alph*"), ('i', "\\roman*"), ('I', "\\Roman*")] { if let Some(k) = (0..c.len()).find(|&k| c[k] == q && alone(k)) { return format!("{}{r}{}", c[..k].iter().collect::<String>(), c[k + 1..].iter().collect::<String>()); } } s.into() }
/// Đi qua mã ở mức ngoài cùng; `f` nhận vị trí, trả về số ký tự cần nhảy qua khi gặp chỗ ngắt.
fn scan(s: &[char], mut f: impl FnMut(usize) -> usize) {
    let (mut i, mut br, mut env, mut dl) = (0, 0, 0, false); let at = |i: usize, t: &str| t.chars().enumerate().all(|(k, c)| s.get(i + k) == Some(&c));
    while i < s.len() { if br == 0 && env == 0 && !dl { let k = f(i); if k > 0 { i += k; continue; } }
        match s[i] { '\\' => { if at(i, "\\begin{") { env += 1; i += 6; } else if at(i, "\\end{") { env -= 1; i += 4; } else { i += 2; } continue; } '{' => br += 1, '}' => br -= 1, '$' => dl = !dl, _ => {} } i += 1; }
}
fn items(raw: &str, names: &[&str]) -> Vec<String> {
    let s: Vec<char> = raw.chars().collect(); let mut cut = vec![]; scan(&s, |i| { for n in names { let l = n.chars().count() + 1; if s[i] == '\\' && n.chars().enumerate().all(|(k, c)| s.get(i + 1 + k) == Some(&c)) && s.get(i + l).is_none_or(|c| !c.is_ascii_alphabetic()) { cut.push((i, i + l)); return l; } } 0 });
    (0..cut.len()).map(|k| s[cut[k].1..cut.get(k + 1).map_or(s.len(), |c| c.0)].iter().collect::<String>()).map(|t: String| t.strip_prefix('*').map(String::from).unwrap_or(t)).collect()
}
fn cells(raw: &str) -> Vec<Vec<String>> {
    let s: Vec<char> = raw.chars().collect(); let mut o = vec![vec![]]; let mut a = 0; let grab = |a: usize, b: usize| s[a..b].iter().collect::<String>();
    scan(&s, |i| { if s[i] == '&' { o.last_mut().unwrap().push(grab(a, i)); a = i + 1; 1 } else if s[i] == '\\' && s.get(i + 1) == Some(&'\\') { o.last_mut().unwrap().push(grab(a, i)); o.push(vec![]); let mut j = i + 2; if s.get(j) == Some(&'*') { j += 1; } let mut k = j; while s.get(k).is_some_and(|c| c.is_whitespace()) { k += 1; } if s.get(k) == Some(&'[') && s[k..].iter().take(9).any(|c| *c == ']') { while s[k] != ']' { k += 1; } j = k + 1; } a = j; j - i } else { 0 } });
    o.last_mut().unwrap().push(grab(a.min(s.len()), s.len())); o
}
fn sep(raw: &str, c: char) -> Vec<String> { let s: Vec<char> = raw.chars().collect(); let mut o = vec![]; let mut a = 0; scan(&s, |i| if s[i] == c { o.push(s[a..i].iter().collect()); a = i + 1; 1 } else { 0 }); o.push(s[a.min(s.len())..].iter().collect()); o }
/// Đơn vị nhiều chữ như `mol`, `kg` viết liền thành một chữ.
fn join_unit(s: &str) -> String { let mut o = String::new(); let mut w = String::new(); let mut cmd = false; let mut deep = 0; for c in s.chars().chain(['\u{1}']) { if c.is_alphabetic() && !cmd && deep == 0 { w.push(c); continue; } if !w.is_empty() { if w.chars().count() > 1 { o += &format!("\\text{{{w}}}"); } else { o += &w; } w.clear(); } if c == '\\' { cmd = true; } else if !c.is_alphabetic() { cmd = false; } match c { '{' => deep += 1, '}' => deep -= 1, _ => {} } if c != '\u{1}' { o.push(c); } } o }
fn commas(s: &str) -> Vec<String> { sep(s, ',') }
fn slashes(s: &str) -> Vec<String> { sep(s, '/') }
fn expand_spec(s: &str) -> Vec<char> { let mut q = P { s: s.chars().collect(), ..Default::default() }; let mut o = vec![]; while let Some(c) = q.peek() { if c == '*' { q.i += 1; let n: usize = q.arg().trim().parse().unwrap_or(1); let b = q.arg(); for _ in 0..n.min(40) { o.extend(b.chars()); } } else { o.push(c); q.i += 1; } } o }
fn script(o: &mut Vec<M>, up: bool, v: Vec<M>) {
    match o.last_mut() { Some(M::Scr { sup, sub, .. }) if (up && sup.is_empty()) || (!up && sub.is_empty()) => { *(if up { sup } else { sub }) = v; return; } Some(M::Scr { sup, .. }) if up && matches!(sup[..], [M::Ch('′' | '″' | '‴', _)]) => { sup.extend(v); return; } _ => {} }
    let b = o.pop().unwrap_or(M::Row(vec![])); let lim = matches!(&b, M::Op(_, true)) || matches!(&b, M::Acc('⏞' | '⏟', _)); let (sup, sub) = if up { (v, vec![]) } else { (vec![], v) }; o.push(M::Scr { b: Box::new(b), sup, sub, lim });
}
fn ch(c: char) -> M { use Cls::*; let (c, k) = match c { '+' => ('+', Bin), '-' | '−' => ('−', Bin), '*' => ('⋅', Bin), '=' | '<' | '>' | '≤' | '≥' | '≠' | '≈' | '→' | '⇒' | '⇔' | '∈' => (c, Rel), ':' => (':', Bin), ',' | ';' => (c, Punct), '(' | '[' => (c, Open), ')' | ']' => (c, Close), _ => (c, Ord) }; M::Ch(c, k) }
/// Lệnh ký hiệu đơn.
pub fn symbol(n: &str) -> Option<(char, Cls)> {
    use Cls::*; Some(match n {
        "alpha" => ('α', Ord), "beta" => ('β', Ord), "gamma" => ('γ', Ord), "delta" => ('δ', Ord), "epsilon" | "varepsilon" => ('ε', Ord), "zeta" => ('ζ', Ord), "eta" => ('η', Ord), "theta" | "vartheta" => ('θ', Ord), "iota" => ('ι', Ord), "kappa" => ('κ', Ord), "lambda" => ('λ', Ord), "mu" => ('μ', Ord), "nu" => ('ν', Ord), "xi" => ('ξ', Ord), "pi" => ('π', Ord), "rho" => ('ρ', Ord), "sigma" => ('σ', Ord), "tau" => ('τ', Ord), "phi" | "varphi" => ('φ', Ord), "chi" => ('χ', Ord), "psi" => ('ψ', Ord), "omega" => ('ω', Ord),
        "Gamma" => ('Γ', Ord), "Delta" => ('Δ', Ord), "Theta" => ('Θ', Ord), "Lambda" => ('Λ', Ord), "Xi" => ('Ξ', Ord), "Pi" => ('Π', Ord), "Sigma" => ('Σ', Ord), "Phi" => ('Φ', Ord), "Psi" => ('Ψ', Ord), "Omega" => ('Ω', Ord),
        "le" | "leq" | "leqslant" => ('≤', Rel), "ge" | "geq" | "geqslant" => ('≥', Rel), "ne" | "neq" => ('≠', Rel), "approx" => ('≈', Rel), "equiv" => ('≡', Rel), "sim" | "backsim" => ('∼', Rel), "cong" => ('≅', Rel), "lt" => ('<', Rel), "gt" => ('>', Rel),
        "in" => ('∈', Rel), "notin" => ('∉', Rel), "ni" => ('∋', Rel), "subset" => ('⊂', Rel), "supset" => ('⊃', Rel), "subseteq" => ('⊆', Rel), "supseteq" => ('⊇', Rel), "nmid" => ('∤', Rel), "nparallel" => ('∦', Rel), "complement" => ('∁', Ord), "blacksquare" => ('■', Ord), "diamond" | "lozenge" => ('◊', Ord), "propto" => ('∝', Rel), "nexists" => ('∄', Ord), "hookrightarrow" => ('→', Rel), "curvearrowright" => ('→', Rel), "varDelta" => ('Δ', Ord), "varOmega" => ('Ω', Ord), "varPhi" => ('Φ', Ord), "nsubset" | "not\\subset" => ('⊄', Rel), "perp" | "bot" => ('⊥', Rel), "parallel" => ('⫽', Rel), "mid" => ('∣', Rel),
        "to" | "rightarrow" | "longrightarrow" => ('→', Rel), "leftarrow" | "gets" | "longleftarrow" => ('←', Rel), "leftrightarrow" => ('↔', Rel), "mapsto" | "longmapsto" => ('↦', Rel), "Rightarrow" | "Longrightarrow" | "implies" => ('⇒', Rel), "Leftarrow" => ('⇐', Rel), "Leftrightarrow" | "iff" | "Longleftrightarrow" => ('⇔', Rel), "rightleftharpoons" => ('⇌', Rel), "nearrow" => ('↗', Rel), "searrow" => ('↘', Rel), "uparrow" => ('↑', Ord), "downarrow" => ('↓', Ord),
        "pm" => ('±', Bin), "mp" => ('∓', Bin), "times" => ('×', Bin), "div" => ('÷', Bin), "cdot" => ('⋅', Bin), "circ" => ('∘', Bin), "cup" => ('∪', Bin), "cap" => ('∩', Bin), "setminus" | "backslash" | "smallsetminus" => ('∖', Bin), "ast" | "star" => ('*', Bin), "bullet" => ('•', Bin), "wedge" | "land" => ('Λ', Bin), "vee" | "lor" => ('V', Bin),
        "infty" => ('∞', Ord), "varnothing" | "emptyset" => ('∅', Ord), "forall" => ('∀', Ord), "exists" => ('∃', Ord), "partial" => ('∂', Ord), "nabla" => ('∇', Ord), "degree" => ('°', Ord), "prime" => ('′', Ord), "angle" => ('∠', Ord), "triangle" | "vartriangle" => ('△', Ord), "square" | "Box" => ('□', Ord), "ell" => ('ℓ', Ord), "hbar" => ('ℏ', Ord),
        "ldots" | "dots" | "dotsc" => ('…', Ord), "cdots" | "dotsb" => ('⋯', Ord), "vdots" => ('⋮', Ord), "ddots" => ('⋱', Ord), "colon" => (':', Punct), "vert" | "lvert" | "rvert" => ('|', Ord),
        "sum" => ('∑', Ord), "prod" => ('∏', Ord), "int" | "oint" => ('∫', Ord), "iint" => ('∬', Ord), "lnot" | "neg" => ('¬', Ord), "therefore" => ('⇒', Rel), "imath" => ('ı', Ord), "jmath" => ('ȷ', Ord), "R" => ('ℝ', Ord), "N" => ('ℕ', Ord), "Z" => ('ℤ', Ord), "Q" => ('ℚ', Ord), _ => return None })
}

/// Thay `\input{ten}` bằng nội dung file con. `get` nhận tên như trong mã, trả về mã của file đó.
pub fn inputs(src: &str, get: &mut dyn FnMut(&str) -> Option<String>) -> String { fn go(src: &str, get: &mut dyn FnMut(&str) -> Option<String>, d: usize, left: &mut usize) -> String {
    let src = strip(src); if d > 5 { return src; } let mut o = String::new(); let mut s = &src[..]; loop {
        let Some((i, k)) = ["\\input{", "\\include{", "\\subfile{"].iter().filter_map(|k| s.find(k).map(|i| (i, k.len()))).min() else { o.push_str(s); return o }; o.push_str(&s[..i]); let r = &s[i + k..]; let Some(e) = r.find('}') else { o.push_str(&s[i..]); return o }; if *left > 0 { *left -= 1; if let Some(t) = get(r[..e].trim()) { let t = match (t.find("\\begin{document}"), t.rfind("\\end{document}")) { (Some(a), Some(b)) if a < b => t[a + 16..b].to_string(), _ => t }; o.push_str(&go(&t, get, d + 1, left)); } } s = &r[e + 1..]; } }
    go(src, get, 0, &mut 200) }
/// Bỏ đáp án, lời giải viết thẳng trong bài, và dấu hiệu tô riêng phương án đúng.
fn hide_answers(d: &mut Doc) {
    let text = |v: &[In]| -> String { let mut o = String::new(); for x in v.iter().take(14) { match x { In::Word(w, _) => o.push_str(w), In::Sp => o.push(' '), _ => o.push('\u{1}') } } o.trim_start().to_lowercase() };
    let is = |t: &str, open: bool| ANSWER.iter().any(|k| t.strip_prefix(k).is_some_and(|r| { let r = r.trim_start(); let r = ["chi tiết", "đúng", "tham khảo", "ngắn gọn"].iter().find_map(|k| r.strip_prefix(k)).unwrap_or(r).trim_start(); r.is_empty() || r.starts_with([':', '.']) || r.starts_with('\u{1}') && !open }));
    let asked = d.b.iter().any(|b| matches!(b, Bl::Q(_))); let mut skip = 0; let mut o = vec![];
    for mut b in std::mem::take(&mut d.b) {
        match &mut b {
            Bl::Title(v) => { let t = text(v); skip = if ANSWER.iter().any(|k| t.starts_with(k) && !k.starts_with("trả")) { d.solutions += 1; 2 } else if skip == 2 && !t.starts_with("đề") { 2 } else { 0 }; }
            Bl::Q(_) if skip == 1 => skip = 0,
            Bl::P { lead, ins, center, .. } if lead.is_empty() => { let t = text(ins); if skip == 1 && t.starts_with("phần ") { skip = 0; } if skip == 0 && is(&t, true) { d.solutions += 1; if *center && t.chars().count() < 24 { skip = 2; } else if asked { skip = 1; } continue; }
                if skip == 0 { if let Some(k) = (1..ins.len()).find(|k| matches!(ins[k - 1], In::Br) && is(&text(&ins[*k..]), true)) { ins.truncate(k - 1); d.solutions += 1; if asked { o.push(b); skip = 1; continue; } } } }
            Bl::Ch { opts, .. } => { let mark = |v: &Vec<In>| { let mut any = false; v.iter().all(|x| match x { In::Word(_, s) => { any = true; s.hi || s.bold || s.under } _ => true }) && any }; let n = opts.iter().filter(|v| mark(v)).count(); if n == 1 { for x in opts.iter_mut().find(|v| mark(v)).unwrap() { if let In::Word(_, s) = x { s.hi = false; s.bold = false; s.under = false; } } } }
            _ => {}
        }
        if skip == 0 || skip == 1 && matches!(b, Bl::Q(_)) { o.push(b); }
    }
    // cả đề nằm sau chữ "Lời giải" thì thà chép thừa còn hơn mất bài
    d.b = o;
}
/// Đề không đánh dấu câu nào thì coi mỗi mục, hoặc mỗi đoạn, là một câu để vẫn thêm bớt dòng được.
pub fn ensure_questions(d: &mut Doc) {
    if d.b.iter().any(|b| matches!(b, Bl::Q(_))) { return; } let leads = d.b.iter().any(|b| matches!(b, Bl::P { lead, indent: 0, .. } if !lead.is_empty()));
    let mut o = vec![]; for b in std::mem::take(&mut d.b) { match b { Bl::P { lead, ins, center, indent: 0 } if !lead.is_empty() => { o.push(Bl::Q(lead)); o.push(Bl::P { lead: vec![], ins, center, indent: 0 }); } b => { if !leads && matches!(b, Bl::P { center: false, .. }) { o.push(Bl::Q(vec![])); } o.push(b); } } } d.b = o;
}

#[cfg(test)]
mod tests {
    use super::*;
    fn plain(v: &[In]) -> String { v.iter().map(|i| match i { In::Word(w, _) => w.clone(), In::Sp => " ".into(), In::Math(m, _) => format!("${}", m.len()), In::Br => "/".into(), _ => "#".into() }).collect() }
    fn qs(s: &str) -> Vec<String> { parse(s).b.iter().filter_map(|b| if let Bl::Q(v) = b { Some(plain(v)) } else { None }).collect() }
    fn opts(s: &str) -> Vec<Vec<String>> { parse(s).b.iter().filter_map(|b| if let Bl::Ch { opts, .. } = b { Some(opts.iter().map(|o| plain(o)).collect()) } else { None }).collect() }
    #[test] fn questions_in_every_common_form() {
        assert_eq!(qs("\\begin{ex}A\\end{ex}\\begin{ex}%[2D1]\nB\\end{ex}\\begin{bt}C\\end{bt}"), ["Câu 1.", "Câu 2.", "Bài 1."]);
        assert_eq!(qs("\\begin{enumerate}\\item A \\begin{enumerate}\\item x\\end{enumerate}\\item B\\end{enumerate}"), ["Câu 1.", "Câu 2."]);
        assert_eq!(qs("\\begin{enumerate}[label=\\textbf{Câu \\arabic*:}, start=4]\\item A\\item B\\end{enumerate}"), ["Câu 4:", "Câu 5:"]);
        assert_eq!(qs("\\textbf{Câu 7.} Cho\n\nBài 2 (1,5 điểm): Tính\n\nCâu này không phải nhãn"), ["Câu 7.", "Bài 2 (1,5 điểm):"]);
        assert_eq!(qs("\\begin{questions}\\question A \\begin{choices}\\choice 1\\CorrectChoice 2\\end{choices}\\question B\\end{questions}"), ["Câu 1.", "Câu 2."]);
        assert_eq!(qs("Đoạn một.\n\nĐoạn hai.").len(), 2);
    }
    #[test] fn answers_never_reach_the_board() {
        let all = |s: &str| parse(s).b.iter().map(|b| match b { Bl::P { ins, .. } => plain(ins), Bl::Ch { opts, .. } => opts.iter().map(|o| plain(o)).collect(), Bl::Title(v) | Bl::Q(v) | Bl::Side(v) => plain(v), Bl::EndSide => String::new() }).collect::<Vec<_>>().join("|");
        assert_eq!(all("\\begin{ex}Tính\\dapso{12}\\dongcham{12}\\shortans{7}\\loigiai{9}\\end{ex}"), "Câu 1.|Tính");
        assert_eq!(all("\\textbf{Câu 1.} Tính\n\n\\textbf{Đáp án: A}\n\nVì thế\n\n\\textbf{Câu 2.} Đáp án nào đúng?\\\\Lời giải: 23"), "Câu 1.|Tính|Câu 2.|Đáp án nào đúng?");
        assert_eq!(all("\\begin{ex}A\\end{ex}\\section*{ĐÁP ÁN}1A 2B\n\n\\begin{ex}B\\end{ex}"), "Câu 1.|A");
        let d = parse("\\begin{ex}\\choice{a}{\\True \\textbf{b}}{c}{d}\\end{ex}"); assert!(d.b.iter().any(|b| matches!(b, Bl::Ch { opts, .. } if matches!(&opts[1][0], In::Word(_, s) if !s.bold))));
    }
    #[test] fn own_commands_counters_and_files() {
        assert_eq!(qs("\\newcounter{q}\\newcommand{\\cau}{\\stepcounter{q}\\textbf{Câu \\theq.} }\\begin{document}\\cau Một \\cau Hai\\end{document}"), ["Câu 1.", "Câu 2."]);
        assert_eq!(qs("\\newtheorem{ch}{Câu hỏi}\\begin{document}\\begin{ch}A\\end{ch}\\begin{ch}B\\end{ch}\\end{document}"), ["Câu hỏi 1.", "Câu hỏi 2."]);
        let mut get = |f: &str| if f == "c1" { Some("\\begin{ex}A\\end{ex}\\input{c1}".into()) } else { None }; assert!(qs(&inputs("\\input{c1}% \\input{c1}\n\\input{x}", &mut get)).len() >= 1);
    }
    #[test] fn figures_beside_text() {
        let pic = "\\begin{tikzpicture}\\draw (0,0)--(1,1);\\end{tikzpicture}"; let side = |s: &str| parse(s).b.iter().filter(|b| matches!(b, Bl::Side(_))).count();
        assert_eq!(side(&format!("\\begin{{ex}}\\immini{{Chữ}}{{{pic}}}\\end{{ex}}")), 1); assert_eq!(side(&format!("\\begin{{wrapfigure}}{{r}}{{4cm}}{pic}\\end{{wrapfigure}} Chữ")), 1);
        assert_eq!(side(&format!("\\begin{{minipage}}{{5cm}}Chữ\\end{{minipage}}\\hfill\\begin{{minipage}}{{4cm}}{pic}\\end{{minipage}}")), 1);
    }
    #[test] fn structures_and_circuits() {
        let pics = |s: &str| { let d = parse(s); assert!(d.unknown.is_empty() && d.tikz == 0, "{s}: {:?}", d.unknown); d.b.iter().flat_map(|b| if let Bl::P { ins, .. } = b { ins.clone() } else { vec![] }).filter_map(|i| if let In::Pic(p) = i { Some((p.lines.len(), p.labels.len())) } else { None }).collect::<Vec<_>>() };
        assert_eq!(pics("\\chemfig{CH_2=CH_2}"), []); assert_eq!(pics("\\chemfig{*6(-=-=-=)}"), [(9, 0)]); assert_eq!(pics("\\chemfig{CH_3-C(=[1]O)-[7]OH}"), [(4, 4)]); assert_eq!(pics("\\chemfig{**6(-(-NO_2)-----)}"), [(8, 1)]);
        for k in ["R", "vR", "C", "L", "battery", "battery1", "lamp", "ammeter", "voltmeter", "D", "led", "spst", "ncs", "sV", "V", "I", "fuse"] { let p = pics(&format!("\\begin{{circuitikz}}\\draw (0,0) to[{k},l=$x$,i=$I$] (3,0) -- (3,2);\\end{{circuitikz}}")); assert!(p.len() == 1 && p[0].0 >= 5 && p[0].1 >= 2, "{k} {p:?}"); }
    }
    #[test] fn units_and_arrows() {
        let m = |s: &str| parse(s).b.iter().find_map(|b| if let Bl::P { ins, .. } = b { ins.iter().find_map(|i| if let In::Math(m, _) = i { Some(format!("{m:?}")) } else { None }) } else { None }).unwrap();
        assert!(!m("\\si{\\kilogram}").contains("gram")); assert!(m("\\ce{N2 + 3H2 <=>[xt][t^\\circ] 2NH3}").contains("Arrow('⇌'")); assert_eq!(parse("\\pu{25 g/mol}").unknown.len(), 0);
    }
    #[test] fn choices_in_every_common_form() {
        let w = vec![vec!["một", "hai", "ba", "bốn"]]; for s in ["\\choice{một}{\\True hai}{ba}{bốn}", "\\choice\n{một}\n{hai}% ghi chú\n{ba}\n{\\True bốn}", "Câu 1. Hỏi?\\\\ A. một \\quad B. hai \\quad C. ba \\quad D. bốn", "Hỏi\n\n\\textbf{A.} một\\hfill \\textbf{B.} hai \\textbf{C.} ba \\textbf{D.} bốn", "\\begin{enumerate}[label=\\Alph*.]\\item một\\item hai\\item ba\\item bốn\\end{enumerate}", "\\begin{enumerate}[A.]\\item một\\item hai\\item ba\\item bốn\\end{enumerate}"] { assert_eq!(opts(s), w, "{s}"); }
    }
    #[test] fn answers_and_comments_stay_hidden() { let d = parse("\\begin{ex}Đề % bí mật\n\\choice{a}{b}{c}{\\True d}\\loigiai{Đáp số \\begin{tikzpicture}\\end{tikzpicture}}\\end{ex}\\begin{solution}zz\\end{solution}"); let t = format!("{:?}", d.b); assert!(!t.contains("bí") && !t.contains("Đáp") && !t.contains("zz")); assert_eq!((d.solutions, d.tikz), (2, 0)); assert!(d.unknown.is_empty()); }
    #[test] fn math_structure() {
        let mut p = P::default(); let f = p.mlist("\\frac12"); assert!(matches!(&f[..], [M::Frac(a, b, 0)] if a.len() == 1 && b.len() == 1)); assert!(matches!(&p.mlist("x_1^2")[..], [M::Scr { sup, sub, .. }] if sup.len() == 1 && sub.len() == 1)); assert!(matches!(&p.mlist("f''")[..], [_, ..]));
        assert!(matches!(&p.mlist("2,5")[1], M::Ch(',', Cls::Ord))); assert!(matches!(&p.mlist("a, b")[1], M::Ch(',', Cls::Punct))); assert!(matches!(&p.mlist("\\left(\\left[a\\right]\\right.")[..], [M::Del('(', v, '.')] if matches!(v[..], [M::Del('[', _, ']')])));
        assert!(matches!(&p.mlist("\\heva{&x=1\\\\&y=2}")[..], [M::Tab(t)] if t.rows.len() == 2 && t.l == '{')); assert!(matches!(&p.mlist("\\lim\\limits_{x\\to0}")[..], [M::Scr { lim: true, .. }])); assert!(matches!(&p.mlist("a\\not=b")[1], M::Ch('≠', _)));
        let c = p.ce("Fe2(SO4)3"); assert_eq!(c.iter().filter(|m| matches!(m, M::Scr { .. })).count(), 3); assert!(matches!(&p.ce("SO4^2-")[..], [M::Txt(_), M::Scr { sup, sub, .. }] if sup.len() == 2 && sub.len() == 1));
    }
    #[test] fn own_macros() { let d = parse("\\newcommand{\\R}{\\mathbb{R}}\\newcommand{\\cb}[2][3]{\\sqrt[#1]{#2}}\\begin{document}Cho $\\R, \\cb{x}, \\cb[4]{y}$\\end{document}"); let t = format!("{:?}", d.b); assert!(t.contains('ℝ') && t.contains("Ch('3'") && t.contains("Ch('4'"), "{t}"); }
}
