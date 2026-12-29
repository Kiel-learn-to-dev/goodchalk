//! Ô gõ chữ dùng chung: có bàn phím nhỏ để bấm bằng bút, và nhận bàn phím thường.
use crate::app::{Act, App, Btn, ACC, BAR, LINE, SEL, SUB, TXT};
use crate::gpu::Panel;
use windows::core::Result;

/// Đang hỏi việc gì. Thêm công cụ cần gõ chữ thì thêm một biến ở đây, một dòng ở `keys`, và một nhánh trong `App::answer`.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Ask { PdfPages, System, Ham, Bien, Khung, /// phương trình hóa học
    HoaPt, /// tên chất hữu cơ
    HuuCo, /// hình tọa độ phẳng
    Oxy }
impl Ask {
    /// Các hàng phím bấm. `⌫` xóa, `↵` xuống dòng.
    fn keys(self) -> &'static [&'static str] { match self { Ask::PdfPages => &["12345⌫", "67890-,"], Ask::System => &["789xy≤≥⌫", "456+-<>↵", "1230,/;="], Ask::Ham => &["x789+-√ⓢ⌫", "y456*/^ⓒ↵", "=123()|ⓣ", "0,πe[];ⓛ"], Ask::Bien => &["x789+-√ⓢ⌫", "y456*/^ⓒ", "=123()|ⓣ", "0,πe[];ⓛ"],
        Ask::Oxy => &["xyt=+-()⌫", "789/^√;,↵", "4560:ABCM", "123 duvIO"], Ask::Khung => &["789x:⌫", "456y;↵", "1230-,/π"], Ask::HoaPt => &["CHONSPKFI⌫", "ABMZaeglnu", "0123456789", "+→⇌|()[]^v", "°,x "], Ask::HuuCo => &["qwertyuiop⌫", "asdfghjkl-", "zxcvbnm, ", "CONBFS=#()", "0123456789"] } }
    /// Nhiều dòng thì Enter là xuống dòng, xong bấm nút hoặc Ctrl+Enter.
    fn lines(self) -> usize { match self { Ask::System | Ask::Oxy => 6, Ask::Ham => 3, Ask::Khung => 2, _ => 1 } }
}
/// Phím bấm một lần ra cả tên hàm.
fn ten_ham(c: char) -> Option<&'static str> { match c { 'ⓢ' => Some("sin "), 'ⓒ' => Some("cos "), 'ⓣ' => Some("tan "), 'ⓛ' => Some("ln "), _ => None } }
pub struct Entry { pub kind: Ask, pub p: Panel, title: String, hint: String, pub text: Vec<char>, at: usize, err: String, pub keys: Vec<Btn>, pub dirty: bool }

