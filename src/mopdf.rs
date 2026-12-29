//! Mở PDF: dựng từng trang thành ảnh, đổi giấy trắng thành bảng xanh nếu muốn.
use hayro::{hayro_interpret::InterpreterSettings, hayro_syntax::Pdf, render, vello_cpu::color::palette::css::WHITE, PixmapSettings, RenderCache, RenderSettings};
use std::{panic::{catch_unwind, AssertUnwindSafe}, sync::Arc};

thread_local! { /// Đang đọc thử file lạ: vấp thì chỉ báo lỗi, không hiện hộp báo sập app.
    pub static QUIET: std::cell::Cell<bool> = const { std::cell::Cell::new(false) }; }
fn guard<T>(f: impl FnOnce() -> T) -> std::thread::Result<T> { QUIET.with(|q| q.set(true)); let r = catch_unwind(AssertUnwindSafe(f)); QUIET.with(|q| q.set(false)); r }
/// Tối đa số trang đưa vào một bài, để một file lỗi không làm đầy bộ nhớ.
pub const MAX_PAGES: usize = 1500;
pub struct Doc { pdf: Pdf, pub sizes: Vec<[f32; 2]> }

impl Doc {
    /// File hỏng có thể làm bộ đọc vấp; khi đó báo lỗi chứ không kéo sập app.
    pub fn open(data: Arc<Vec<u8>>) -> Result<Doc, String> { Self::open_from(Whole(data)) }
    fn open_from<T: AsRef<[u8]> + Send + Sync + 'static>(data: T) -> Result<Doc, String> {
        let data = Arc::new(data); let r = guard(|| {
            let pdf = Pdf::new(data).map_err(|e| if format!("{e:?}").contains("Decryption") { "PDF này có mật khẩu".to_string() } else { "File không phải PDF hoặc đã hỏng".to_string() })?;
            let sizes: Vec<[f32; 2]> = pdf.pages().iter().take(MAX_PAGES).map(|p| { let (w, h) = p.render_dimensions(); if w.is_finite() && h.is_finite() && w > 1.0 && h > 1.0 { [w, h] } else { [595.0, 842.0] } }).collect();
            if sizes.is_empty() { return Err("PDF không có trang nào".into()); } Ok(Doc { pdf, sizes })
        });
        r.unwrap_or_else(|_| Err("PDF này có chỗ app chưa đọc được".into()))
    }
    /// Dựng trang thứ `n` rộng `w` điểm. Trả về (rộng, cao, BGRA).
    pub fn page(&self, n: usize, w: u32, board: bool) -> Option<(u32, u32, Vec<u8>)> {
        let s = *self.sizes.get(n)?; let k = (w as f32 / s[0]).min(8000.0 / s[1]);
        let mut px = guard(|| {
            let p = render(&self.pdf.pages()[n], &RenderCache::new(), &InterpreterSettings::default(), &RenderSettings::default(), &PixmapSettings { x_scale: k, y_scale: k, bg_color: WHITE });
            (p.width() as u32, p.height() as u32, p.data_as_u8_slice().to_vec())
        }).ok()?;
        if px.0 == 0 || px.1 == 0 { return None; }
        if board { to_board(&mut px.2); } else { for q in px.2.chunks_exact_mut(4) { q.swap(0, 2); q[3] = 255; } }
        Some(px)
    }
}
/// Giấy trắng mực đen thành bảng xanh phấn trắng: đảo sáng tối nhưng giữ sắc màu, nền thành trong suốt để lộ mặt bảng.
fn to_board(px: &mut [u8]) {
    for q in px.chunks_exact_mut(4) {
        let (r, g, b) = (q[0] as f32 / 255.0, q[1] as f32 / 255.0, q[2] as f32 / 255.0); let (hi, lo) = (r.max(g).max(b), r.min(g).min(b));
        // lượng mực: chỗ trắng là 0, chữ đen hay màu đậm là 1
        let a = ((1.0 - lo - 0.05) / 0.95).clamp(0.0, 1.0); if a < 0.004 { q.copy_from_slice(&[0; 4]); continue; }
        let un = |c: f32| ((c - lo) / (1.0 - lo).max(1e-4)).clamp(0.0, 1.0); let sat = ((hi - lo) / (1.0 - lo).max(1e-4)).clamp(0.0, 1.0);
        // mực đen thành phấn trắng, mực màu thành phấn cùng màu nhưng sáng hơn
        let c = |v: f32| { let v = un(v); let bright = 0.42 + 0.58 * v; (0.95 * (1.0 - sat) + bright * sat) * a * 255.0 };
        let (r, g, b) = (c(r), c(g), c(b)); q.copy_from_slice(&[b as u8, g as u8, r as u8, (a * 255.0) as u8]);
    }
}

