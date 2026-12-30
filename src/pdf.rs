//! Xuất bài thành PDF: nét giữ dạng đường cong nên phóng to vẫn sắc. Trang dài được cắt ở chỗ trống.
use crate::*;
use std::fmt::Write as _;

/// Ảnh đã sẵn sàng để nhúng.
pub enum Pic { /// file JPEG nguyên gốc, kèm số kênh màu
    Jpeg(u32, u32, u8, Vec<u8>), /// điểm ảnh RGBA
    Rgba(u32, u32, Vec<u8>), /// ảnh kín, có cả hai dạng: điểm ảnh RGB và JPEG; dạng nào nhẹ hơn thì dùng
    Full(u32, u32, Vec<u8>, Vec<u8>) }
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Paper { /// bảng xanh như trên màn hình
    Board, /// nền trắng, phấn đổi thành mực đậm để in
    White }

/// Đọc kích thước file JPEG. None nếu không phải JPEG thường (CMYK, 12 bit).
pub fn jpeg_size(d: &[u8]) -> Option<(u32, u32, u8)> {
    if d.len() < 4 || d[..2] != [0xFF, 0xD8] { return None; } let mut i = 2;
    while i + 9 < d.len() { if d[i] != 0xFF { return None; } let m = d[i + 1]; if m == 0xFF { i += 1; continue; } let n = u16::from_be_bytes([d[i + 2], d[i + 3]]) as usize;
        // ảnh có ghi hướng xoay phải để bộ giải mã lo
        if m == 0xE1 && d.get(i + 4..i + 8) == Some(b"Exif") { return None; }
        if matches!(m, 0xC0..=0xC2) { let c = d[i + 9]; return if d[i + 4] == 8 && (c == 1 || c == 3) { Some((u16::from_be_bytes([d[i + 7], d[i + 8]]) as u32, u16::from_be_bytes([d[i + 5], d[i + 6]]) as u32, c)) } else { None }; } i += 2 + n; } None
}
/// Màu mực khi in trên giấy trắng: giữ sắc, đủ đậm để đọc được.
pub fn on_white(c: [f32; 3]) -> [f32; 3] {
    let (hi, lo) = (c[0].max(c[1]).max(c[2]), c[0].min(c[1]).min(c[2])); if hi - lo < 0.13 { let v = ((1.0 - hi) * 0.7 + 0.05).min(0.5); return if hi < 0.45 { c } else { [v; 3] }; }
    let mut o = c.map(|v| (v - lo) / (hi - lo)); let lum = |o: &[f32; 3]| 0.3 * o[0] + 0.59 * o[1] + 0.11 * o[2]; let l = lum(&o); if l > 0.33 { let k = 0.33 / l; o = o.map(|v| v * k); } o
}
/// Đổi điểm ảnh BGRA nhân sẵn độ trong thành RGBA thường.
pub fn straight(px: &mut [u8]) { for p in px.chunks_exact_mut(4) { p.swap(0, 2); let a = p[3] as u32; if a > 0 && a < 255 { for c in &mut p[..3] { *c = (*c as u32 * 255 / a).min(255) as u8; } } } }
/// Hình nét sáng trên nền trong thì đổi sang nét đậm để thấy được trên giấy trắng.
fn print_pic(d: &mut [u8]) { let (mut n, mut sum, mut clear) = (0u64, 0u64, false); for p in d.chunks_exact(4) { if p[3] < 8 { clear = true; } else { n += p[3] as u64; sum += p[3] as u64 * (p[0] as u64 * 3 + p[1] as u64 * 6 + p[2] as u64) / 10; } } if !clear || n == 0 || sum / n < 165 { return; }
    for p in d.chunks_exact_mut(4) { let c = on_white([p[0] as f32 / 255.0, p[1] as f32 / 255.0, p[2] as f32 / 255.0]); for k in 0..3 { p[k] = (c[k] * 255.0) as u8; } } }