impl App {
    /// Mở ô gõ. Chữ gõ dở lần trước được giữ lại nếu `start` trống.
    pub unsafe fn ask(&mut self, kind: Ask, title: &str, hint: &str, start: &str) -> Result<()> {
        let s = self.s; let text: Vec<char> = if start.is_empty() { self.typed.get(&kind).cloned().unwrap_or_default() } else { start.into() }.chars().collect();
        let rows = kind.keys(); let cols = rows.iter().map(|r| r.chars().count()).max().unwrap_or(1) as f32; let (kw, kh) = (52.0, 44.0); let w = (cols * kw + 28.0).max(if matches!(kind, Ask::HoaPt | Ask::Oxy) { 760.0 } else { 440.0 }); let box_h = kind.lines() as f32 * 28.0 + 14.0; let y0 = 44.0 + box_h + 30.0; let h = y0 + rows.len() as f32 * kh + 62.0;
        let mut keys = vec![]; let x0 = (w - cols * kw) / 2.0; let mut add = |x: f32, y: f32, w: f32, h: f32, a: Act, l: String| keys.push(Btn { r: [x * s, y * s, (x + w) * s, (y + h) * s], a, label: l });
        for (j, r) in rows.iter().enumerate() { for (i, c) in r.chars().enumerate() { add(x0 + i as f32 * kw, y0 + j as f32 * kh, kw - 4.0, kh - 4.0, Act::Type(c), match c { '↵' => "Dòng".into(), '⌫' => "Xóa".into(), ' ' => "Cách".into(), '-' if kind != Ask::PdfPages => "−".into(), '*' => "×".into(), c => ten_ham(c).map_or(c.to_string(), |t| t.trim().into()) }); } }
        add(w - 240.0, h - 50.0, 106.0, 38.0, Act::EntryEnd(false), "Thôi".into()); add(w - 126.0, h - 50.0, 112.0, 38.0, Act::EntryEnd(true), "Xong".into());
        self.pop = None; self.entry = Some(Entry { kind, p: self.g.panel(w * s, h * s)?, title: title.into(), hint: hint.into(), at: text.len(), text, err: String::new(), keys, dirty: true }); self.dirty = true; Ok(())
    }
    pub fn entry_pos(&self) -> (f32, f32) { self.entry.as_ref().map_or((0.0, 0.0), |e| (((self.g.w as f32 + self.left() - e.p.w) / 2.0).floor(), (self.top() + 26.0 * self.s).floor())) }
    /// Một ký tự từ bàn phím hoặc từ phím bấm trên ô.
    pub unsafe fn type_char(&mut self, c: char) -> Result<()> {
        let Some(e) = &mut self.entry else { return Ok(()) }; e.err.clear(); e.dirty = true; self.dirty = true;
        match c {
            '\u{8}' | '⌫' => if e.at > 0 { e.at -= 1; e.text.remove(e.at); }, '\u{1b}' => return self.entry_end(false), '\n' => return self.entry_end(true),
            '\r' | '↵' => { if e.kind.lines() == 1 { return self.entry_end(true); } if e.text.iter().filter(|c| **c == '\n').count() + 1 < e.kind.lines() { e.text.insert(e.at, '\n'); e.at += 1; } }
            '=' if e.at > 0 && matches!(e.text[e.at - 1], '<' | '>') => e.text[e.at - 1] = if e.text[e.at - 1] == '<' { '≤' } else { '≥' },
            c if ten_ham(c).is_some() => for c in ten_ham(c).unwrap().chars() { e.text.insert(e.at, c); e.at += 1; },
            c if !c.is_control() && e.text.len() < 400 => { e.text.insert(e.at, c); e.at += 1; } _ => {}
        }
        Ok(())
    }
    pub fn entry_key(&mut self, k: u16) { let Some(e) = &mut self.entry else { return }; let line = |e: &Entry, i: usize| e.text[..i].iter().rposition(|c| *c == '\n').map_or(0, |p| p + 1); match k { 0x25 => e.at = e.at.saturating_sub(1), 0x27 => e.at = (e.at + 1).min(e.text.len()), 0x24 => e.at = line(e, e.at), 0x23 => e.at = e.text[e.at..].iter().position(|c| *c == '\n').map_or(e.text.len(), |p| e.at + p), 0x2E => if e.at < e.text.len() { e.text.remove(e.at); }, 0x26 => { let a = line(e, e.at); if a > 0 { let b = line(e, a - 1); e.at = (b + e.at - a).min(a - 1); } } 0x28 => if let Some(p) = e.text[e.at..].iter().position(|c| *c == '\n') { let c = e.at - line(e, e.at); let b = e.at + p + 1; let end = e.text[b..].iter().position(|c| *c == '\n').map_or(e.text.len(), |p| b + p); e.at = (b + c).min(end); }, _ => return } e.dirty = true; self.dirty = true; }
    pub unsafe fn entry_end(&mut self, ok: bool) -> Result<()> {
        let Some(e) = &self.entry else { return Ok(()) }; let (kind, t) = (e.kind, e.text.iter().collect::<String>()); self.typed.insert(kind, t.clone()); self.dirty = true;
        if ok { if let Some(m) = self.answer(kind, &t)? { if let Some(e) = &mut self.entry { e.err = m; e.dirty = true; } return Ok(()); } } self.entry = None; self.bar_dirty = true; Ok(())
    }
    pub unsafe fn draw_entry(&mut self) -> Result<()> {
        let Some(e) = &mut self.entry else { return Ok(()) }; if !e.dirty { return Ok(()); } e.dirty = false; let s = self.s; let e = self.entry.as_ref().unwrap();
        let (mid, big, small) = (self.g.font(14.0 * s, false)?, self.g.font(20.0 * s, false)?, self.g.font(12.0 * s, false)?); let (key, word) = (self.g.font(17.0 * s, true)?, self.g.font(14.0 * s, true)?); let (w, h) = (e.p.w, e.p.h); let box_h = (e.kind.lines() as f32 * 28.0 + 14.0) * s;
        // chỗ con trỏ chữ đo bằng chính bộ dàn chữ nên khớp với mọi phông
        let head: String = e.text[..e.at].iter().rev().take_while(|c| **c != '\n').collect::<Vec<_>>().into_iter().rev().collect(); let row = e.text[..e.at].iter().filter(|c| **c == '\n').count() as f32; let cx = 24.0 * s + self.g.measure(&head, &big)?;
        self.g.draw(&e.p, |p| {
            p.round([0.0, 0.0, w, h], 5.0 * s, [0.6, 0.62, 0.65, 1.0]); p.round([1.0, 1.0, w - 1.0, h - 1.0], 4.5 * s, BAR); p.text(&e.title, &mid, [16.0 * s, 13.0 * s, w - 10.0, 40.0 * s], TXT);
            p.round([14.0 * s, 40.0 * s, w - 14.0 * s, 40.0 * s + box_h], 2.0 * s, ACC); p.round([14.0 * s + 1.5, 40.0 * s + 1.5, w - 14.0 * s - 1.5, 40.0 * s + box_h - 1.5], 2.0 * s, [1.0; 4]);
            for (i, l) in e.text.split(|c| *c == '\n').enumerate() { let t: String = l.iter().collect(); let y = (45.0 + 28.0 * i as f32) * s; p.text(&t, &big, [24.0 * s, y, w - 18.0 * s, y + 28.0 * s], TXT); }
            let y = (47.0 + 28.0 * row) * s; p.poly(&[[cx + 1.0, y], [cx + 1.0, y + 23.0 * s]], 1.6 * s, ACC);
            let (t, c) = if e.err.is_empty() { (&e.hint, SUB) } else { (&e.err, [0.75, 0.12, 0.1, 1.0]) }; p.text(t, &small, [16.0 * s, 45.0 * s + box_h, w - 10.0, 70.0 * s + box_h], c);
            for b in &e.keys { let r = b.r; let ok = b.a == Act::EntryEnd(true); p.round(r, 3.0 * s, LINE); p.round([r[0] + 1.0, r[1] + 1.0, r[2] - 1.0, r[3] - 1.0], 2.5 * s, if ok { ACC } else if matches!(b.a, Act::Type('⌫' | '↵')) { SEL } else { [1.0; 4] }); let m = (r[1] + r[3]) / 2.0; p.text(&b.label, if matches!(b.a, Act::Type(c) if !matches!(c, '⌫' | '↵')) { &key } else { &word }, [r[0], m - 12.0 * s, r[2], m + 14.0 * s], if ok { [1.0; 4] } else { TXT }); }
        })
    }
}