/// Hình vẽ đen trên giấy trắng (không phải ảnh chụp) thì đổi thành nét phấn. Nhận điểm ảnh BGRA; đúng nếu đã đổi.
pub fn chalk(px: &mut [u8]) -> bool {
    let n = px.len() / 4; let (mut paper, mut mid) = (0, 0); for p in px.chunks_exact(4) { let a = 255 - p[3] as u32; let (lo, hi) = (p[0].min(p[1]).min(p[2]) as u32 + a, p[0].max(p[1]).max(p[2]) as u32 + a); if lo > 238 { paper += 1; } else if hi - lo < 40 && lo > 70 && lo < 215 { mid += 1; } }
    if n == 0 || paper * 100 < n * 62 || mid * 100 > n * 9 { return false; } for p in px.chunks_exact_mut(4) { let a = 255 - p[3]; for c in &mut p[..3] { *c = c.saturating_add(a); } p.swap(0, 2); } to_board(px); true
}
/// Mục ảnh của một trang PDF trong file bài: chỉ nhớ nó là trang nào của file nào.
pub fn page_entry(doc: u32, page: u32) -> Vec<u8> { let mut v = b"PDFP".to_vec(); v.extend(doc.to_le_bytes()); v.extend(page.to_le_bytes()); v }
pub fn read_entry(d: &[u8]) -> Option<(u32, u32)> { if d.len() == 12 && &d[..4] == b"PDFP" { Some((u32::from_le_bytes(d[4..8].try_into().unwrap()), u32::from_le_bytes(d[8..].try_into().unwrap()))) } else { None } }
/// File PDF gốc nằm nguyên trong bài, có thêm 4 byte đầu để phân biệt với ảnh.
pub fn doc_entry(pdf: &[u8]) -> Vec<u8> { let mut v = b"PDFD".to_vec(); v.extend(pdf); v }
/// Mở file PDF nằm trong mục `d`.
pub fn open_entry(d: &Arc<Vec<u8>>) -> Result<Doc, String> { if !d.starts_with(b"PDFD") { return Err("Bài thiếu file PDF gốc".into()); } Doc::open_from(Inner(d.clone())) }
struct Whole(Arc<Vec<u8>>);
impl AsRef<[u8]> for Whole { fn as_ref(&self) -> &[u8] { &self.0 } }
struct Inner(Arc<Vec<u8>>);
impl AsRef<[u8]> for Inner { fn as_ref(&self) -> &[u8] { &self.0[4..] } }

