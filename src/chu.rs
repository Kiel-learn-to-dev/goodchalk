//! Chữ viết tay một nét: mỗi chữ là vài đường bút, nên lên bảng vẫn là nét phấn thật (tẩy, dời, tô được).
//! Dữ liệu ở `chu.txt`, đơn vị 1/1000 cỡ chữ, y hướng lên. Dấu tiếng Việt ghép lúc chạy.
use std::collections::HashMap;
use std::sync::OnceLock;

pub type Line = Vec<[f32; 2]>;
#[derive(Clone, Debug, Default)]
pub struct Glyph { pub adv: f32, pub lines: Vec<Line> }

fn table() -> &'static HashMap<char, Glyph> {
    static T: OnceLock<HashMap<char, Glyph>> = OnceLock::new();
    T.get_or_init(|| include_str!("chu.txt").lines().filter_map(|l| {
        let c = l.chars().next()?; let (adv, rest) = l[c.len_utf8()..].trim_start().split_once(' ')?;
        let lines = rest.split(';').map(|q| q.split(' ').filter_map(|p| { let (x, y) = p.split_once(',')?; Some([x.parse().ok()?, y.parse().ok()?]) }).collect()).collect();
        Some((c, Glyph { adv: adv.parse().ok()?, lines }))
    }).collect())
}

/// Mỗi hàng: chữ gốc rồi năm thanh sắc, huyền, hỏi, ngã, nặng.
const VN: [(char, char, &str); 12] = [('a', ' ', "aáàảãạ"), ('a', '˘', "ăắằẳẵặ"), ('a', '^', "âấầẩẫậ"), ('e', ' ', "eéèẻẽẹ"), ('e', '^', "êếềểễệ"), ('i', ' ', "iíìỉĩị"),
    ('o', ' ', "oóòỏõọ"), ('o', '^', "ôốồổỗộ"), ('o', '+', "ơớờởỡợ"), ('u', ' ', "uúùủũụ"), ('u', '+', "ưứừửữự"), ('y', ' ', "yýỳỷỹỵ")];
/// Tách thành (chữ gốc, dấu mũ, thanh 0..5).
pub fn split(c: char) -> Option<(char, char, usize)> {
    let low = c.to_lowercase().next()?; let up = low != c;
    VN.iter().find_map(|(b, m, s)| s.chars().position(|q| q == low).map(|t| (if up { b.to_ascii_uppercase() } else { *b }, *m, t)))
}
/// Ghép dấu rời (file lưu từ máy Mac) thành chữ có dấu dựng sẵn.
pub fn compose(s: &str) -> String {
    let mut o: Vec<char> = vec![];
    for c in s.chars() {
        let (m, t) = match c { '\u{301}' => (' ', 1), '\u{300}' => (' ', 2), '\u{309}' => (' ', 3), '\u{303}' => (' ', 4), '\u{323}' => (' ', 5), '\u{302}' => ('^', 0), '\u{306}' => ('˘', 0), '\u{31b}' => ('+', 0), _ => { o.push(c); continue; } };
        let Some(&p) = o.last() else { continue }; let Some((b, m0, t0)) = split(p) else { continue };
        let (m, t) = (if m == ' ' { m0 } else { m }, if t == 0 { t0 } else { t }); let low = b.to_ascii_lowercase();
        if let Some(q) = VN.iter().find(|v| v.0 == low && v.1 == m).and_then(|v| v.2.chars().nth(t)) { *o.last_mut().unwrap() = if b.is_ascii_uppercase() { q.to_uppercase().next().unwrap() } else { q }; }
    }
    o.into_iter().collect()
}

pub fn has(c: char) -> bool { glyph(c).is_some() }
pub fn glyph(c: char) -> Option<Glyph> {
    if let Some(g) = table().get(&c) { return Some(g.clone()); }
    let (b, m, t) = split(c)?; let up = b.is_ascii_uppercase(); let mut g = table().get(&if b == 'i' { 'ı' } else { b })?.clone();
    let mut bb = [f32::MAX, f32::MIN, f32::MIN]; for p in g.lines.iter().flatten() { if p[1] > -60.0 { bb[0] = bb[0].min(p[0]); bb[1] = bb[1].max(p[0]); } bb[2] = bb[2].max(p[1]); }
    let mid = (bb[0] + bb[1]) / 2.0; let k = if up { 0.95 } else { 1.0 };
    // chữ nghiêng nhẹ nên dấu trên lệch phải, dấu nặng lệch trái
    let (cx, y0) = (mid + if up { 40.0 } else { 25.0 }, bb[2] + if up { 45.0 } else { 85.0 });
    let mut put = |l: &[[f32; 2]], x: f32, y: f32| g.lines.push(l.iter().map(|p| [x + p[0] * k, y + p[1] * k]).collect());
    match m {
        '^' => put(&[[-100., 0.], [5., 120.], [95., 5.]], cx, y0), '˘' => put(&[[-95., 115.], [-60., 25.], [0., 0.], [60., 28.], [100., 120.]], cx, y0),
        '+' => { let x = bb[1] - if b == 'u' { 45.0 } else if up { 95.0 } else { 55.0 }; put(&[[0., -20.], [75., 0.], [125., 60.], [120., 140.]], x, bb[2] - if up { 90.0 } else { 40.0 }); }
        _ => {}
    }
    let (dx, dy) = match (m, t) { ('^', 1) | ('^', 3) => (125.0, 75.0), ('^', 2) => (-115.0, 70.0), ('^', 4) => (5.0, 140.0), ('˘', 1..=4) => (5.0, 100.0), ('+', _) => (-20.0, 0.0), _ => (0.0, 0.0) }; let (x, y) = (cx + dx, y0 + dy);
    match t {
        1 => put(&[[85., 165.], [-15., 10.]], x, y), 2 => put(&[[-85., 165.], [25., 10.]], x, y),
        3 => put(&[[-45., 135.], [0., 175.], [50., 145.], [35., 95.], [0., 60.], [0., 12.]], x, y),
        4 => put(&[[-105., 35.], [-60., 95.], [0., 70.], [55., 40.], [110., 105.]], x, y),
        5 => { let r = 13.0; let y = if b == 'y' { -300.0 } else { -130.0 }; let x = if b == 'y' { bb[1] - 40.0 } else { mid - 15.0 }; put(&[[-r, 0.], [0., r], [r, 0.], [0., -r], [-r, 0.]], x, y); }
        _ => {}
    }
    if m == '+' { g.adv += 45.0; } Some(g)
}