/// Chồng ảnh BGRA (nhân sẵn độ trong) rộng bằng trang lên mặt bảng có kẻ ô.
pub fn on_board(w: u32, px: &mut [u8]) {
    let k = PAGE_W / w as f32; let f = crate::face(); let bgr = |c: [u8; 3]| [c[2], c[1], c[0]]; let (board, grid, side) = (bgr(f.board), bgr(f.grid), bgr(f.edge)); let near = |i: usize, s: f32| { let x = (i as f32 + 0.5) * k; let d = x - (x / s).round() * s; d.abs() < k / 2.0 }; let edge = |x: usize| { let q = (x as f32 + 0.5) * k; (q - 120.0).abs() < k * 0.8 || (q - PAGE_W + 120.0).abs() < k * 0.8 };
    for (i, p) in px.chunks_exact_mut(4).enumerate() { let (x, y) = (i % w as usize, i / w as usize); let q: [u8; 3] = if edge(x) { side } else if near(x, 55.0) || near(y, 55.0) { grid } else { board }; let a = 255 - p[3] as u32; for c in 0..3 { p[c] = (p[c] as u32 + q[c] as u32 * a / 255).min(255) as u8; } p[3] = 255; }
}
/// Chỗ cắt trang dài: ưu tiên ngay trên đầu một câu, rồi tới khe trống lớn nhất gần đáy.
fn cuts(b: &Board) -> Vec<(f32, f32)> {
    let end = page_height(b.strokes.iter().filter(|s| s.alive && s.bbox.x1 > -1000.0).map(|s| s.bbox.y1).fold(0.0, f32::max)); let mut o = vec![]; let mut y = 0.0; if end <= PAGE_H0 * 1.12 { return vec![(0.0, end)]; }
    let mut ink: Vec<(f32, f32)> = b.strokes.iter().filter(|s| s.alive && s.bbox.x1 > -1000.0).map(|s| (s.bbox.y0, s.bbox.y1)).collect(); ink.sort_by(|a, b| a.0.total_cmp(&b.0)); let mut gaps = vec![]; let mut low = 0.0f32; for (a, e) in &ink { if *a > low { gaps.push((low, *a)); } low = low.max(*e); } let marks: Vec<f32> = de::parts(b).iter().map(|p| p.y0).collect();
    while end - y > PAGE_H0 * 1.12 {
        let max = y + PAGE_H0; let q = marks.iter().copied().filter(|m| *m > y + PAGE_H0 * 0.45 && *m <= max && !ink.iter().any(|(a, e)| *a < *m - 6.0 && *e > *m + 6.0)).fold(0.0, f32::max);
        let c = if q > 0.0 { q } else { gaps.iter().filter(|g| g.1 > y + PAGE_H0 * 0.4 && g.0 < max).map(|g| (g.1.min(max) - g.0, (g.0 + g.1.min(max)) / 2.0)).max_by(|a, b| (a.0.min(110.0) + a.1 * 0.02).total_cmp(&(b.0.min(110.0) + b.1 * 0.02))).map_or(max, |g| g.1) }; o.push((y, c)); y = c;
    }
    o.push((y, end)); o
}
fn thin(p: &[[f32; 2]], eps: f32, out: &mut Vec<[f32; 2]>) {
    if p.len() < 3 { out.extend(&p[1..]); return; } let (a, b) = (p[0], p[p.len() - 1]); let (k, d) = p[1..p.len() - 1].iter().enumerate().map(|(i, q)| (i + 1, dist_seg(*q, a, b))).max_by(|a, b| a.1.total_cmp(&b.1)).unwrap();
    if d <= eps { out.push(b); } else { thin(&p[..=k], eps, out); thin(&p[k..], eps, out); }
}
fn stroke(o: &mut String, v: &[Seg], marker: bool) {
    let mut run: Vec<[f32; 2]> = vec![]; let mut w = 0.0f32; let mut set = -1.0f32; let mut end = |o: &mut String, run: &mut Vec<[f32; 2]>, w: f32| { if run.is_empty() { return; } if (w - set).abs() > 0.02 { let _ = write!(o, "{:.1} w ", w); set = w; } let _ = write!(o, "{:.1} {:.1} m ", run[0][0], run[0][1]); let mut q = vec![]; for c in run.chunks(4000) { if c.len() > 1 { thin(c, 0.22, &mut q); } } if run.len() == 1 { q.push(run[0]); } for p in q { let _ = write!(o, "{:.1} {:.1} l ", p[0], p[1]); } o.push_str("S\n"); run.clear(); };
    let mean = v.iter().map(|g| g.r[0] + g.r[1]).sum::<f32>() / v.len().max(1) as f32;
    for g in v { let q = if marker { mean } else { g.r[0] + g.r[1] }; if g.d[0].max(g.d[1]) < 0.02 { continue; } if run.last() != Some(&g.a) || (q - w).abs() > (w * 0.07).max(0.25) { end(o, &mut run, w); run.push(g.a); w = q; } if g.b != g.a || run.len() == 1 { run.push(g.b); } } end(o, &mut run, w);
}
/// Màu hồng, đỏ, tím thì gần 1, giống `k` trong shader.
fn hong(c: [f32; 4]) -> f32 { ((c[0].max(c[2]) - c[1] - 0.12) * 2.5).clamp(0.0, 1.0) }
/// Màu tô tươi hơn màu nét, giống trong shader.
fn tuoi(c: [f32; 4]) -> [f32; 3] { let l = c[0] * 0.3 + c[1] * 0.59 + c[2] * 0.11; let k = 1.6 + 0.6 * hong(c); [c[0], c[1], c[2]].map(|v| (l + (v - l) * k).clamp(0.0, 1.0)) }
struct Out { b: Vec<u8>, at: Vec<usize> }
impl Out {
    fn put(&mut self, id: usize, head: &str, data: Option<&[u8]>) { if self.at.len() <= id { self.at.resize(id + 1, 0); } self.at[id] = self.b.len(); self.b.extend(format!("{id} 0 obj\n").bytes()); match data { None => self.b.extend(head.bytes()), Some(d) => { self.b.extend(format!("<<{head}/Length {}>>\nstream\n", d.len()).bytes()); self.b.extend(d); self.b.extend(b"\nendstream"); } } self.b.extend(b"\nendobj\n"); }
    fn zip(&mut self, id: usize, head: &str, d: &[u8]) { let z = miniz_oxide::deflate::compress_to_vec_zlib(d, 7); self.put(id, &format!("{head}/Filter/FlateDecode"), Some(&z)); }
}
/// `colors` là bảng 30 màu của app; `pic` đưa ra ảnh số `id`, None thì bỏ qua ảnh đó.
pub fn export(pages: &[&Board], paper: Paper, colors: &[[f32; 4]], mut pic: impl FnMut(u32) -> Option<Pic>) -> Vec<u8> {
    let k = 595.276 / PAGE_W; let f = crate::face(); let rgb = |c: [u8; 3]| { let c = crate::unit(c); format!("{:.4} {:.4} {:.4}", c[0], c[1], c[2]) }; let mut out = Out { b: b"%PDF-1.5\n%\xE2\xE3\xCF\xD3\n".to_vec(), at: vec![0; 6] }; let mut kids = String::new(); let mut n = 0; let mut imgs: std::collections::HashMap<u32, usize> = Default::default(); let white = paper == Paper::White;
    // 3: hạt phấn, một tấm lát kín; 4: độ trong của bút dạ quang
    let g = grain(256, 0.0); let mut bits = vec![0u8; 32 * 256]; for (i, v) in g.iter().enumerate() { if *v > 34 { bits[i / 8] |= 0x80 >> (i % 8); } } out.zip(3, "/Type/XObject/Subtype/Image/Width 256/Height 256/ImageMask true/BitsPerComponent 1", &bits); out.put(4, "<</Type/ExtGState/CA 0.36/ca 0.36>>", None); out.put(5, "<</Type/ExtGState/ca 0.22>>", None);
    // A1..A7: độ nhạt của nét, B1..B7: của bút dạ quang. Các nét nhạt cùng bút nằm chung một nhóm nên chỗ cắt nhau không đậm lên
    let mut gs = String::from("/M 4 0 R/N 5 0 R"); for m in 1..8u8 { for (t, k, i) in [('A', 1.0, 5), ('B', 0.36, 12)] { let v = crate::DAM[m as usize] * k; let id = i + m as usize; out.put(id, &format!("<</Type/ExtGState/CA {v:.3}/ca {v:.3}>>"), None); let _ = write!(gs, "/{t}{m} {id} 0 R"); } }
    // T0..T7: phần tô màu, U0..U7: tô bằng hồng, đỏ, tím
    for m in 0..8usize { for (t, v, id) in [('T', 0.4, 20 + m), ('U', 0.6, 28 + m)] { let v = crate::DAM[m] * if white { 0.4 } else { v }; out.put(id, &format!("<</Type/ExtGState/CA {v:.3}/ca {v:.3}>>"), None); let _ = write!(gs, "/{t}{m} {id} 0 R"); } }
    for b in pages { for (y0, y1) in cuts(b) {
        let h = y1 - y0; let mut s = String::new(); let mut used = vec![]; let _ = write!(s, "q {k:.6} 0 0 {:.6} 0 {:.3} cm 1 J 1 j\n", -k, h * k);
        if !white { let _ = write!(s, "{} rg 0 0 {PAGE_W} {h:.1} re f {} RG 2 w\n", rgb(f.board), rgb(f.grid)); let (mut x, mut y) = (0.0, ((y0 / 55.0).ceil() * 55.0) - y0); while x <= PAGE_W { let _ = write!(s, "{x} 0 m {x} {h:.1} l "); x += 55.0; } while y <= h { let _ = write!(s, "0 {y:.1} m {PAGE_W} {y:.1} l "); y += 55.0; } let _ = write!(s, "S {1} RG 2.5 w 120 0 m 120 {h:.1} l {0} 0 m {0} {h:.1} l S\n", PAGE_W - 120.0, rgb(f.edge)); }
        let _ = write!(s, "q 1 0 0 1 0 {:.2} cm\n", -y0); let mut col = u8::MAX; let mut chalk = false; let mut nhom = String::new(); let mut but = (0u8, 0u8);
        let ink = |c: u8| { let c = colors.get(crate::mau_so(c) as usize).copied().unwrap_or([1.0; 4]); let mut c = [c[0], c[1], c[2]]; if white { c = on_white(c); } format!("{:.3} {:.3} {:.3} RG\n", c[0], c[1], c[2]) };
        let xong = |out: &mut Out, s: &mut String, used: &mut Vec<usize>, nhom: &mut String, but: (u8, u8)| { if nhom.is_empty() { return; } let id = out.at.len(); out.zip(id, &format!("/Type/XObject/Subtype/Form/BBox[0 {y0:.1} {PAGE_W} {y1:.1}]/Group<</S/Transparency/I true>>/Resources<<>>"), nhom.as_bytes()); used.push(id); let _ = write!(s, "q /{}{} gs /I{id} Do Q\n", if but.1 == MARKER { 'B' } else { 'A' }, crate::muc(but.0)); nhom.clear(); };
        let mut ds: Vec<u32> = b.within(y0, y1).collect(); b.xep(&mut ds); for i in ds { let q = &b.strokes[i as usize];
            let nhat = q.img == NONE && q.kind != TO && crate::muc(q.color) > 0; if !nhat || but != (q.color, q.kind) { xong(&mut out, &mut s, &mut used, &mut nhom, but); }
            if nhat { but = (q.color, q.kind); if nhom.is_empty() { nhom = format!("1 J 1 j {}", ink(q.color)); } chalk |= q.kind < SOLID; stroke(&mut nhom, &b.segs[q.first as usize..(q.first + q.count) as usize], q.kind == MARKER); continue; }
            if q.img != NONE { let id = match imgs.get(&q.img) { Some(i) => *i, None => { let i = match pic(q.img) { None => 0, Some(p) => { let id = out.at.len(); match p {
                    Pic::Jpeg(w, h, c, d) => out.put(id, &format!("/Type/XObject/Subtype/Image/Width {w}/Height {h}/ColorSpace/{}/BitsPerComponent 8/Filter/DCTDecode", if c == 1 { "DeviceGray" } else { "DeviceRGB" }), Some(&d)),
                    Pic::Full(w, h, rgb, jpg) => { let z = miniz_oxide::deflate::compress_to_vec_zlib(&rgb, 6); let head = format!("/Type/XObject/Subtype/Image/Width {w}/Height {h}/ColorSpace/DeviceRGB/BitsPerComponent 8"); if jpg.is_empty() || z.len() < jpg.len() { out.put(id, &format!("{head}/Filter/FlateDecode"), Some(&z)); } else { out.put(id, &format!("{head}/Filter/DCTDecode"), Some(&jpg)); } }
                    Pic::Rgba(w, h, mut d) => { if white { print_pic(&mut d); } let rgb: Vec<u8> = d.chunks_exact(4).flat_map(|p| [p[0], p[1], p[2]]).collect(); let clear = d.chunks_exact(4).any(|p| p[3] < 255); let m = if clear { let a: Vec<u8> = d.chunks_exact(4).map(|p| p[3]).collect(); out.zip(id + 1, &format!("/Type/XObject/Subtype/Image/Width {w}/Height {h}/ColorSpace/DeviceGray/BitsPerComponent 8"), &a); format!("/SMask {} 0 R", id + 1) } else { String::new() }; out.zip(id, &format!("/Type/XObject/Subtype/Image/Width {w}/Height {h}/ColorSpace/DeviceRGB/BitsPerComponent 8{m}"), &rgb); }
                } id } }; imgs.insert(q.img, i); i } }; if id == 0 { continue; } if !used.contains(&id) { used.push(id); } let r = q.bbox; let _ = write!(s, "q {:.2} 0 0 {:.2} {:.2} {:.2} cm /I{id} Do Q\n", r.x1 - r.x0, r.y0 - r.y1, r.x0, r.y1); continue; }
            let to = q.kind == TO; if q.color != col || to { col = q.color; if to { let c = colors.get(crate::mau_so(col) as usize).copied().unwrap_or([1.0; 4]); let trang = c[0].max(c[1]).max(c[2]) - c[0].min(c[1]).min(c[2]) < 0.2; if white && trang { s.push_str(&ink(col)); } else { let c = tuoi(c); let _ = write!(s, "{:.3} {:.3} {:.3} RG\n", c[0], c[1], c[2]); } col = u8::MAX; } else { s.push_str(&ink(col)); } }
            let v = &b.segs[q.first as usize..(q.first + q.count) as usize]; chalk |= q.kind < SOLID || q.kind == TO; if q.kind == TO { let k = colors.get(crate::mau_so(q.color) as usize).map_or(0.0, |c| hong(*c)); let _ = write!(s, "q /{}{} gs 4.4 w ", if k > 0.3 { 'U' } else { 'T' }, crate::muc(q.color)); for g in v { let _ = write!(s, "{:.1} {:.1} m {:.1} {:.1} l ", g.a[0], g.a[1], g.b[0], g.b[1]); } s.push_str("S Q\n"); } else if q.kind == MARKER { s.push_str("q /M gs\n"); stroke(&mut s, v, true); s.push_str("Q\n"); } else { stroke(&mut s, v, false); }
        }
        xong(&mut out, &mut s, &mut used, &mut nhom, but); s.push_str("Q\n");
        // chấm hạt cùng màu bảng phủ rất nhẹ lên nét, nền bảng không đổi
        if !white && chalk { let _ = write!(s, "{} rg /N gs\n", rgb(f.board)); let t = 330.0; let mut y = 0.0; while y < h { let mut x = 0.0; while x < PAGE_W { let _ = write!(s, "q {t} 0 0 {t} {x} {y} cm /G Do Q\n"); x += t; } y += t; } } s.push_str("Q");
        let id = out.at.len(); out.zip(id, "", s.as_bytes()); let im: String = used.iter().map(|i| format!("/I{i} {i} 0 R")).collect(); out.put(id + 1, &format!("<</Type/Page/Parent 2 0 R/MediaBox[0 0 595.276 {:.3}]/Contents {id} 0 R/Resources<</XObject<</G 3 0 R{im}>>/ExtGState<<{gs}>>>>>>", h * k), None); let _ = write!(kids, "{} 0 R ", id + 1); n += 1;
    } }
    out.put(2, &format!("<</Type/Pages/Kids[{kids}]/Count {n}>>"), None); out.put(1, "<</Type/Catalog/Pages 2 0 R>>", None);
    let x = out.b.len(); let mut t = format!("xref\n0 {}\n0000000000 65535 f \n", out.at.len()); for a in &out.at[1..] { let _ = write!(t, "{a:010} 00000 n \n"); } let _ = write!(t, "trailer\n<</Size {}/Root 1 0 R>>\nstartxref\n{x}\n%%EOF\n", out.at.len()); out.b.extend(t.bytes()); out.b
}
impl Board {
    /// Các vật còn trên bảng, chạm khoảng `y0..y1`, đúng thứ tự vẽ.
    fn within(&self, y0: f32, y1: f32) -> impl Iterator<Item = u32> + '_ { (0..self.strokes.len() as u32).filter(move |&i| { let s = &self.strokes[i as usize]; s.alive && s.bbox.y1 > y0 && s.bbox.y0 < y1 && s.bbox.x1 > -1000.0 }) }
}

