//! Ô gõ chữ dùng chung: có bàn phím nhỏ để bấm bằng bút, và nhận bàn phím thường.
use crate::app::{Act, App, Btn, ACC, BAR, LINE, SEL, SUB, TXT};
use crate::gpu::Panel;
use bangphan::congthuc::{Hinh, Soan, Ve};
use bangphan::telex::Go;
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering::Relaxed};
use windows::core::Result;

/// Đang hỏi việc gì. Thêm công cụ cần gõ chữ thì thêm một biến ở đây, một dòng ở `keys`, và một nhánh trong `App::answer`.
/// Ô gõ công thức toán thì thêm vào `toan` nữa: gõ tới đâu hiện đúng dạng tới đó, chuỗi trả về viết theo `congthuc.rs`.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Ask { PdfPages, System, Ham, Bien, Khung, /// hệ bất phương trình một ẩn trên trục số
    Mot, /// phương trình hóa học
    HoaPt, /// tên chất hữu cơ
    HuuCo, /// công thức phân tử hoặc phức chất, để tìm đồng phân
    DongPhan, /// hình tọa độ phẳng
    Oxy, /// số đo của hình Lý
    Ly, /// tọa độ và phương trình trong Oxyz
    Xyz, /// góc lượng giác, diện tích, khối tròn xoay
    Goc, DienTich, TronXoay, /// số liệu biểu đồ, sơ đồ cây, Ven
    Cot, NhomSo, Hop, Cay, Ven, /// năng lượng, tốc độ, cân bằng, điện hóa, chuẩn độ
    PhanUng }
impl Ask {
    /// Ô chỉ có công thức hóa học: nhận đúng phím đã bấm dù bộ gõ tiếng Việt đang bật.
    pub fn hoa(self) -> bool { matches!(self, Ask::HoaPt | Ask::DongPhan | Ask::PhanUng) }
    /// Ô toán có cả chữ tiếng Việt như "góc", "tiếp tuyến".
    pub fn co_chu(self) -> bool { matches!(self, Ask::Oxy | Ask::Xyz | Ask::Ly) }
    pub fn toan(self) -> bool { matches!(self, Ask::System | Ask::Ham | Ask::Bien | Ask::Oxy | Ask::Mot | Ask::Xyz | Ask::Ly | Ask::Goc | Ask::DienTich | Ask::TronXoay) }
    /// Các hàng phím bấm. `⌫` xóa, `↵` xuống dòng. Ở ô toán: dấu cách là khe hở, dấu chấm là chỗ trống, chữ khoanh tròn là khuôn (xem `Soan::go`).
    fn keys(self) -> &'static [&'static str] { match self { Ask::PdfPages => &["12345⌫", "67890-,"], Ask::System => &["xyⒻ 789 +⌫", "≤≥√ 456 -↵", "<>( 123 *◀", "=;) 0,. .▶"], Ask::Ham | Ask::DienTich | Ask::TronXoay => &["xyⒻ²Ⓟ 789 +[⌫", "√ⓇⒷ() 456 -]↵", "ⓢⓒⓣⓞⒺ 123 *;◀", "Ⓛⓖⓛeπ 0,= ..▶"], Ask::Bien => &["xyⒻ²Ⓟ 789 +[⌫", "√ⓇⒷ() 456 -].", "ⓢⓒⓣⓞⒺ 123 *;◀", "Ⓛⓖⓛeπ 0,= ..▶"],
        Ask::Xyz => &["ABCDM√ 789 (⌫", "duvPQO 456 )↵", "xyzt=: 123 +◀", ";,⊥∥[] 0Ⓕ² -▶"],
        Ask::Ly => &["789 +⌫", "456 -π", "123 Ⓕ=", "0,; ◀▶"],
        Ask::Oxy => &["xyⒻ²√ 789 +⌫", "()tⓅ: 456 -↵", "ABCMI 123 =◀", "duvEH 0,; *▶"], Ask::Mot => &["xⒻ² 789 +⌫", "≤≥√ 456 -↵", "<>( 123 *◀", ".;) 0,. .▶"], Ask::Khung => &["789x:⌫", "456y;↵", "1230-,/π"], Ask::HoaPt => &["CHONSPKFI⌫", "ABMZaeglnu", "0123456789", "+→⇌|()[]^v", "°,x-ridst "], Ask::PhanUng => &["CHONSKaeg789⌫", "FIMnuZAls456↵", "ltPBrdq()123-", ":,→⇌+=^ 0/v"], Ask::DongPhan => &["CHONFBIPS⌫", "0123456789", "[]()+-aclr", "AMZdegnotu"], Ask::HuuCo => &["qwertyuiop⌫", "asdfghjkl-", "zxcvbnm, ", "CONBFS=#()", "0123456789"],
        Ask::Goc => &["π°Ⓕ√ 789 +⌫", "ⓢⓒⓣⓞ 456 -↵", "x=() 123 *◀", "αⓅ.. 0,. .▶"], Ask::Cot => &["12345%⌫", "67890,↵", ":;ABC◀▶"], Ask::NhomSo => &["12345[⌫", "67890)↵", ",;:-(◀▶"], Ask::Hop => &["12345 ⌫", "67890,↵", ":;ABC◀▶"], Ask::Cay => &["PABCD12345⌫", "()|'=67890↵", "SN:;/,% ◀▶"], Ask::Ven => &["ABCU12345⌫", "∩∪\\'67890↵", ":;?={}()⊂◀▶"] } }
    /// Nhiều dòng thì Enter là xuống dòng, xong bấm nút hoặc Ctrl+Enter.
    fn lines(self) -> usize { match self { Ask::Oxy | Ask::Xyz => 14, Ask::System | Ask::Mot => 8, Ask::Cot | Ask::NhomSo | Ask::Cay | Ask::Ven => 9, Ask::Hop => 5, Ask::Ham | Ask::Goc | Ask::DienTich | Ask::TronXoay | Ask::PhanUng => 6, Ask::Khung => 2, _ => 1 } }
}
pub struct Entry { pub kind: Ask, pub p: Panel, title: String, hint: String, pub text: Vec<char>, at: usize, err: String, pub keys: Vec<Btn>, pub dirty: bool, /// ô công thức, hình đã dàn và chiều cao khung gõ
    pub toan: Option<Soan>, hinh: Hinh, goc: [f32; 2], cao: f32, /// Ctrl+A: phím sau thay cả ô
    het: bool, /// từ đang nhập, và ô lúc bắt đầu từ đó
    tu: Go, dau: (Option<Soan>, Vec<char>, usize), /// công thức có hai cách đọc vì chưa biết kiểu gõ: chỗ bắt đầu, chữ đang ghi, cách kia
    ngo: Vec<(usize, String, String)> }