/// Đọc danh sách trang kiểu "1-3, 5". Trống là lấy hết.
pub fn ranges(s: &str, n: usize) -> Option<Vec<usize>> {
    let s = s.trim(); if s.is_empty() { return Some((0..n).collect()); } let mut o = vec![];
    for p in s.split([',', ';', ' ']).filter(|p| !p.is_empty()) { let (a, b) = match p.split_once('-') { Some((a, b)) => (a.trim().parse::<usize>().ok()?, b.trim().parse::<usize>().ok()?), None => { let a = p.parse().ok()?; (a, a) } }; if a == 0 || b < a || a > n { return None; } o.extend(a - 1..b.min(n)); }
    if o.is_empty() { None } else { Some(o) }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn tiny(sizes: &[(i32, i32)]) -> Vec<u8> {
        let mut o = b"%PDF-1.4\n".to_vec(); let mut off = vec![]; let n = sizes.len(); let kids: String = (0..n).map(|i| format!("{} 0 R ", 3 + i)).collect();
        let mut objs = vec!["<</Type/Catalog/Pages 2 0 R>>".to_string(), format!("<</Type/Pages/Count {n}/Kids[{kids}]>>")]; for (w, h) in sizes { objs.push(format!("<</Type/Page/Parent 2 0 R/MediaBox[0 0 {w} {h}]/Contents {} 0 R>>", n + 3)); } objs.push("<</Length 24>>\nstream\n0 0 0 rg 10 10 50 50 re f\nendstream".into());
        for (i, b) in objs.iter().enumerate() { off.push(o.len()); o.extend(format!("{} 0 obj\n{b}\nendobj\n", i + 1).bytes()); } let x = o.len(); o.extend(format!("xref\n0 {}\n0000000000 65535 f \n", off.len() + 1).bytes()); for q in &off { o.extend(format!("{q:010} 00000 n \n").bytes()); } o.extend(format!("trailer\n<</Size {}/Root 1 0 R>>\nstartxref\n{x}\n%%EOF\n", off.len() + 1).bytes()); o
    }
    #[test] fn pages_come_out_at_the_asked_width() {
        let d = tiny(&[(100, 200), (300, 100)]); let e = Arc::new(doc_entry(&d)); let p = open_entry(&e).unwrap(); assert_eq!(p.sizes, vec![[100.0, 200.0], [300.0, 100.0]]);
        let (w, h, px) = p.page(0, 200, true).unwrap(); assert_eq!((w, h), (200, 400)); assert_eq!(px[3], 0); let q = ((h - 60) * w + 60) as usize * 4; assert!(px[q] > 200 && px[q + 3] == 255); assert!(p.page(2, 200, true).is_none());
        assert_eq!(read_entry(&page_entry(3, 77)), Some((3, 77))); assert_eq!(read_entry(&d), None); assert!(open_entry(&Arc::new(d)).is_err());
    }
    #[test] fn broken_files_only_report_an_error() { for d in [vec![], b"%PDF-1.4 rac".to_vec(), vec![0xFF; 5000], b"%PDF-1.7\n1 0 obj<</Type/Catalog/Pages 1 0 R>>endobj trailer<</Root 1 0 R>>".to_vec()] { assert!(Doc::open(Arc::new(d)).is_err()); } }
    #[test] fn paper_becomes_board() { let mut p = vec![255, 255, 255, 255, 0, 0, 0, 255, 200, 0, 0, 255]; to_board(&mut p); assert_eq!(&p[..4], &[0; 4]); assert!(p[4] > 230 && p[7] == 255); assert!(p[10] > p[8] + 60); }
    #[test] fn only_line_art_turns_to_chalk() { let mut a = vec![255u8; 400]; a[0..4].copy_from_slice(&[0, 0, 0, 255]); assert!(chalk(&mut a)); assert!(a[0] > 230 && a[3] == 255 && a[7] == 0); let mut b: Vec<u8> = (0..100).flat_map(|i| [i * 2, i * 2, i * 2, 255]).collect(); let c = b.clone(); assert!(!chalk(&mut b)); assert_eq!(b, c); }
    #[test] fn page_ranges() { assert_eq!(ranges("1-3, 5", 9), Some(vec![0, 1, 2, 4])); assert_eq!(ranges("", 2), Some(vec![0, 1])); assert_eq!(ranges("8-99", 9), Some(vec![7, 8])); assert_eq!(ranges("a", 9), None); assert_eq!(ranges("0", 9), None); }
}
