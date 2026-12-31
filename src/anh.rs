//! Cắt ảnh và xoay ảnh. Điểm ảnh bốn byte, màu đã nhân với độ trong.
type Anh = (u32, u32, Vec<u8>);
/// Giữ lại phần ảnh trong khung `r`, tính theo tỉ lệ của bề ngang và bề cao.
pub fn cat(w: u32, h: u32, px: &[u8], r: [f32; 4]) -> Option<Anh> {
    let f = |a: f32, b: f32, n: u32| { let (a, b) = ((a.min(b).clamp(0.0, 1.0) * n as f32).round() as u32, (a.max(b).clamp(0.0, 1.0) * n as f32).round() as u32); (a.min(n), b.min(n)) }; let ((x0, x1), (y0, y1)) = (f(r[0], r[2], w), f(r[1], r[3], h)); if x1 < x0 + 2 || y1 < y0 + 2 { return None; }
    let mut o = Vec::with_capacity(((x1 - x0) * (y1 - y0) * 4) as usize); for y in y0..y1 { let k = (y * w) as usize * 4; o.extend_from_slice(&px[k + x0 as usize * 4..k + x1 as usize * 4]); } Some((x1 - x0, y1 - y0, o))
}
/// Khổ của khung bao sau khi xoay một góc.
pub fn khung(w: f32, h: f32, a: f32) -> (f32, f32) { let (s, c) = (a.sin().abs(), a.cos().abs()); (w * c + h * s, w * s + h * c) }
/// Xoay quanh tâm; phần thừa ở bốn góc để trong suốt. Ảnh lớn thu lại để file bài không phình.
pub fn xoay(w: u32, h: u32, px: &[u8], a: f32, max: u32) -> Anh {
    let (wf, hf) = (w as f32, h as f32); let (kw, kh) = khung(wf, hf, a); let k = (max as f32 / kw.max(kh)).min(1.0); let (nw, nh) = (((kw * k).round() as u32).max(1), ((kh * k).round() as u32).max(1)); let (s, c) = a.sin_cos(); let mut o = vec![0u8; nw as usize * nh as usize * 4];
    let lay = |x: i32, y: i32, n: usize| if x < 0 || y < 0 || x >= w as i32 || y >= h as i32 { 0.0 } else { px[(y as usize * w as usize + x as usize) * 4 + n] as f32 };
    for y in 0..nh { for x in 0..nw { let (dx, dy) = ((x as f32 + 0.5 - nw as f32 / 2.0) / k, (y as f32 + 0.5 - nh as f32 / 2.0) / k); let (u, v) = (dx * c + dy * s + wf / 2.0 - 0.5, dy * c - dx * s + hf / 2.0 - 0.5); if u < -1.0 || v < -1.0 || u > wf || v > hf { continue; }
        let (i, j) = (u.floor(), v.floor()); let (p, q) = (u - i, v - j); let (i, j) = (i as i32, j as i32); let e = (y as usize * nw as usize + x as usize) * 4; for n in 0..4 { let t = lay(i, j, n) * (1.0 - p) * (1.0 - q) + lay(i + 1, j, n) * p * (1.0 - q) + lay(i, j + 1, n) * (1.0 - p) * q + lay(i + 1, j + 1, n) * p * q; o[e + n] = (t + 0.5) as u8; } } }
    (nw, nh, o)
}
/// Khung nhỏ nhất chứa mọi chỗ không trong suốt, tính theo tỉ lệ.
pub fn gon(w: u32, h: u32, px: &[u8]) -> [f32; 4] { let mut r = [w, h, 0, 0]; for y in 0..h { for x in 0..w { if px[((y * w + x) * 4 + 3) as usize] > 8 { r = [r[0].min(x), r[1].min(y), r[2].max(x + 1), r[3].max(y + 1)]; } } } if r[2] <= r[0] { return [0.0, 0.0, 1.0, 1.0]; } [r[0] as f32 / w as f32, r[1] as f32 / h as f32, r[2] as f32 / w as f32, r[3] as f32 / h as f32] }

#[cfg(test)]
mod tests {
    use super::*;
    fn mau(w: u32, h: u32) -> Vec<u8> { (0..h).flat_map(|y| (0..w).flat_map(move |x| [x as u8, y as u8, 7, 255])).collect() }
    #[test] fn crop_and_quarter_turns_are_exact() {
        let p = mau(40, 20); let (w, h, q) = cat(40, 20, &p, [0.75, 0.5, 0.25, 0.0]).unwrap(); assert_eq!((w, h), (20, 10)); assert_eq!(&q[..4], &[10, 0, 7, 255]); assert_eq!(&q[q.len() - 4..], &[29, 9, 7, 255]); assert!(cat(40, 20, &p, [0.5, 0.0, 0.51, 1.0]).is_none());
        let t = std::f32::consts::FRAC_PI_2; let (w, h, q) = xoay(40, 20, &p, t, 4096); assert_eq!((w, h), (20, 40)); assert_eq!(&q[..4], &[0, 19, 7, 255]); let (w, h, q) = xoay(w, h, &q, -t, 4096); assert_eq!((w, h), (40, 20)); assert!(q == p);
        // xoay đi xoay lại rồi bỏ mép trong suốt thì khổ gần như cũ
        let (w, h, q) = xoay(40, 20, &p, 0.5, 4096); let (w, h, q) = xoay(w, h, &q, -0.5, 4096); let r = gon(w, h, &q); let (w, h, _) = cat(w, h, &q, r).unwrap(); assert!((w as i32 - 40).abs() < 4 && (h as i32 - 20).abs() < 4, "{w} {h}");
    }
}