/// Bộ gõ đang ở kiểu VNI; nhớ lại qua các lần mở ô.
static VNI: AtomicBool = AtomicBool::new(false);
/// Kiểu gõ đã biết chắc: 0 chưa biết, 1 Telex, 2 VNI; cộng 4 nếu lấy từ UniKey đang chạy, còn lại là người dùng chọn hoặc nhận ra khi nhập.
static KIEU: AtomicU8 = AtomicU8::new(0);
fn kieu() -> (Option<bool>, bool) { let k = KIEU.load(Relaxed); (match k & 3 { 1 => Some(false), 2 => Some(true), _ => None }, k & 4 != 0) }
fn dat_kieu(k: Option<bool>, may: bool) { KIEU.store(match k { None => 0, Some(v) => 1 + v as u8 + if may { 4 } else { 0 } }, Relaxed); if let Some(v) = k { VNI.store(v, Relaxed); } }
/// Có bộ gõ UniKey đang chạy không, và có bộ gõ khác không.
unsafe fn bo_go() -> (bool, bool) {
    use windows::{core::PWSTR, Win32::{Foundation::CloseHandle, System::{ProcessStatus::*, Threading::*}}}; let mut v = [0u32; 2048]; let mut n = 0u32; let (mut uni, mut khac) = (false, false);
    if K32EnumProcesses(v.as_mut_ptr(), std::mem::size_of_val(&v) as u32, &mut n).as_bool() { for &p in &v[..n as usize / 4] { let Ok(h) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, p) else { continue }; let mut t = [0u16; 520]; let mut l = 520u32;
        if QueryFullProcessImageNameW(h, PROCESS_NAME_FORMAT(0), PWSTR(t.as_mut_ptr()), &mut l).is_ok() { let t = String::from_utf16_lossy(&t[..l as usize]).to_lowercase(); let t = t.rsplit('\\').next().unwrap_or(""); uni |= t.contains("unikey"); khac |= t.contains("evkey") || t.contains("openkey") || t.contains("vietkey") || t.contains("gotiengviet"); } let _ = CloseHandle(h); } }
    (uni, khac)
}
/// Mỗi lần mở ô: UniKey đang chạy thì theo kiểu gõ nó đã lưu. Bộ gõ khác không cho biết kiểu gõ thì để trống, khi cần sẽ hỏi.
unsafe fn kieu_unikey() {
    use windows::{core::w, Win32::System::Registry::*}; let (mut v, mut n) = (0u32, 4u32); let co = RegGetValueW(HKEY_CURRENT_USER, w!("Software\\PkLong\\UniKey"), w!("InputMethod"), RRF_RT_REG_DWORD, None, Some(&mut v as *mut u32 as *mut _), Some(&mut n)).is_ok();
    static MOT: std::sync::Once = std::sync::Once::new(); if co { MOT.call_once(|| VNI.store(v == 1, Relaxed)); }
    if co && v < 2 && matches!(bo_go(), (true, false)) { dat_kieu(Some(v == 1), true); } else if kieu().1 { dat_kieu(None, false); }
}
static IME_TAT: AtomicBool = AtomicBool::new(false);
const EM: f32 = 25.0;