#[cfg(test)]
mod tests {
    use super::*;
    const F: Feel = Feel { contrast: 0.6, direction: false, kind: 0 };
    #[test] fn long_page_is_cut_between_questions() {
        let d = tex::parse(include_str!("../de-mau.tex")); let mut r = de::write(&d, &de::Style::of((WHITE, 2.2, F), 54.0, 4), &mut |_| None); let b = &mut r.pages[0]; assert_eq!(cuts(b).len(), 1); de::set_rows(b, |n| n + 30); let c = cuts(b); assert!(c.len() > 2, "{c:?}");
        for w in c.windows(2) { assert_eq!(w[0].1, w[1].0); } for (a, e) in &c { assert!(e - a <= PAGE_H0 * 1.13); } for (_, y) in &c[..c.len() - 1] { assert!(b.strokes.iter().filter(|s| s.alive && s.bbox.x1 > 0.0).all(|s| s.bbox.y1 < y + 12.0 || s.bbox.y0 > y - 12.0), "{y}"); }
    }
    #[test] fn file_is_well_formed() {
        let mut b = Board::default(); fill(&mut b, 200, 100.0, F); b.put(0, IMAGE, &[], Some((0, Rect { x0: 200.0, y0: 900.0, x1: 600.0, y1: 1200.0 }))); b.put(3, MARKER, &[Seg { a: [9.0, 9.0], b: [90.0, 9.0], r: [9.0; 2], d: [1.0; 2] }], None);
        let o = export(&[&b, &Board::default()], Paper::Board, &[[1.0; 4]; 30], |_| Some(Pic::Rgba(2, 1, vec![255, 0, 0, 255, 0, 0, 255, 9]))); let find = |t: &[u8]| o.windows(t.len()).rposition(|w| w == t).unwrap(); let x: usize = std::str::from_utf8(&o[find(b"startxref\n") + 10..]).unwrap().lines().next().unwrap().parse().unwrap(); assert_eq!(&o[x..x + 4], b"xref");
        let t = std::str::from_utf8(&o[x..]).unwrap(); for (i, l) in t.lines().skip(3).take_while(|l| l.ends_with("n ")).enumerate() { let a: usize = l[..10].parse().unwrap(); assert!(o[a..].starts_with(format!("{} 0 obj", i + 1).as_bytes()), "{i}"); }
    }
    #[test] fn ink_on_white_is_dark_and_keeps_hue() { let l = |c: [f32; 3]| 0.3 * c[0] + 0.59 * c[1] + 0.11 * c[2]; assert!(l(on_white([0.96, 0.97, 0.94])) < 0.12); let y = on_white([1.0, 0.9, 0.0]); assert!(l(y) < 0.36 && y[0] > y[2]); let c = on_white([0.18, 0.94, 1.0]); assert!(l(c) < 0.36 && c[2] > c[0]); }
}