/// Làm mềm đường gấp khúc thành nét cong, giữ các góc nhọn. `step` là khoảng cách giữa hai điểm.
pub fn smooth(l: &[[f32; 2]], step: f32) -> Line {
    let n = l.len(); if n < 3 { return l.to_vec(); }
    let len = |a: [f32; 2], b: [f32; 2]| (a[0] - b[0]).hypot(a[1] - b[1]);
    let closed = len(l[0], l[n - 1]) < 1e-3;
    // tiếp tuyến tại mỗi điểm; điểm gãy gắt thì mỗi bên một hướng
    let tan = |i: usize| -> Option<[f32; 2]> {
        let (a, c) = if i == 0 || i == n - 1 { if !closed { return None; } (l[n - 2], l[1]) } else { (l[i - 1], l[i + 1]) }; let b = l[i];
        let (u, v) = ([b[0] - a[0], b[1] - a[1]], [c[0] - b[0], c[1] - b[1]]); let (lu, lv) = (len(a, b).max(1e-6), len(b, c).max(1e-6));
        if (u[0] * v[0] + u[1] * v[1]) / (lu * lv) < 0.2 { return None; }
        let t = [u[0] / lu * lv + v[0] / lv * lu, u[1] / lu * lv + v[1] / lv * lu]; let q = (t[0].hypot(t[1])).max(1e-6); Some([t[0] / q, t[1] / q])
    };
    let mut o = vec![l[0]];
    for i in 0..n - 1 {
        let (a, b) = (l[i], l[i + 1]); let d = len(a, b); if d < 1e-6 { continue; } let s = [(b[0] - a[0]) / d, (b[1] - a[1]) / d];
        let (ta, tb) = (tan(i), tan(i + 1)); let bend = |t: Option<[f32; 2]>, o: Option<[f32; 2]>| t.unwrap_or_else(|| match o { Some(o) => { let k = 2.0 * (o[0] * s[0] + o[1] * s[1]); [k * s[0] - o[0], k * s[1] - o[1]] } None => s });
        let (ta, tb) = (bend(ta, tb), bend(tb, ta)); let k = (d / step).ceil().clamp(1.0, 40.0) as i32;
        for j in 1..=k { let t = j as f32 / k as f32; let (t2, t3) = (t * t, t * t * t); let (h0, h1, h2, h3) = (2.0 * t3 - 3.0 * t2 + 1.0, t3 - 2.0 * t2 + t, 3.0 * t2 - 2.0 * t3, t3 - t2);
            o.push([h0 * a[0] + h1 * d * ta[0] + h2 * b[0] + h3 * d * tb[0], h0 * a[1] + h1 * d * ta[1] + h2 * b[1] + h3 * d * tb[1]]); }
    }
    o
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn every_vietnamese_letter_has_ink() {
        for (_, _, s) in VN { for c in s.chars() { for q in [c, c.to_uppercase().next().unwrap()] { let g = glyph(q).unwrap_or_else(|| panic!("{q}")); assert!(g.adv > 50.0 && g.lines.iter().all(|l| l.len() > 1), "{q}"); } } }
        for c in "đĐ0123456789.,;:!?()[]{}%αβγδεθλμπρσφωΔΣΩ∞≤≥≠≈±×÷⋅∈∉⊂∪∩∅→⇒⇔∫∑∂°′⊥∠ℝℕℤℚ√".chars() { assert!(has(c), "{c}"); }
        // chữ có dấu phải nhiều nét hơn chữ trơn, và không trùng nhau
        assert!(glyph('ộ').unwrap().lines.len() == glyph('o').unwrap().lines.len() + 2); assert_ne!(glyph('ắ').unwrap().lines, glyph('ấ').unwrap().lines);
    }
    #[test] fn loose_marks_are_joined() { assert_eq!(compose("Vie\u{323}\u{302}t Nam, o\u{31b}\u{309} đa\u{302}\u{301}y U\u{31b}\u{301}"), "Việt Nam, ở đấy Ứ"); assert_eq!(compose("x\u{301}"), "x"); }
    #[test] fn smoothing_keeps_ends_and_corners() { let l = [[0.0, 0.0], [100.0, 0.0], [100.0, 100.0]]; let s = smooth(&l, 5.0); assert_eq!(s[0], l[0]); assert!((s.last().unwrap()[1] - 100.0).abs() < 1e-3); assert!(s.iter().any(|p| (p[0] - 100.0).abs() < 0.01 && p[1].abs() < 0.01)); }
}