impl App {
    /// Mở ô gõ. Chữ gõ dở lần trước được giữ lại nếu `start` trống.
    pub unsafe fn ask(&mut self, kind: Ask, title: &str, hint: &str, start: &str) -> Result<()> {
        let text: Vec<char> = if start.is_empty() { self.typed.get(&kind).cloned().unwrap_or_default() } else { start.into() }.chars().collect();
        let toan = kind.toan().then(|| { let t = text.iter().collect::<String>(); if kind.co_chu() { Soan::co_chu(&t, kind.lines()) } else { Soan::new(&t, kind.lines()) } }); let cao = if toan.is_some() { if kind.lines() > 1 { 92.0 } else { 62.0 } } else { kind.lines() as f32 * 28.0 + 14.0 };
        if kind.hoa() || kind == Ask::HuuCo || kind.toan() { kieu_unikey(); } let (p, keys) = self.xep(kind, cao)?; self.pop = None; self.entry = Some(Entry { kind, p, title: title.into(), hint: hint.into(), at: text.len(), text, err: String::new(), keys, dirty: true, toan, hinh: Hinh::default(), goc: [0.0; 2], cao, het: false, tu: Go::moi(VNI.load(Relaxed), kieu().0, kieu().1), dau: (None, vec![], 0), ngo: vec![] }); self.dirty = true; Ok(())
    }
    /// Xếp phím và dựng tấm nền cho khung gõ cao `box_h`.
    unsafe fn xep(&self, kind: Ask, box_h: f32) -> Result<(Panel, Vec<Btn>)> {
        let s = self.s; let toan = kind.toan(); let (kw, kh) = (52.0, 44.0); let rows = kind.keys(); let rong = |r: &str| r.chars().map(|c| if toan && c == ' ' { 10.0 } else { kw }).sum::<f32>(); let cols = rows.iter().map(|r| rong(r)).fold(kw, f32::max);
        let w = (cols + 28.0).max(if matches!(kind, Ask::HoaPt | Ask::PhanUng) { 760.0 } else if toan { 620.0 } else { 440.0 }); let y0 = 44.0 + box_h + 30.0; let h = y0 + rows.len() as f32 * kh + 62.0;
        let mut keys = vec![]; let x0 = (w - cols) / 2.0; let mut add = |x: f32, y: f32, w: f32, h: f32, a: Act, l: String| keys.push(Btn { r: [x * s, y * s, (x + w) * s, (y + h) * s], a, label: l });
        for (j, r) in rows.iter().enumerate() { let mut x = x0; for c in r.chars() { if toan && c == ' ' { x += 10.0; continue; } if !(toan && c == '.') { add(x, y0 + j as f32 * kh, kw - 4.0, kh - 4.0, Act::Type(c), match c { '↵' => "Dòng".into(), '⌫' => "Xóa".into(), ' ' => "Cách".into(), '-' if kind != Ask::PdfPages => "−".into(), '*' => "×".into(), '◀' => "←".into(), '▶' => "→".into(), c => c.to_string() }); } x += kw; } }
        add(w - 240.0, h - 50.0, 106.0, 38.0, Act::EntryEnd(false), "Hủy".into()); add(w - 126.0, h - 50.0, 112.0, 38.0, Act::EntryEnd(true), "Xong".into());
        if kind == Ask::HoaPt && self.lab.la_lewis() { add(14.0, h - 50.0, 132.0, 38.0, Act::LabCho(false), "Mũi tên S → O".into()); add(152.0, h - 50.0, 132.0, 38.0, Act::LabCho(true), "Nối đôi S = O".into()); }
        Ok((self.g.panel(w * s, h * s)?, keys))
    }
    pub fn entry_tap(&mut self, x: f32, y: f32) { self.tu_het(); if let Some(e) = &mut self.entry { if let Some(t) = &mut e.toan { if y < (44.0 + e.cao) * self.s { e.het = false; t.cham(&e.hinh, [x - e.goc[0], y - e.goc[1]]); e.dirty = true; self.dirty = true; } } } }
    pub fn entry_paste(&mut self, t: &str) { self.tu_het(); if let Some(e) = &mut self.entry { if let Some(q) = &mut e.toan { if std::mem::take(&mut e.het) { q.xoa_het(); } q.dan_vao(&t.chars().filter(|c| *c != '\r').take(300).collect::<String>()); e.err.clear(); e.dirty = true; self.dirty = true; } } }
    pub fn entry_pos(&self) -> (f32, f32) { self.entry.as_ref().map_or((0.0, 0.0), |e| (((self.g.w as f32 + self.left() - e.p.w) / 2.0).floor(), (self.top() + 26.0 * self.s).floor())) }
    pub fn tu_het(&mut self) { if let Some(e) = &mut self.entry { e.tu.het(); } }
    /// Một ký tự từ bàn phím, có thể đã qua bộ gõ tiếng Việt. Ô toán nhận lại đúng phím đã bấm; ô có chữ tiếng Việt thì giữ dấu.
    pub unsafe fn type_key(&mut self, c: char, ms: u32) -> Result<()> {
        let Some(e) = &mut self.entry else { return Ok(()) }; let hoa = e.kind.hoa(); let ten = e.kind == Ask::HuuCo; e.tu.ten(ten); if !hoa && !ten && e.toan.is_none() { return self.type_char(c); }
        if e.het && c.is_alphanumeric() { e.het = false; e.tu.het(); if let Some(t) = &mut e.toan { t.xoa_het(); } else { e.text.clear(); e.at = 0; } }
        if !e.tu.doan.dang() { e.dau = (e.toan.clone(), e.text.clone(), e.at); }
        if hoa || ten { if let Some(w) = e.tu.tra_lai(c, ms) { (e.toan, e.text, e.at) = e.dau.clone(); for c in w.chars() { self.type_char(c)?; } } } let Some(e) = &mut self.entry else { return Ok(()) };
        let r = if hoa || ten { let Some(d) = e.tu.nhan(c, ms, hoa) else { return self.type_char(c) }; dat_kieu(e.tu.kieu, e.tu.may); let r = if e.kind == Ask::PhanUng { e.tu.viet_hoa().unwrap_or(d.tu) } else { d.tu }; let p = e.dau.2; e.ngo.retain(|q| q.0 != p); if let Some(k) = d.kia { e.ngo.push((p, r.clone(), k)); } r }
            else { let Some(r) = e.tu.doan.nhan(c, ms, hoa) else { return self.type_char(c) }; VNI.store(e.tu.doan.vni, Relaxed); if e.kind.co_chu() { e.tu.doan.chu_toan() } else { r } };
        (e.toan, e.text, e.at) = e.dau.clone(); e.err.clear(); e.dirty = true; self.dirty = true; for c in r.chars() { self.type_char(c)?; } self.ngo_nut(); Ok(())
    }
    /// Hai nút để chọn cách đọc khi chưa biết bộ gõ đang ở kiểu Telex hay VNI. Trả về true nếu còn chỗ chưa rõ.
    fn ngo_nut(&mut self) -> bool {
        let s = self.s; let lewis = self.lab.la_lewis(); let Some(e) = &mut self.entry else { return false }; e.keys.retain(|b| !matches!(b.a, Act::KieuGo(_)));
        let tu: Vec<String> = e.text.split(|c| !c.is_alphanumeric()).map(|w| w.iter().collect()).collect(); e.ngo.retain(|q| tu.contains(&q.1)); let Some(q) = e.ngo.last().cloned() else { return false };
        // chữ số là phím dấu của VNI, chữ cái là của Telex
        let vni = Go::la_vni(&q.1, &q.2); let y = e.p.h / s - 50.0; let x0 = if e.kind == Ask::HoaPt && lewis { 292.0 } else { 14.0 }; for (i, (t, k)) in [(&q.1, vni), (&q.2, !vni)].into_iter().enumerate() { let x = x0 + 92.0 * i as f32; e.keys.push(Btn { r: [x * s, y * s, (x + 86.0) * s, (y + 38.0) * s], a: Act::KieuGo(k), label: t.clone() }); }
        e.err = format!("Bộ gõ tiếng Việt đang bật. Bạn nhập {} hay {}?", q.1, q.2); e.dirty = true; self.dirty = true; true
    }
    /// Người dùng chọn cách đọc: sửa các chỗ đã nhập và nhớ kiểu gõ cho tới khi tắt app.
    pub fn kieu_go(&mut self, vni: bool) {
        dat_kieu(Some(vni), false); let Some(e) = &mut self.entry else { return }; for (_, a, b) in std::mem::take(&mut e.ngo) { if Go::la_vni(&a, &b) == vni { continue; } let (a, b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect()); let mut i = 0;
            while i + a.len() <= e.text.len() { if e.text[i..i + a.len()] == a[..] && (i == 0 || !e.text[i - 1].is_alphanumeric()) && e.text.get(i + a.len()).is_none_or(|c| !c.is_alphanumeric()) { e.text.splice(i..i + a.len(), b.iter().copied()); if e.at > i { e.at = (e.at + b.len()).saturating_sub(a.len()).max(i); } i += b.len(); } else { i += 1; } } }
        e.tu = Go::moi(vni, Some(vni), false); e.err.clear(); e.dirty = true; self.dirty = true; self.ngo_nut();
    }
    /// Một ký tự từ phím bấm trên ô, hoặc từ `type_key`.
    pub unsafe fn type_char(&mut self, c: char) -> Result<()> {
        let Some(e) = &mut self.entry else { return Ok(()) }; e.err.clear(); e.dirty = true; self.dirty = true;
        if let Some(t) = &mut e.toan { if c == '\u{1}' { e.het = true; return Ok(()); } if std::mem::take(&mut e.het) && !matches!(c, '\u{1b}' | '\n' | '\r' | '◀' | '▶') { t.xoa_het(); if matches!(c, '\u{8}' | '⌫') { return Ok(()); } } match c { '\u{8}' | '⌫' => t.xoa(), '\u{1b}' => return self.entry_end(false), '\n' => return self.entry_end(true), '\r' | '↵' => if e.kind.lines() == 1 { return self.entry_end(true); } else { t.xuong_dong(); }, '◀' => t.dich(-1), '▶' => t.dich(1), '\t' => t.go(' '), c => t.go(c) } return Ok(()); }
        if c == '\u{1}' { e.het = !e.text.is_empty(); return Ok(()); } if std::mem::take(&mut e.het) && (!c.is_control() || matches!(c, '\u{8}')) && !matches!(c, '◀' | '▶' | '↵') { e.text.clear(); e.at = 0; if matches!(c, '\u{8}' | '⌫') { return Ok(()); } }
        match c {
            '\u{8}' | '⌫' => if e.at > 0 { e.at -= 1; e.text.remove(e.at); }, '\u{1b}' => return self.entry_end(false), '\n' => return self.entry_end(true),
            '\r' | '↵' => { if e.kind.lines() == 1 { return self.entry_end(true); } if e.text.iter().filter(|c| **c == '\n').count() + 1 < e.kind.lines() { e.text.insert(e.at, '\n'); e.at += 1; } }
            '=' if e.at > 0 && matches!(e.text[e.at - 1], '<' | '>') => e.text[e.at - 1] = if e.text[e.at - 1] == '<' { '≤' } else { '≥' },
            '◀' => e.at = e.at.saturating_sub(1), '▶' => e.at = (e.at + 1).min(e.text.len()), c if !c.is_control() && e.text.len() < 400 => { e.text.insert(e.at, c); e.at += 1; } _ => {}
        }
        Ok(())
    }
    pub fn entry_key(&mut self, k: u16) { if matches!(k, 0x23..=0x28 | 0x2E) { self.tu_het(); } let Some(e) = &mut self.entry else { return };
        if let Some(t) = &mut e.toan { if matches!(k, 0x23..=0x28 | 0x2E) && std::mem::take(&mut e.het) && k == 0x2E { t.xoa_het(); e.dirty = true; self.dirty = true; return; } match k { 0x25 => t.dich(-1), 0x27 => t.dich(1), 0x24 => t.dau_dong(), 0x23 => t.cuoi_dong(), 0x2E => t.xoa_sau(), 0x26 => t.len_xuong(&e.hinh, false), 0x28 => t.len_xuong(&e.hinh, true), _ => return } e.dirty = true; self.dirty = true; return; }
        if matches!(k, 0x23..=0x28 | 0x2E) && std::mem::take(&mut e.het) && k == 0x2E { e.text.clear(); e.at = 0; e.dirty = true; self.dirty = true; return; }
        let line = |e: &Entry, i: usize| e.text[..i].iter().rposition(|c| *c == '\n').map_or(0, |p| p + 1); match k { 0x25 => e.at = e.at.saturating_sub(1), 0x27 => e.at = (e.at + 1).min(e.text.len()), 0x24 => e.at = line(e, e.at), 0x23 => e.at = e.text[e.at..].iter().position(|c| *c == '\n').map_or(e.text.len(), |p| e.at + p), 0x2E => if e.at < e.text.len() { e.text.remove(e.at); }, 0x26 => { let a = line(e, e.at); if a > 0 { let b = line(e, a - 1); e.at = (b + e.at - a).min(a - 1); } } 0x28 => if let Some(p) = e.text[e.at..].iter().position(|c| *c == '\n') { let c = e.at - line(e, e.at); let b = e.at + p + 1; let end = e.text[b..].iter().position(|c| *c == '\n').map_or(e.text.len(), |p| b + p); e.at = (b + c).min(end); }, _ => return } e.dirty = true; self.dirty = true; }
    pub unsafe fn entry_end(&mut self, ok: bool) -> Result<()> {
        if ok && self.ngo_nut() { return Ok(()); } let Some(e) = &mut self.entry else { return Ok(()) }; let (kind, t) = (e.kind, e.toan.as_ref().map_or_else(|| e.text.iter().collect::<String>(), |t| t.chuoi()));
        if ok && e.toan.as_mut().is_some_and(|t| t.trong()) { e.err = "Còn ô trống".into(); e.dirty = true; self.dirty = true; return Ok(()); } self.typed.insert(kind, t.clone()); self.dirty = true;
        if ok { if let Some(m) = self.answer(kind, &t)? { if let Some(e) = &mut self.entry { e.err = m; e.dirty = true; } return Ok(()); } } self.entry = None; self.bar_dirty = true; Ok(())
    }
    pub unsafe fn draw_entry(&mut self) -> Result<()> {
        // bộ gõ có sẵn của Windows gom cả từ rồi mới gửi, nên tắt nó trong ô toán
        let tat = self.entry.as_ref().is_some_and(|e| e.kind.hoa() || e.kind == Ask::HuuCo || (e.toan.is_some() && !e.kind.co_chu())); if IME_TAT.swap(tat, Relaxed) != tat { use windows::Win32::UI::Input::Ime::*; let _ = ImmAssociateContextEx(self.hwnd, HIMC::default(), if tat { 0 } else { IACE_DEFAULT }); }
        let dinh = self.top(); let Some(e) = &mut self.entry else { return Ok(()) }; if !e.dirty { return Ok(()); } e.dirty = false; let s = self.s;
        // ---- ô công thức: dàn chữ, khung cao dần theo phân số ----
        let mut fonts: Vec<(u32, bool, windows::Win32::Graphics::DirectWrite::IDWriteTextFormat, f32)> = vec![]; let g = &self.g;
        let mut fo = |z: f32, it: bool| -> Result<usize> { let k = (z * 8.0).round() as u32; if let Some(i) = fonts.iter().position(|f| f.0 == k && f.1 == it) { return Ok(i); } let f = g.font_toan(z, it)?; let c = g.chan(&f)?; fonts.push((k, it, f, c)); Ok(fonts.len() - 1) };
        let mut chu: Vec<(Vec<Ve>, f32, f32, [f32; 4])> = vec![]; let mut nhay = None; let mut moi = None;
        if let Some(t) = &e.toan {
            // đo bằng cỡ chữ gốc rồi nhân lên, đỡ phải đo lại cho từng cỡ
            let mut mem: std::collections::HashMap<(String, bool), f32> = Default::default(); let (f0, f1) = (g.font_toan(40.0, false)?, g.font_toan(40.0, true)?); let mut m = |t: &str, z: f32, it: bool| *mem.entry((t.to_string(), it)).or_insert_with(|| g.measure(t, if it { &f1 } else { &f0 }).unwrap_or(20.0)) * z / 40.0;
            let ngoac = if matches!(e.kind, Ask::System | Ask::Mot) && t.d.len() > 1 { 16.0 * s } else { 0.0 }; let (rw, rh) = (e.p.w - 52.0 * s - ngoac, (g.h as f32 - dinh - 376.0 * s).clamp(80.0 * s, 360.0 * s)); let mut em = EM * s; let mut h = t.dan(em, &mut m); let k = (rw / h.w).min(rh / h.h).min(1.0); if k < 1.0 { em *= k.max(0.35); h = t.dan(em, &mut m); }
            let cao = ((h.h / s + 18.0) / 10.0).ceil() * 10.0; if cao > e.cao { moi = Some((e.kind, cao)); e.cao = cao; } let gy = 40.0 * s + if t.max == 1 { (e.cao * s - h.h) / 2.0 } else { 7.0 * s }; e.goc = [26.0 * s + ngoac, gy]; nhay = t.cho(&h).map(|c| [c.x + e.goc[0], c.y0 + gy, c.y1 + gy]);
            if ngoac > 0.0 { let (x, a, b) = (22.0 * s, gy + 3.0 * s, gy + h.h - 3.0 * s); let c = (a + b) / 2.0; let q = 7.0 * s; chu.push((vec![Ve::Net(vec![[x + q, a], [x + q * 0.4, a + q * 0.3], [x + q * 0.2, a + q], [x + q * 0.2, c - q], [x, c - q * 0.2], [x - q * 0.35, c], [x, c + q * 0.2], [x + q * 0.2, c + q], [x + q * 0.2, b - q], [x + q * 0.4, b - q * 0.3], [x + q, b]], 1.6 * s)], 0.0, 0.0, TXT)); }
            chu.push((h.ve.clone(), e.goc[0], e.goc[1], TXT)); e.hinh = h;
            if let Some((k, c)) = moi { let (p, keys) = self.xep(k, c)?; let e = self.entry.as_mut().unwrap(); e.p = p; e.keys = keys; }
            for b in &self.entry.as_ref().unwrap().keys { if let Act::Type(c) = b.a { if let Some(q) = Soan::mau(c) { let h = q.dan(17.0 * s, &mut m); let k = ((b.r[2] - b.r[0] - 6.0 * s) / h.w).min(1.0); let h = if k < 1.0 { q.dan(17.0 * s * k, &mut m) } else { h }; chu.push((h.ve, (b.r[0] + b.r[2] - h.w) / 2.0, (b.r[1] + b.r[3] - h.h) / 2.0, TXT)); } } }
        }
        let mut ve_chu = vec![]; for (v, x, y, c) in &chu { for q in v { match q { Ve::Chu(a, b, z, it, t) => ve_chu.push((Some((t.clone(), fo(*z, *it)?)), vec![[a + x, b + y]], 0.0, *c)), Ve::Net(p, w) => ve_chu.push((None, p.iter().map(|p| [p[0] + x, p[1] + y]).collect(), *w, *c)), Ve::Trong(r) => ve_chu.push((None, vec![[r[0] + x, r[1] + y], [r[2] + x, r[1] + y], [r[2] + x, r[3] + y], [r[0] + x, r[3] + y], [r[0] + x, r[1] + y]], 1.2 * s, [0.55, 0.62, 0.72, 1.0])) } } }
        let e = self.entry.as_ref().unwrap();
        let (mid, big, small) = (self.g.font(14.0 * s, false)?, self.g.font(20.0 * s, false)?, self.g.font(12.0 * s, false)?); let (key, word) = (self.g.font(17.0 * s, true)?, self.g.font(14.0 * s, true)?); let (w, h) = (e.p.w, e.p.h); let box_h = e.cao * s;
        // chỗ con trỏ chữ đo bằng chính bộ dàn chữ nên khớp với mọi phông
        let head: String = e.text[..e.at].iter().rev().take_while(|c| **c != '\n').collect::<Vec<_>>().into_iter().rev().collect(); let row = e.text[..e.at].iter().filter(|c| **c == '\n').count() as f32; let cx = 24.0 * s + self.g.measure(&head, &big)?;
        self.g.draw(&e.p, |p| {
            p.round([0.0, 0.0, w, h], 5.0 * s, [0.6, 0.62, 0.65, 1.0]); p.round([1.0, 1.0, w - 1.0, h - 1.0], 4.5 * s, BAR); p.text(&e.title, &mid, [16.0 * s, 13.0 * s, w - 10.0, 40.0 * s], TXT);
            p.round([14.0 * s, 40.0 * s, w - 14.0 * s, 40.0 * s + box_h], 2.0 * s, ACC); p.round([14.0 * s + 1.5, 40.0 * s + 1.5, w - 14.0 * s - 1.5, 40.0 * s + box_h - 1.5], 2.0 * s, [1.0; 4]);
            if e.het && e.toan.is_some() { p.round([e.goc[0] - 3.0 * s, e.goc[1], e.goc[0] + e.hinh.w + 3.0 * s, e.goc[1] + e.hinh.h], 2.0 * s, SEL); }
            if e.toan.is_none() { for (i, l) in e.text.split(|c| *c == '\n').enumerate() { let t: String = l.iter().collect(); let y = (45.0 + 28.0 * i as f32) * s; if e.het { p.round([20.0 * s, y - 1.0 * s, w - 20.0 * s, y + 27.0 * s], 0.0, SEL); } p.text(&t, &big, [24.0 * s, y, w - 18.0 * s, y + 28.0 * s], TXT); }
            let y = (47.0 + 28.0 * row) * s; p.poly(&[[cx + 1.0, y], [cx + 1.0, y + 23.0 * s]], 1.6 * s, ACC); }
            let (t, c) = if e.err.is_empty() { (&e.hint, SUB) } else { (&e.err, [0.75, 0.12, 0.1, 1.0]) }; p.text(t, &small, [16.0 * s, 45.0 * s + box_h, w - 10.0, 70.0 * s + box_h], c);
            for b in &e.keys { let r = b.r; let ok = b.a == Act::EntryEnd(true); p.round(r, 3.0 * s, LINE); p.round([r[0] + 1.0, r[1] + 1.0, r[2] - 1.0, r[3] - 1.0], 2.5 * s, if ok { ACC } else if matches!(b.a, Act::Type('⌫' | '↵')) || b.a == Act::LabCho(bangphan::lewis::noi_doi()) { SEL } else { [1.0; 4] }); let m = (r[1] + r[3]) / 2.0; if e.toan.is_some() && matches!(b.a, Act::Type(c) if Soan::mau(c).is_some()) { continue; } p.text(&b.label, if matches!(b.a, Act::Type(c) if !matches!(c, '⌫' | '↵')) { &key } else { &word }, [r[0], m - 12.0 * s, r[2], m + 14.0 * s], if ok { [1.0; 4] } else { TXT }); }
            for (t, q, w, c) in &ve_chu { match t { Some((t, i)) => { let f = &fonts[*i]; p.text(t, &f.2, [q[0][0], q[0][1] - f.3, q[0][0] + 900.0 * s, q[0][1] + 60.0 * s], *c); } None => p.poly(q, *w, *c) } }
            if let Some(c) = nhay { p.poly(&[[c[0], c[1]], [c[0], c[2]]], 1.6 * s, ACC); }
        })
    }
}
