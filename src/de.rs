//! Chép đề lên bảng: dàn chữ và công thức thành nét phấn, mỗi câu kèm một khoảng trống để viết lời giải.
//!
//! Mỗi câu có một vạch vô hình ở rất xa lề trái, kéo từ đầu câu tới hết phần trống của câu đó. Vạch là một nét
//! bình thường của bảng nên tự đi theo khi chèn dòng, hoàn tác, chép trang và lưu bài.
use crate::{chu::{self, Line}, tex::*, *};

/// Một dòng trống, đúng bằng một ô kẻ.
pub const ROW: f32 = 55.0;
const MARK_X: f32 = -100_000.0;
const LEFT: f32 = 150.0; const RIGHT: f32 = PAGE_W - 150.0; const TOP: f32 = 55.0;

#[derive(Clone, Copy)]
pub struct Style { /// cỡ chữ (cao chữ hoa), đơn vị bảng
    pub size: f32, pub color: u8, pub accent: u8, pub base: f32, pub feel: Feel, /// số dòng trống sau mỗi câu
    pub blank: u32 }
impl Style {
    /// Lấy đúng cây bút đang chọn; đầu bút không hợp để chép chữ thì thay bằng phấn mịn.
    pub fn of(pen: Pen0, size: f32, blank: u32) -> Style {
        let odd = matches!(pen.2.kind, MARKER | CHISEL); let color = if odd { WHITE } else { pen.0 }; let feel = Feel { contrast: pen.2.contrast.min(0.8), direction: false, kind: if odd { FINE } else { pen.2.kind } };
        Style { size, color, accent: crate::tron(if crate::mau_so(color) == YELLOW { WHITE } else { YELLOW }, crate::muc(color)), base: if odd { 2.4 } else { pen.1 }.clamp(1.5, size * 0.052), feel, blank }
    }
}
/// (màu, nửa bề rộng nét, cảm giác bút)
pub type Pen0 = (u8, f32, Feel);

#[derive(Clone, Debug)]
struct Ink { l: Line, hi: bool, bold: bool }
/// Hộp đã dàn: gốc ở đầu dòng kẻ chữ, y hướng xuống, `a` cao trên và `d` sâu dưới dòng kẻ.
#[derive(Clone, Debug, Default)]
struct Bx { w: f32, a: f32, d: f32, ink: Vec<Ink>, img: Vec<(u32, Rect)> }
impl Bx {
    fn put(&mut self, o: Bx, x: f32, y: f32) {
        self.a = self.a.max(o.a - y); self.d = self.d.max(o.d + y); self.w = self.w.max(x + o.w);
        self.ink.extend(o.ink.into_iter().map(|mut i| { for p in &mut i.l { p[0] += x; p[1] += y; } i })); self.img.extend(o.img.into_iter().map(|(i, r)| (i, Rect { x0: r.x0 + x, y0: r.y0 + y, x1: r.x1 + x, y1: r.y1 + y })));
    }
    fn next(&mut self, o: Bx, gap: f32) { let x = self.w + gap; self.put(o, x, 0.0); }
    fn line(&mut self, l: &[[f32; 2]]) { for p in l { self.a = self.a.max(-p[1]); self.d = self.d.max(p[1]); self.w = self.w.max(p[0]); } self.ink.push(Ink { l: l.to_vec(), hi: false, bold: false }); }
    fn scale(&mut self, k: f32) { self.w *= k; self.a *= k; self.d *= k; for p in self.ink.iter_mut().flat_map(|i| &mut i.l) { p[0] *= k; p[1] *= k; } for (_, r) in &mut self.img { *r = Rect { x0: r.x0 * k, y0: r.y0 * k, x1: r.x1 * k, y1: r.y1 * k }; } }
    fn h(&self) -> f32 { self.a + self.d }
}
struct El { b: Bx, gap: f32, /// được xuống dòng trước phần này
    cut: bool, /// bắt buộc xuống dòng
    br: bool, own: bool }

pub type ImgFn<'a> = &'a mut dyn FnMut(&str) -> Option<(u32, f32, f32)>;
struct Ctx<'a> { s: f32, rng: Rng, img: ImgFn<'a>, lost: usize }
/// Trục phân số so với dòng kẻ, theo cỡ chữ.
const AXIS: f32 = 0.33;

impl Ctx<'_> {
    fn word(&mut self, t: &str, z: f32, st: Sty, math: bool) -> Bx {
        let mut b = Bx { a: z * 0.5, ..Default::default() }; let (kz, ky) = (z * (1.0 + (self.rng.f() - 0.5) * 0.03), (self.rng.f() - 0.5) * z * 0.025);
        let mut prev = ' '; for c in t.chars() {
            let c = match c { 'x' if math => '𝑥', '\u{a0}' => ' ', '‐' | '‑' => '-', '⟨' => '<', '⟩' => '>', '´' => '\'', '·' => '⋅', c => c }; if c == ' ' { b.w += z * 0.3; continue; }
            let Some(g) = chu::glyph(c) else { self.lost += 1; let w = z * 0.4; let x = b.w; b.line(&[[x + 2.0, 0.0], [x + 2.0, -z * 0.7], [x + w, -z * 0.7], [x + w, 0.0], [x + 2.0, 0.0]]); b.w += z * 0.12; continue };
            // o rồi l viết sát nhau dễ đọc thành d
            let k = kz / 1000.0; if c == 'l' && matches!(prev, 'o' | 'c' | 'a' | 'ô' | 'ơ') { b.w += 75.0 * k; } prev = c; let x = b.w; let jy = ky + (self.rng.f() - 0.5) * z * 0.02;
            for l in &g.lines { let l: Line = l.iter().map(|p| [x + p[0] * k, jy - p[1] * k]).collect(); for p in &l { b.a = b.a.max(-p[1]); b.d = b.d.max(p[1]); } b.ink.push(Ink { l: chu::smooth(&l, 5.0), hi: st.hi, bold: st.bold }); }
            // số và chữ in hoa đứng thoáng hơn chữ thường trong phông gốc
            let tight = matches!(c, ')' | ']') as u8 as f32 * 45.0 + matches!(c, '.' | ':') as u8 as f32 * if math { 75.0 } else { 15.0 }; b.w = x + (g.adv + tight + if c.is_ascii_digit() { 20.0 } else if c.is_uppercase() && !math { 5.0 } else { 0.0 }) * k;
        }
        if st.under { let w = b.w; b.line(&[[0.0, z * 0.17], [w, z * 0.15]]); } b
    }
    fn delim(&mut self, c: char, a: f32, d: f32, z: f32) -> Bx {
        let mut b = Bx::default(); if c == '.' { return b; } let h = a + d; let (t, m) = (-a, d); let y = |k: f32| t + h * k; let w = (z * 0.2 + h * 0.05).min(z * 0.55); let arc = |b: &mut Bx, v: &[[f32; 2]]| { let l = chu::smooth(v, 6.0); b.line(&l); };
        match c {
            '(' => arc(&mut b, &[[w, t], [w * 0.42, y(0.2)], [w * 0.2, y(0.5)], [w * 0.42, y(0.8)], [w, m]]), ')' => arc(&mut b, &[[w * 0.2, t], [w * 0.78, y(0.2)], [w, y(0.5)], [w * 0.78, y(0.8)], [w * 0.2, m]]),
            '[' => b.line(&[[w, t], [w * 0.35, t], [w * 0.33, m], [w, m]]), ']' => b.line(&[[w * 0.2, t], [w * 0.85, t], [w * 0.83, m], [w * 0.2, m]]),
            '⌊' => b.line(&[[w * 0.35, t], [w * 0.33, m], [w, m]]), '⌋' => b.line(&[[w * 0.85, t], [w * 0.83, m], [w * 0.2, m]]), '⌈' => b.line(&[[w, t], [w * 0.35, t], [w * 0.33, m]]), '⌉' => b.line(&[[w * 0.2, t], [w * 0.85, t], [w * 0.83, m]]),
            '⟨' => b.line(&[[w, t], [w * 0.2, y(0.5)], [w, m]]), '⟩' => b.line(&[[w * 0.2, t], [w, y(0.5)], [w * 0.2, m]]),
            '{' | '}' => { let q = z * 0.12; let mid = y(0.5); let r = (h * 0.12).min(z * 0.3); let mut v = vec![[2.6 * q, t], [1.7 * q, t + r * 0.35], [1.4 * q, t + r], [1.4 * q, mid - r], [1.1 * q, mid - r * 0.35]]; let mut u = v.clone(); v.push([0.35 * q, mid]); u.push([0.35 * q, mid]); let mut u: Vec<_> = u.iter().map(|p| [p[0], mid * 2.0 - p[1]]).collect(); if c == '}' { for p in v.iter_mut().chain(&mut u) { p[0] = 3.0 * q - p[0]; } } arc(&mut b, &v); u.reverse(); arc(&mut b, &u); b.w = 2.8 * q; }
            '|' | '∣' => b.line(&[[w * 0.5, t], [w * 0.48, m]]), '∥' => { b.line(&[[w * 0.3, t], [w * 0.28, m]]); b.line(&[[w * 0.8, t], [w * 0.78, m]]); }
            _ => return self.word(&c.to_string(), z, Sty::default(), true),
        }
        b.w = b.w.max(w * 1.05); b
    }
    fn cls(m: &M) -> Cls { match m { M::Ch(_, c) => *c, M::Scr { b, .. } => Self::cls(b), M::Arrow(..) => Cls::Rel, M::Over { b, .. } | M::Strike(b) => match &b[..] { [M::Ch(_, c)] => *c, _ => Cls::Ord }, _ => Cls::Ord } }
    /// Các mảnh của công thức, tách trước dấu quan hệ để dòng dài xuống hàng đúng chỗ.
    fn pieces(&mut self, v: &[M], z: f32, disp: bool, script: bool) -> Vec<Bx> {
        let mut o: Vec<Bx> = vec![Bx::default()]; let mut prev: Option<Cls> = None; let mut op = false; let mut pend = 0.0;
        for m in v {
            if let M::Sp(k) = m { pend += k * z; continue; } let mut c = Self::cls(m); if c == Cls::Bin && matches!(prev, None | Some(Cls::Bin | Cls::Rel | Cls::Open | Cls::Punct)) { c = Cls::Ord; }
            let k = if script { 0.25 } else { 1.0 }; let is_op = |m: &M| match m { M::Op(..) => true, M::Scr { b, .. } => matches!(**b, M::Op(..)), _ => false };
            let side = |c: Option<Cls>| match c { Some(Cls::Rel) => 0.24, Some(Cls::Bin) => 0.17, _ => 0.0 }; let mut gap = z * k * f32::max(side(prev), if prev.is_some() { side(Some(c)) } else { 0.0 }); if prev == Some(Cls::Punct) { gap = gap.max(z * k * 0.2); }
            if op && c != Cls::Open && !matches!(m, M::Del(..)) && gap == 0.0 { gap = z * 0.16; } if is_op(m) && matches!(prev, Some(Cls::Ord | Cls::Close)) { gap = gap.max(z * 0.13); }
            let b = self.atom(m, z, disp, script); gap += std::mem::take(&mut pend);
            if !script && c == Cls::Rel && prev.is_some() && o.last().is_some_and(|b| b.w > z) || (!script && prev == Some(Cls::Punct) && gap > z * 0.15) || gap > z * 0.9 { let mut n = Bx::default(); n.w = gap; n.next(b, 0.0); o.push(n); } else { o.last_mut().unwrap().next(b, gap); }
            prev = Some(c); op = is_op(m);
        }
        o.last_mut().unwrap().w += pend; o
    }
    fn math(&mut self, v: &[M], z: f32, disp: bool, script: bool) -> Bx { let mut o = Bx::default(); for p in self.pieces(v, z, disp, script) { o.next(p, 0.0); } o }
    fn small(z: f32) -> f32 { z * 0.68 }
    fn atom(&mut self, m: &M, z: f32, disp: bool, script: bool) -> Bx {
        let ax = -AXIS * z; let pen = z * 0.05;
        match m {
            M::Ch(c, _) => { if matches!(c, '|') { return self.delim('|', z * 1.0, z * 0.22, z); } let mut b = self.word(&c.to_string(), z, Sty::default(), true); if matches!(c, 'f') { b.w += z * 0.05; } b }
            M::Op(s, _) => { let big = matches!(s.as_str(), "∑" | "∏" | "∫" | "∬"); let mut b = self.word(s, if big && !script { z * if s.starts_with(['∫', '∬']) { 1.15 } else { 1.05 } } else { z }, Sty::default(), false); if big { b.w += z * 0.05; } b }
            M::Txt(v) => self.inline(v, z), M::Row(v) => self.math(v, z, disp, script), M::Sp(k) => Bx { w: z * k, ..Default::default() },
            M::Frac(n, d, k) => {
                let q = if script { z * 0.85 } else if *k == 2 || (*k != 1 && !disp) { z * 0.8 } else { z }; let (n, d) = (self.math(n, q, false, script), self.math(d, q, false, script)); let w = n.w.max(d.w) + z * 0.24; let mut b = Bx::default(); let g = z * 0.13;
                let (nw, dw, nd, da) = (n.w, d.w, n.d, d.a); b.put(n, (w - nw) / 2.0, ax - g - nd); b.put(d, (w - dw) / 2.0, ax + g + pen + da); if *k != 3 { b.line(&[[z * 0.03, ax + 0.8], [w / 2.0, ax - 0.4], [w - z * 0.03, ax]]); } b.w = w; let mut o = Bx { w: z * 0.05, ..Default::default() }; o.next(b, 0.0); o.w += z * 0.05; o
            }
            M::Sqrt(k, v) => {
                let a = self.math(v, z, disp, script); let (top, bot) = (a.a.max(z * 0.8) + z * 0.13, a.d.max(z * 0.03)); let x = z * 0.42; let w = a.w; let mut b = Bx::default(); let h = top + bot;
                b.line(&[[0.0, bot - h * 0.42], [z * 0.1, bot - h * 0.48], [z * 0.24, bot], [x, -top], [x + w + z * 0.12, -top - 0.6], [x + w + z * 0.13, -top + z * 0.1]]); b.put(a, x + z * 0.06, 0.0); b.w = x + w + z * 0.18;
                if !k.is_empty() { let k = self.math(k, z * 0.55, false, true); let y = bot - h * 0.52 - k.d; let kw = k.w; let shift = (kw - z * 0.2).max(0.0); let mut c = Bx::default(); c.put(b, shift, 0.0); c.put(k, 0.0, y); return c; } b
            }
            M::Scr { b, sup, sub, lim } => {
                let base = self.atom(b, z, disp, script); let q = if script { z * 0.8 } else { Self::small(z) }; let lim = *lim || matches!(**b, M::Op(_, true)); let mut o = Bx::default();
                let u = if sup.is_empty() { None } else { Some(self.math(sup, q, false, true)) }; let l = if sub.is_empty() { None } else { Some(self.math(sub, q, false, true)) };
                if lim { let w = base.w.max(u.as_ref().map_or(0.0, |b| b.w)).max(l.as_ref().map_or(0.0, |b| b.w)); let (bw, ba, bd) = (base.w, base.a, base.d); o.put(base, (w - bw) / 2.0, 0.0); if let Some(u) = u { let (uw, ud) = (u.w, u.d); o.put(u, (w - uw) / 2.0, -ba - z * 0.1 - ud); } if let Some(l) = l { let (lw, la) = (l.w, l.a); o.put(l, (w - lw) / 2.0, bd + z * 0.1 + la); } o.w = w; return o; }
                let (bw, ba, bd) = (base.w, base.a, base.d); let int = matches!(&**b, M::Op(s, _) if s.starts_with(['∫', '∬'])); let prime = matches!(sup[..], [M::Ch('′' | '″' | '‴', _)]); o.put(base, 0.0, 0.0); let mut w = bw;
                if let Some(u) = u { let y = if prime { 0.0 } else { -(ba - q * 0.42).max(z * 0.42) }; let u = if prime { self.math(sup, z, false, script) } else { u }; let y = if prime { -(ba - z * 0.95).max(0.0) } else { y.min(-(z * 0.3 + u.d)) }; w = w.max(bw + u.w); o.put(u, bw + if int { z * 0.05 } else { 0.0 }, y); }
                if let Some(l) = l { let y = (bd + q * 0.1).max(l.a - z * if sup.is_empty() { 0.28 } else { 0.16 }).max(z * 0.16); let x = bw - if int { z * 0.22 } else { 0.0 }; w = w.max(x + l.w); o.put(l, x, y); } o.w = w + z * 0.04; o
            }
            M::Acc(c, v) => {
                let a = self.math(v, z, disp, script); let (w, t) = (a.w, -a.a - z * 0.13); let mid = w / 2.0; let bd = a.d; let mut b = Bx::default(); b.put(a, 0.0, 0.0); let (x0, x1) = if w < z * 0.45 { (mid - z * 0.2, mid + z * 0.26) } else { (z * 0.03, w) }; let h = z * 0.1; let sm = |b: &mut Bx, l: &[[f32; 2]]| { let l = chu::smooth(l, 5.0); b.line(&l); };
                match c {
                    '→' => { b.line(&[[x0, t], [x1, t - 0.5]]); b.line(&[[x1 - h * 1.3, t - h * 0.8], [x1, t - 0.5], [x1 - h * 1.3, t + h * 0.8]]); } '←' => { b.line(&[[x1, t], [x0, t]]); b.line(&[[x0 + h * 1.3, t - h * 0.8], [x0, t], [x0 + h * 1.3, t + h * 0.8]]); }
                    '¯' => b.line(&[[x0, t], [x1, t]]), '_' => b.line(&[[x0, bd + z * 0.1], [x1, bd + z * 0.1]]), '^' => b.line(&[[x0, t + h * 0.5], [(x0 + x1) / 2.0, t - h - w * 0.05], [x1, t + h * 0.5]]),
                    '⌢' => sm(&mut b, &[[x0, t + h * 0.4], [x0 + (x1 - x0) * 0.25, t - h * 0.7], [(x0 + x1) / 2.0, t - h], [x0 + (x1 - x0) * 0.75, t - h * 0.7], [x1, t + h * 0.4]]), '~' => sm(&mut b, &[[x0, t + h * 0.3], [x0 + (x1 - x0) * 0.27, t - h * 0.7], [(x0 + x1) / 2.0, t], [x0 + (x1 - x0) * 0.73, t + h * 0.7], [x1, t - h * 0.4]]),
                    '.' | ':' => for d in if *c == '.' { vec![0.0] } else { vec![-h, h] } { b.line(&[[mid + d, t], [mid + d + 1.0, t + 1.0]]); }
                    '⏞' | '⏟' => { let (y, s) = if *c == '⏞' { (t, -1.0) } else { (bd + z * 0.13, 1.0) }; let e = y + s * h; let r = h.min(w / 5.0); sm(&mut b, &[[x0, y - s * h * 0.3], [x0 + r, e], [mid - r, e], [mid, e + s * h]]); sm(&mut b, &[[mid, e + s * h], [mid + r, e], [x1 - r, e], [x1, y - s * h * 0.3]]); }
                    _ => {}
                }
                b.w = w.max(x1); b
            }
            M::Del(l, v, r) => { let q = self.math(v, z, disp, script); let half = (q.a + ax).max(q.d - ax).max(z * 0.55) + z * 0.05; let (a, d) = if q.h() < z * 1.35 { (z * 0.95, z * 0.24) } else { (half - ax, half + ax) }; let mut b = self.delim(*l, a, d, z); b.w += z * 0.03; b.next(q, 0.0); let r = self.delim(*r, a, d, z); b.next(r, z * 0.03); b }
            M::Tab(t) => self.table(t, z, true),
            M::Over { b, top, bot } => { let q = Self::small(z); let b = self.math(b, z, disp, script); let (t, u) = (self.math(top, q, false, true), self.math(bot, q, false, true)); let w = b.w.max(t.w).max(u.w); let (bw, ba, bd) = (b.w, b.a, b.d); let mut o = Bx::default(); o.put(b, (w - bw) / 2.0, 0.0); if !top.is_empty() { let (tw, td) = (t.w, t.d); o.put(t, (w - tw) / 2.0, -ba - z * 0.1 - td); } if !bot.is_empty() { let (uw, ua) = (u.w, u.a); o.put(u, (w - uw) / 2.0, bd + z * 0.1 + ua); } o.w = w; o }
            M::Arrow(c, t, u) => { let q = Self::small(z); let (t, u) = (self.math(t, q, false, true), self.math(u, q, false, true)); let w = t.w.max(u.w).max(z * 0.7) + z * 0.4; let mut o = Bx::default(); let (h, k) = (z * 0.11, z * 0.15); o.line(&[[0.0, ax], [w, ax]]); if *c == '⇌' { o.ink.clear(); let g = z * 0.07; o.line(&[[0.0, ax - g], [w, ax - g], [w - k, ax - g - h]]); o.line(&[[w, ax + g], [0.0, ax + g], [k, ax + g + h]]); } else if *c == '←' { o.line(&[[k, ax - h], [0.0, ax], [k, ax + h]]); } else { o.line(&[[w - k, ax - h], [w, ax], [w - k, ax + h]]); } let (tw, td, uw, ua) = (t.w, t.d, u.w, u.a); o.put(t, (w - tw) / 2.0 - z * 0.05, ax - z * 0.2 - td); o.put(u, (w - uw) / 2.0 - z * 0.05, ax + z * 0.12 + ua); o.w = w; o }
            M::Boxed(v) => { let q = self.math(v, z, disp, script); let p = z * 0.18; let (w, a, d) = (q.w + 2.0 * p, q.a + p, q.d + p); let mut o = Bx::default(); o.put(q, p, 0.0); o.line(&[[0.0, -a], [w, -a], [w, d], [0.0, d], [0.0, -a]]); o }
            M::Strike(v) => { let mut q = self.math(v, z, disp, script); let (w, a, d) = (q.w, q.a, q.d); q.line(&[[0.0, d], [w, -a]]); q }
        }
    }
    fn table(&mut self, t: &Table, z: f32, math: bool) -> Bx {
        let n = t.cols.len(); let boxed = t.vl.iter().any(|v| *v) || t.hl.iter().any(|v| *v); let mut cw = vec![0.0f32; n]; let mut rows = vec![];
        // ô chữ dài thì tự xuống dòng để bảng không tràn
        let cap = ((RIGHT - LEFT) / n.max(1) as f32 - z * t.gap).max(z * 4.0); let mut nat = vec![]; let mut rows_n = 0;
        // ô gộp: không tính vào bề rộng, chiều cao của riêng cột hay hàng nào
        let joined = |r: usize, k: usize| t.span.iter().any(|s| s[0] == r && s[1] == k && s[2] > 1); let deep = |r: usize, k: usize| t.span.iter().find(|s| s[0] == r && s[1] == k && s[3] > 1).map(|s| s[3]);
        for r in &t.rows { let v: Vec<Bx> = r.iter().map(|c| self.inline(c, z)).collect(); for (k, b) in v.iter().enumerate() { if !joined(rows_n, k) { cw[k] = cw[k].max(b.w); } } rows_n += 1; nat.push(v); }
        let wide = cw.iter().sum::<f32>() + z * t.gap * n as f32 > RIGHT - LEFT; if wide { cw = vec![0.0; n]; }
        for (i, (r, v)) in t.rows.iter().zip(nat).enumerate() { let v: Vec<Bx> = if wide { r.iter().enumerate().map(|(k, c)| { let cap = cap * t.span.iter().find(|s| s[0] == i && s[1] == k).map_or(1, |s| s[2]) as f32; let e = self.els(c, z); stack(rows_of(e, cap, 0.0), z * 1.35, false, cap) }).collect() } else { v }; for (k, b) in v.iter().enumerate() { if !joined(i, k) { cw[k] = cw[k].max(b.w); } } rows.push(v); }
        for s in t.span.iter().filter(|s| s[2] > 1) { let Some(b) = rows.get(s[0]).and_then(|r| r.get(s[1])) else { continue }; let e = (s[1] + s[2]).min(n); let have = cw[s[1]..e].iter().sum::<f32>() + z * t.gap.max(0.5) * (e - s[1]).saturating_sub(1) as f32; if b.w > have { let q = (b.w - have) / (e - s[1]) as f32; for w in &mut cw[s[1]..e] { *w += q; } } }
        let pad = if boxed { z * t.gap.max(0.5) } else { z * t.gap }; let mut xs = vec![0.0]; for w in &cw { let x = xs.last().unwrap() + w + pad; xs.push(x); } let gap = if math && !boxed { z * 0.22 } else { z * 0.42 };
        let mut b = Bx::default(); let mut y = 0.0; let mut ys = vec![0.0];
        let mut held = vec![]; for (i, r) in rows.into_iter().enumerate() { let one: Vec<&Bx> = r.iter().enumerate().filter(|(k, _)| deep(i, *k).is_none()).map(|x| x.1).collect(); let a = one.iter().map(|b| b.a).fold(z * 0.72, f32::max); let d = one.iter().map(|b| b.d).fold(z * 0.12, f32::max); let base = y + gap / 2.0 + a; for (k, c) in r.into_iter().enumerate() { if let Some(n) = deep(i, k) { held.push((i, k, n, c)); continue; } let sp = t.span.iter().find(|s| s[0] == i && s[1] == k); let free = sp.map_or(cw[k], |s| xs[(k + s[2]).min(n)] - xs[k] - pad) - c.w; let x = xs[k] + pad / 2.0 + match if sp.is_some() { 'c' } else { t.cols[k] } { 'c' => free / 2.0, 'r' => free, _ => 0.0 }; b.put(c, x, base); } y = base + d + gap / 2.0; ys.push(y); }
        for (i, k, m, c) in held { let e = ys[(i + m).min(ys.len() - 1)]; let mid = (ys[i] + e) / 2.0; let sp = t.span.iter().find(|s| s[0] == i && s[1] == k).map_or(1, |s| s[2]); let x = xs[k] + (xs[(k + sp).min(n)] - xs[k] - c.w) / 2.0; let y = mid + (c.a - c.d) / 2.0; b.put(c, x, y); }
        // kẻ dọc đứt ở ô gộp ngang, kẻ ngang một phần theo \\cline
        for p in &t.part { let y = ys[p[0].min(ys.len() - 1)]; b.line(&[[xs[p[1].min(n)], y], [xs[p[2].min(n)], y]]); }
        let w = *xs.last().unwrap(); for (k, h) in t.hl.iter().enumerate() { if *h { let y = ys[k.min(ys.len() - 1)]; b.line(&[[0.0, y], [w, y]]); } } for (k, v) in t.vl.iter().enumerate() { if *v { let x = xs[k.min(n)]; let mut y0 = 0.0; for i in 0..ys.len() - 1 { if t.span.iter().any(|s| s[1] < k && k < s[1] + s[2] && s[0] <= i && i < s[0] + s[3]) { if ys[i] > y0 { b.line(&[[x, y0], [x, ys[i]]]); } y0 = ys[i + 1]; } } if y > y0 { b.line(&[[x, y0], [x, y]]); } } }
        b.w = w; b.a = 0.0; b.d = y; let (l, r) = (t.l, t.r); let ax = -AXIS * z; let up = ax - y / 2.0; let mut c = Bx::default(); c.put(b, 0.0, up); c.a = -up; c.d = y + up;
        let (a, d) = (c.a - gap * 0.2, c.d - gap * 0.2); let mut o = self.delim(l, a, d, z); o.next(c, 0.0); let r = self.delim(r, a, d, z); o.next(r, 0.0); o
    }
    /// Bảng biến thiên.
    /// Hình TikZ: phóng cho vừa bảng, nhãn viết tay cùng cỡ với chữ trong đề.
    fn pic(&mut self, t: &tex::tikz::Pic, z: f32) -> Bx {
        let all: Vec<[f32; 2]> = t.lines.iter().flat_map(|l| l.l.iter().copied()).chain(t.dots.iter().map(|d| d.0)).chain(t.labels.iter().map(|l| l.at)).collect(); let (a, e) = all.iter().fold(([f32::MAX; 2], [f32::MIN; 2]), |q, p| ([q.0[0].min(p[0]), q.0[1].min(p[1])], [q.1[0].max(p[0]), q.1[1].max(p[1])])); let (w, h) = ((e[0] - a[0]).max(0.1), (e[1] - a[1]).max(0.1));
        let k = if t.run { (z * 2.2).min(1700.0 / w) } else { (z * 2.2).min(1700.0 / w).min(1000.0 / h).max((z * 5.0 / w.max(h)).min(z * 4.0)) }; let at = |p: [f32; 2]| [(p[0] - a[0]) * k, (a[1] - p[1]) * k]; let mut b = Bx::default(); let tz = z * 0.84;
        for l in &t.lines { let v: Vec<[f32; 2]> = l.l.iter().map(|p| at(*p)).collect(); let n = b.ink.len(); match l.dash { 0 => b.line(&v), d => { let (on, off) = if d == 1 { (z * 0.24, z * 0.17) } else { (z * 0.03, z * 0.15) }; for s in dashes(&v, on, off) { b.line(&s); } } } for i in &mut b.ink[n..] { i.hi = l.hi; } }
        for (p, full) in &t.dots { let c = at(*p); let r = z * if *full { 0.045 } else { 0.075 }; let ring = |r: f32| -> Vec<[f32; 2]> { (0..=12).map(|i| { let (s, q) = (i as f32 * std::f32::consts::TAU / 12.0).sin_cos(); [c[0] + r * q, c[1] + r * s] }).collect() }; b.line(&ring(r)); if *full { b.line(&[[c[0] - r * 0.6, c[1]], [c[0] + r * 0.6, c[1]]]); } }
        for l in &t.labels { let q = self.inline(&l.t, tz); let c = at(l.at); let dx = l.side[0] as f32; let pad = z * if l.side[0] != 0 && l.side[1] != 0 { 0.12 } else { 0.16 }; let x = c[0] + dx * pad - q.w * (0.5 - dx * 0.5); let (top, low) = (q.ink.iter().flat_map(|i| &i.l).map(|p| p[1]).fold(f32::MAX, f32::min).min(0.0), q.ink.iter().flat_map(|i| &i.l).map(|p| p[1]).fold(0.0, f32::max)); let y = match l.side[1] { 1 => c[1] - pad - low, -1 => c[1] + pad - top, _ if l.frame == 4 => c[1] + tz * 0.47, _ => c[1] - (top + low) / 2.0 };
            // nhãn có nền trắng nằm trên đường thì đường chừa chỗ cho chữ
            if l.frame == 3 { let g = z * 0.12; let (x0, x1, y0, y1) = (x - g, x + q.w + g, y + top - g, y + low + g); let hit = |p: &[f32; 2]| p[0] > x0 && p[0] < x1 && p[1] > y0 && p[1] < y1; for i in std::mem::take(&mut b.ink) { let fine: Line = i.l.windows(2).flat_map(|w| { let n = ((w[1][0] - w[0][0]).hypot(w[1][1] - w[0][1]) / 6.0).ceil().max(1.0) as usize; (0..n).map(|k| { let t = k as f32 / n as f32; [w[0][0] + (w[1][0] - w[0][0]) * t, w[0][1] + (w[1][1] - w[0][1]) * t] }).collect::<Vec<_>>() }).chain(i.l.last().copied()).collect(); if !fine.iter().any(hit) { b.ink.push(i); continue; } for c in fine.split(hit) { if c.len() > 1 { b.ink.push(Ink { l: c.to_vec(), ..i }); } } } }
            let (w, n) = (q.w, b.ink.len()); b.put(q, x, y); if l.hi { for i in &mut b.ink[n..] { i.hi = true; } } if matches!(l.frame, 1 | 2) { let g = z * 0.18; let (x0, x1, y0, y1) = (x - g, x + w + g, y + top - g, y + low + g); if l.frame == 1 { b.line(&[[x0, y1], [x0, y0], [x1, y0], [x1, y1], [x0, y1]]); } else { let (m, r) = ([(x0 + x1) / 2.0, (y0 + y1) / 2.0], (x1 - x0).max(y1 - y0) / 2.0); b.line(&(0..=48).map(|i| { let (s, q) = (i as f32 * std::f32::consts::TAU / 48.0).sin_cos(); [m[0] + r * q, m[1] + r * s] }).collect::<Vec<_>>()); } } }
        // nhãn có thể thò ra bên trái: dời cả hình cho đủ chỗ
        let x0 = b.ink.iter().flat_map(|i| &i.l).map(|p| p[0]).fold(0.0, f32::min); if t.run { let w = b.ink.iter().flat_map(|i| &i.l).map(|p| p[0]).fold(0.0, f32::max); let mut o = Bx::default(); o.put(b, -x0, -a[1] * k - z * 0.47); o.w = w - x0; return o; } let mut o = Bx::default(); let w = b.w; o.put(b, -x0, 0.0); o.w = w - x0; let (top, low) = (o.a, o.d); let mut r = Bx::default(); r.put(o, 0.0, -low); r.a = top + low; r.d = 0.0; r
    }
    fn vary(&mut self, t: &Vary, z: f32) -> Bx {
        let heads: Vec<Bx> = t.heads.iter().map(|h| self.inline(&h.0, z)).collect(); let xs: Vec<Bx> = t.xs.iter().map(|x| self.inline(x, z)).collect(); let n = xs.len(); let hw = heads.iter().map(|b| b.w).fold(0.0, f32::max) + z * 1.1; let mut o = Bx::default();
        let mut wide = xs.iter().map(|b| b.w).fold(0.0, f32::max); let mut vals = vec![]; for r in &t.rows { if let VRow::Var(v) = r { let q: Vec<Vec<Bx>> = v.iter().map(|(_, p)| p.iter().map(|c| self.inline(c, z)).collect()).collect(); for b in q.iter().flatten() { wide = wide.max(b.w); } vals.push(q); } else { vals.push(vec![]); } }
        let step = (wide + z * 1.6).max(z * 3.4); let px = |k: usize| hw + z * 0.5 + wide / 2.0 + step * k as f32; let w = px(n - 1) + wide / 2.0 + z * 0.4; let mut y = 0.0;
        for (i, h) in heads.into_iter().enumerate() {
            let row = if i == 0 { None } else { t.rows.get(i - 1) }; let hh = match row { Some(VRow::Var(_)) => vals[i - 1].iter().flatten().map(|b| b.h()).fold(z, f32::max) * 2.0 + z * 1.6, _ => h.h().max(z) + z * 0.7 }.max(xs.iter().map(|b| if i == 0 { b.h() + z * 0.5 } else { 0.0 }).fold(0.0, f32::max)); let c = y + hh / 2.0;
            let mid = |b: &Bx| c + (b.a - b.d) / 2.0; let (hx, my) = ((hw - h.w) / 2.0, mid(&h)); o.put(h, hx, my);
            if i == 0 { for (k, x) in xs.iter().enumerate() { let q = x.clone(); let (a, b) = (px(k) - q.w / 2.0, mid(&q)); o.put(q, a, b); } }
            let bars = |o: &mut Bx, x: f32| { o.line(&[[x - z * 0.06, y], [x - z * 0.06, y + hh]]); o.line(&[[x + z * 0.06, y], [x + z * 0.06, y + hh]]); };
            match row {
                Some(VRow::Line(v)) => for (k, s) in v.iter().enumerate().take(2 * n - 1) { let x = hw + z * 0.5 + wide / 2.0 + step * k as f32 / 2.0; let key = if let [In::Word(w, _)] = &s[..] { w.as_str() } else { "" }; match key {
                    "z" | "0" => { o.line(&[[x, y], [x, c - z * 0.42]]); o.line(&[[x, c + z * 0.42], [x, y + hh]]); let b = self.word("0", z * 0.8, Sty::default(), true); let q = b.w / 2.0; let my = c + (b.a - b.d) / 2.0; o.put(b, x - q, my); } "t" => o.line(&[[x, y], [x, y + hh]]), "d" => bars(&mut o, x), "h" => {}
                    _ => { let b = if key == "+" || key == "-" { self.word(if key == "+" { "+" } else { "−" }, z, Sty::default(), true) } else { self.inline(s, z) }; let (q, m) = (b.w / 2.0, mid(&b)); o.put(b, x - q, m); } } },
                Some(VRow::Var(v)) => { let mut prev: Option<(f32, f32)> = None;
                    for (k, (key, _)) in v.iter().enumerate().take(n) { let x = px(k); let mut q = vals[i - 1][k].clone().into_iter(); let sg: Vec<bool> = key.chars().filter(|c| matches!(c, '+' | '-')).map(|c| c == '+').collect(); if sg.is_empty() { if key.contains('D') { bars(&mut o, x); prev = None; } continue; }
                        let dbl = key.contains('D'); if dbl { bars(&mut o, x); } let first = key.starts_with(['+', '-']); let lev = |b: &Bx, up: bool| if up { y + z * 0.3 + b.a } else { y + hh - z * 0.3 - b.d };
                        for (j, up) in sg.iter().enumerate() { let left = dbl && j == 0 && first; let right = dbl && !left; let b = q.next().unwrap_or_default(); let b = if b.w == 0.0 && dbl { q.next().unwrap_or(b) } else { b }; let my = if b.w > 0.0 { lev(&b, *up) } else if *up { y + z } else { y + hh - z * 0.3 }; let cy = my + (b.d - b.a) / 2.0; let bx = if left { x - z * 0.2 - b.w } else if right { x + z * 0.2 } else { x - b.w / 2.0 }; let bw = b.w; o.put(b, bx, my);
                            if !right || first && j == 0 { if let Some((x0, y0)) = prev { let (x1, y1) = (bx - z * 0.2, cy); let l = (x1 - x0).hypot(y1 - y0).max(1.0); let u = [(x1 - x0) / l, (y1 - y0) / l]; let r = z * 0.2; o.line(&[[x0, y0], [x1, y1]]); o.line(&[[x1 - r * (u[0] - 0.5 * u[1]), y1 - r * (u[1] + 0.5 * u[0])], [x1, y1], [x1 - r * (u[0] + 0.5 * u[1]), y1 - r * (u[1] - 0.5 * u[0])]]); } }
                            prev = if left { None } else { Some((bx + bw + z * 0.2, cy)) }; } } }
                None => {}
            }
            y += hh; if i + 1 < t.heads.len() { o.line(&[[0.0, y], [w, y]]); }
        }
        o.line(&[[hw, 0.0], [hw, y]]); o.line(&[[0.0, 0.0], [w, 0.0], [w, y], [0.0, y], [0.0, 0.0]]); let mut c = Bx::default(); c.put(o, 0.0, -z); c.a = z; c.d = y - z; c.w = w; c
    }
    fn els(&mut self, v: &[In], z: f32) -> Vec<El> {
        let mut o: Vec<El> = vec![]; let (mut sp, mut br, mut was_hi) = (false, false, false);
        for i in v {
            let (gap, cut) = (if sp { z * 0.3 } else { 0.0 }, sp);
            match i {
                In::Sp => { sp = true; continue; } In::Br => { br = true; continue; }
                In::Word(w, s) => { let b = self.word(w, z, *s, false); let gap = if sp && was_hi && !s.hi { z * 0.45 } else { gap }; was_hi = s.hi; o.push(El { b, gap, cut, br, own: false }); }
                In::Math(m, d) => { let gap = if sp && std::mem::take(&mut was_hi) { z * 0.45 } else { gap }; for (k, b) in self.pieces(m, z, *d, false).into_iter().enumerate() { o.push(El { b, gap: if k == 0 { gap } else { 0.0 }, cut: k > 0 || cut, br: k == 0 && br, own: false }); } }
                In::Tab(t) => { let b = self.table(t, z, false); let own = b.h() > z * 2.0; o.push(El { b, gap, cut: true, br, own }); }
                In::Vary(t) => { let b = self.vary(t, z); o.push(El { b, gap: 0.0, cut: true, br: true, own: true }); }
                In::Pic(t) if t.run => { let b = self.pic(t, z); o.push(El { b, gap: z * 0.34, cut: true, br: false, own: false }); }
                In::Pic(t) => { let b = self.pic(t, z); o.push(El { b, gap: 0.0, cut: true, br: true, own: true }); }
                In::Fig(f) => { let b = match f.as_deref().and_then(|f| (self.img)(f)) { Some((id, w, h)) => { let k = (1100.0 / w).min(650.0 / h).min(if w < 700.0 { 1.6 } else { 1.0 }); let (w, h) = (w * k, h * k); Bx { w, a: h, d: 0.0, ink: vec![], img: vec![(id, Rect { x0: 0.0, y0: -h, x1: w, y1: 0.0 })] } }
                    None => { let (w, h) = (z * 13.0, z * 5.5); let mut b = Bx::default(); b.line(&[[0.0, 0.0], [0.0, -h], [w, -h], [w, 0.0], [0.0, 0.0]]); let t = self.word("(hình vẽ)", z * 0.8, Sty::default(), false); let x = (w - t.w) / 2.0; b.put(t, x, -h / 2.0 + z * 0.2); b } }; o.push(El { b, gap: 0.0, cut: true, br: true, own: true }); }
            }
            sp = false; br = false;
        }
        // phần đứng riêng một hàng thì phần sau nó phải xuống dòng
        for k in 1..o.len() { if o[k - 1].own { o[k].br = true; } if o[k].own { o[k].br = true; } } o
    }
    fn inline(&mut self, v: &[In], z: f32) -> Bx { let mut b = Bx::default(); for e in self.els(v, z) { b.next(e.b, e.gap); } b.w += if matches!(v.last(), Some(In::Sp)) && v.len() > 1 { z * 0.3 } else { 0.0 }; if matches!(v.first(), Some(In::Sp)) && v.len() > 1 { let mut c = Bx { w: 0.0, ..Default::default() }; c.next(b, 0.0); return c; } b }
}
/// Chia đường thành các vạch dài `on`, cách nhau `off`.
fn dashes(l: &[[f32; 2]], on: f32, off: f32) -> Vec<Vec<[f32; 2]>> {
    let mut o = vec![]; let mut cur = vec![l[0]]; let mut left = on; let mut down = true;
    for w in l.windows(2) { let (mut a, b) = (w[0], w[1]); loop { let d = (b[0] - a[0]).hypot(b[1] - a[1]); if d <= left { left -= d; if down { cur.push(b); } break; } let t = left / d; a = [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]; if down { cur.push(a); o.push(std::mem::take(&mut cur)); left = off; } else { cur = vec![a]; left = on; } down = !down; } }
    if cur.len() > 1 { o.push(cur); } o
}
/// Một hàng đã xếp: các mảnh kèm vị trí ngang.
struct Row { v: Vec<(f32, Bx)>, w: f32, a: f32, d: f32, own: bool }
fn rows_of(e: Vec<El>, maxw: f32, hang: f32) -> Vec<Row> {
    let mut o: Vec<Row> = vec![]; let mut x = 0.0; let mut it = e.into_iter().peekable();
    // gom các mảnh dính liền nhau, không cho dấu chấm rơi xuống đầu dòng
    while let Some(f) = it.next() {
        let mut g = vec![f]; while it.peek().is_some_and(|n| !n.cut && !n.br) { g.push(it.next().unwrap()); } let w: f32 = g.iter().skip(1).map(|e| e.gap + e.b.w).sum::<f32>() + g[0].b.w; let first = o.is_empty(); let room = maxw - if o.len() > 1 || (first && false) { hang } else { 0.0 };
        if first || g[0].br || x + g[0].gap + w > room { let ind = if first { 0.0 } else { hang }; o.push(Row { v: vec![], w: 0.0, a: 0.0, d: 0.0, own: g[0].own }); x = ind; g[0].gap = 0.0; if w > maxw - ind { let k = (maxw - ind) / w; for e in &mut g { e.b.scale(k); e.gap *= k; } } }
        let r = o.last_mut().unwrap(); for e in g { x += e.gap; r.a = r.a.max(e.b.a); r.d = r.d.max(e.b.d); let w = e.b.w; r.v.push((x, e.b)); x += w; } r.w = x;
    }
    o
}
fn stack(rows: Vec<Row>, pitch: f32, center: bool, maxw: f32) -> Bx { let mut b = Bx::default(); let mut y = 0.0; let mut pd = 0.0; for (k, r) in rows.into_iter().enumerate() { if k > 0 { y += pitch.max(pd + r.a + pitch * 0.12); } pd = r.d; let dx = if center { (maxw - r.w) / 2.0 } else { 0.0 }; for (x, c) in r.v { b.put(c, x + dx, y); } } b }

/// Dàn một dòng LaTeX (chữ thường lẫn `$...$`): các đường bút, bề rộng, phần cao trên và sâu dưới dòng kẻ. Gốc ở đầu dòng kẻ.
pub fn dong_tex(src: &str, z: f32) -> (Vec<Line>, f32, f32, f32) {
    let d = tex::parse(src); let mut img = |_: &str| None; let mut c = Ctx { s: z, rng: Rng(0x2F6E2B), img: &mut img, lost: 0 }; let mut o = Bx::default();
    for b in &d.b { if let Bl::P { ins, .. } = b { let x = c.inline(ins, z); o.next(x, 0.0); } } (o.ink.into_iter().map(|i| i.l).collect(), o.w, o.a, o.d)
}

/// Một nét phấn từ đường đã dàn: kéo xuống thì đậm hơn, hai đầu thon nhẹ.
pub fn ink(l: &[[f32; 2]], base: f32, feel: Feel, out: &mut Vec<Seg>) {
    let k = 0.55 * feel.contrast; let n = l.len(); if n < 2 { return; }
    let r = |i: usize| { let (a, b) = (l[i.saturating_sub(1)], l[(i + 1).min(n - 1)]); let h = (a[0] - b[0]).hypot(a[1] - b[1]).max(1e-3); let down = (b[1] - a[1]) / h; base * (1.0 + k * 0.42 * down) * if n > 3 && (i == 0 || i == n - 1) { 0.86 } else { 1.0 } };
    for i in 0..n - 1 { out.push(Seg { a: l[i], b: l[i + 1], r: [r(i), r(i + 1)], d: [0.92, 0.92] }); }
}

/// Dàn một dòng có công thức, ví dụ `$\\dfrac{x^2}{25}+\\dfrac{y^2}{9}=1$`, thành các đường bút. `z` là cỡ chữ (cao chữ hoa).
/// Gốc ở đầu dòng kẻ chữ, y hướng xuống. Trả về các đường, rồi bề rộng, phần cao trên và phần sâu dưới dòng kẻ.
pub fn cong_thuc(tex: &str, z: f32) -> (Vec<Line>, [f32; 3]) {
    let mut none = |_: &str| None; let mut c = Ctx { s: z, rng: Rng(7), img: &mut none, lost: 0 }; let mut o = Bx::default();
    for b in parse(tex).b { if let Bl::P { ins, .. } = b { o.next(c.inline(&ins, z), 0.0); } }
    (o.ink.into_iter().map(|i| i.l).collect(), [o.w, o.a, o.d])
}

/// Đặt đề đã dàn xuống dưới những gì đang có trên trang. Một bước hoàn tác.
pub fn append(b: &mut Board, r: &Report) -> Vec<Rect> {
    let used = b.strokes.iter().filter(|s| s.alive).map(|s| s.bbox.y1).fold(0.0, f32::max); let mut y = if used > 0.0 { row_end(used) + ROW } else { 0.0 }; let (mut op, mut out) = (Op::default(), vec![]);
    for p in &r.pages { let d = y - if y > 0.0 { TOP } else { 0.0 }; for s in &p.strokes { let v: Vec<Seg> = p.segs[s.first as usize..(s.first + s.count) as usize].iter().map(|g| Seg { a: [g.a[0], g.a[1] + d], b: [g.b[0], g.b[1] + d], ..*g }).collect(); let q = s.bbox; let i = b.put(s.color, s.kind, &v, if s.img == geo::NONE { None } else { Some((s.img, Rect { y0: q.y0 + d, y1: q.y1 + d, ..q })) }); op.on.push(i); out.push(b.strokes[i as usize].bbox); } y = b.bottom.max(y); }
    b.push_op(op); out
}
/// Đọc file chữ: UTF-8, hoặc UTF-16 có dấu đầu file.
pub fn decode(d: &[u8]) -> String {
    let wide = |f: fn([u8; 2]) -> u16| String::from_utf16_lossy(&d[2..].chunks_exact(2).map(|c| f([c[0], c[1]])).collect::<Vec<_>>()); if d.starts_with(&[0xFF, 0xFE]) { wide(u16::from_le_bytes) } else if d.starts_with(&[0xFE, 0xFF]) { wide(u16::from_be_bytes) } else { String::from_utf8_lossy(d).into_owned() }
}
/// Đoạn chữ dán vào có phải mã LaTeX hay chữ có nghĩa để chép lên bảng.
pub fn summary(d: &Doc, r: &Report) -> String {
    let mut t = format!("{} câu, {} trang", r.questions, r.pages.len()); if d.solutions > 0 { t += &format!(", ẩn {} lời giải", d.solutions); } if d.tikz > 0 { t += &format!(", {} hình TikZ chưa vẽ được", d.tikz); }
    if !d.unknown.is_empty() { let v: Vec<&str> = d.unknown.iter().take(4).map(|s| s.as_str()).collect(); t += &format!(". Lệnh không đọc được: {}{}", v.join(" "), if d.unknown.len() > 4 { "..." } else { "" }); } t
}

pub struct Report { pub pages: Vec<Board>, pub questions: usize, /// ký tự không có trong bộ chữ viết tay
    pub lost: usize }
/// Dàn cả đề thành các trang. `img` nạp một ảnh, trả về số thứ tự và kích thước.
pub fn write(doc: &Doc, st: &Style, img: ImgFn) -> Report {
    let z = st.size; let half = ROW / 2.0; let snap = |y: f32| (y / half - 0.02).ceil() * half; let pitch = snap(z * 1.42); let maxw = RIGHT - LEFT; let mut c = Ctx { s: z, rng: Rng(0x51ED27), img, lost: 0 };
    /// `side`: hình bên phải, bắt đầu ngang hàng nào; `clear`: những hàng phải xuống dưới hình
    #[derive(Default)]
    struct Part { rows: Vec<(f32, Row)>, q: bool, side: Vec<(usize, Bx)>, clear: Vec<usize> }
    let mut parts: Vec<Part> = vec![Part::default()]; let mut head: Vec<In> = vec![]; let mut n = 0;
    // chữ thường cách đều nhau; chỉ hàng có phân số, căn, bảng mới giãn thêm
    let lead = |pd: f32, a: f32| if pd > z * 0.62 || a > z * 1.32 { pitch.max(pd + a + z * 0.16) } else { pitch };
    let glue = |mut h: Vec<In>, v: &[In]| { if !h.is_empty() && !v.is_empty() { h.push(In::Sp); } h.extend_from_slice(v); h };
    // đường kẻ chữ của từng hàng tính từ đỉnh câu, đỉnh từng hình bên phải, chiều cao cả câu
    let bases = |p: &Part| -> (Vec<f32>, Vec<f32>, f32) { let (mut v, mut tops, mut base, mut pd, mut low) = (vec![], vec![], 0.0f32, 0.0f32, 0.0f32); for (k, (_, r)) in p.rows.iter().enumerate() { base = if k == 0 { snap(r.a.max(z)) } else { base + snap(lead(pd, r.a)) }; if p.clear.contains(&k) && low > 0.0 { base = base.max(snap(low + z * 0.3 + r.a)); } pd = r.d; v.push(base); for (_, b) in p.side.iter().filter(|s| s.0 == k) { let t = if k == 0 { 0.0 } else { (base - r.a.max(z)).max(low) }; tops.push(t); low = t + b.a + b.d; } }
        let end = if p.rows.is_empty() { 0.0 } else { base + pd.max(z * 0.3) }; for (_, b) in p.side.iter().filter(|s| s.0 >= p.rows.len()) { let t = end.max(low) + z * 0.3; tops.push(t); low = t + b.a + b.d; } (v, tops, end.max(low)) };
    let mut late: Option<Bx> = None;
    for b in &doc.b {
        // chữ đứng bên trái hình cho tới khi thấp hơn chân hình
        let mut avail = maxw; if let Some(p) = parts.last_mut() { if let Some(w) = p.side.last().map(|s| s.1.w) { let (v, t, _) = bases(p); let low = t.last().unwrap() + { let b = &p.side.last().unwrap().1; b.a + b.d }; let end = v.last().map_or(0.0, |b| b + p.rows.last().unwrap().1.d); if p.rows.len() == p.side.last().unwrap().0 || low - end > pitch * 0.9 { avail = maxw - w - z * 0.6; } else if !p.clear.iter().any(|k| *k > p.side.last().unwrap().0) { p.clear.push(p.rows.len()); } } }
        match b {
        Bl::Side(v) => { let mut b = c.inline(v, z); let most = maxw * 0.46; if b.w > most { b.scale((most / b.w).max(0.72)); } if b.w > most * 1.02 { late = Some(b); } else { let p = parts.last_mut().unwrap(); if !p.side.is_empty() { p.clear.push(p.rows.len()); } p.side.push((p.rows.len(), b)); } }
        Bl::EndSide => if let Some(b) = late.take() { let p = parts.last_mut().unwrap(); let x = LEFT + (maxw - b.w) / 2.0; p.rows.push((x, Row { w: b.w, a: b.a, d: b.d, own: true, v: vec![(0.0, b)] })); },
        Bl::Title(v) => { if !head.is_empty() { let e = c.els(&std::mem::take(&mut head), z); let p = parts.last_mut().unwrap(); p.rows.extend(rows_of(e, avail, 0.0).into_iter().map(|r| (LEFT, r))); } if parts.last().unwrap().q { parts.push(Part::default()); } let mut v = v.clone(); for w in &mut v { if let In::Word(_, s) = w { s.bold = true; } } let e = c.els(&v, z * 1.1); let p = parts.last_mut().unwrap(); if !p.side.is_empty() { p.clear.push(p.rows.len()); } for r in rows_of(e, maxw, 0.0) { p.rows.push((LEFT + (maxw - r.w) / 2.0, r)); } }
        Bl::Q(v) => { if !head.is_empty() { let e = c.els(&std::mem::take(&mut head), z); parts.last_mut().unwrap().rows.extend(rows_of(e, avail, 0.0).into_iter().map(|r| (LEFT, r))); } parts.push(Part { q: true, ..Default::default() }); n += 1; head = v.clone(); }
        Bl::P { lead, ins, center, indent } => { let x0 = LEFT + *indent as f32 * z * 1.1;
            // nhãn câu đứng cùng dòng với lời đề, trừ khi lời đề mở đầu bằng thứ phải đứng riêng
            let p = parts.last_mut().unwrap(); if *center && !head.is_empty() { let e = c.els(&std::mem::take(&mut head), z); p.rows.extend(rows_of(e, avail, 0.0).into_iter().map(|r| (LEFT, r))); }
            let hang = if lead.is_empty() { 0.0 } else { c.inline(lead, z).w + z * 0.3 }; let v = glue(glue(std::mem::take(&mut head), lead), ins); let w = avail - (x0 - LEFT); let e = c.els(&v, z); for r in rows_of(e, w, hang) { let x = if *center || r.own && r.v.len() == 1 { x0 + (w - r.w) / 2.0 } else { x0 }; p.rows.push((x, r)); } }
        Bl::Ch { opts, tf, cols } => {
            let p = parts.last_mut().unwrap(); if !head.is_empty() { let e = c.els(&std::mem::take(&mut head), z); p.rows.extend(rows_of(e, avail, 0.0).into_iter().map(|r| (LEFT, r))); }
            let own = *cols >= 100; let v: Vec<Vec<In>> = opts.iter().enumerate().map(|(k, o)| if own { o.clone() } else { let l = if *tf { format!("{})", alph(k as i32 + 1)) } else { format!("{}.", alph(k as i32 + 1).to_ascii_uppercase()) }; glue(vec![In::Word(l, Sty { hi: true, ..Default::default() })], o) }).collect();
            let wide = v.iter().map(|o| c.inline(o, z).w).fold(0.0, f32::max) + z * 0.7; let ind = z * 0.6; let w = avail - ind; let m = if own { cols - 100 } else if *tf { 1 } else if *cols > 0 { *cols } else { v.len().clamp(1, 4) }; let mut k = m.max(1); while k > 1 && wide > w / k as f32 { k = if k == 3 && v.len() == 3 { 1 } else { k.div_ceil(2).min(k - 1) }; }
            for g in v.chunks(k) { let cw = w / k as f32; let mut line = Row { v: vec![], w: avail, a: 0.0, d: 0.0, own: false }; for (j, o) in g.iter().enumerate() { let e = c.els(o, z); let b = stack(rows_of(e, cw - z * 0.4, z * 0.8), pitch, false, 0.0); line.a = line.a.max(b.a); line.d = line.d.max(b.d); line.v.push((ind + cw * j as f32, b)); } p.rows.push((LEFT, line)); }
        }
    } }
    if !head.is_empty() { let e = c.els(&head, z); parts.last_mut().unwrap().rows.extend(rows_of(e, maxw, 0.0).into_iter().map(|r| (LEFT, r))); }
    // xếp vào trang: dòng kẻ chữ luôn rơi vào lưới, câu không bị cắt đôi
    let mut pages = vec![Board::default()]; let mut y = TOP; let lone = parts.len();
    let mut keep: Option<usize> = None; // đề mục đi cùng câu ngay sau nó
    let size: Vec<f32> = parts.iter().map(|p| if p.rows.is_empty() && p.side.is_empty() { 0.0 } else { snap(bases(p).2 + z * 0.2) }).collect();
    for (i, p) in parts.into_iter().enumerate() {
        if p.rows.is_empty() && p.side.is_empty() && !p.q { continue; } let blank = if p.q { st.blank as f32 * ROW } else { 0.0 }; let mut need = size[i] + blank; if !p.q && i + 1 < lone { need += size[i + 1] + st.blank as f32 * ROW; }
        if y > TOP && y + need > PAGE_H0 - ROW && keep != Some(i) { pages.push(Board::default()); y = TOP; } keep = if p.q { None } else { Some(i + 1) };
        let b = pages.last_mut().unwrap(); let y0 = y; let mut on = vec![]; let (at, tops, _) = bases(&p); let mut rows: Vec<(f32, f32, Row)> = p.rows.into_iter().zip(at).map(|((x, r), b)| (x, b, r)).collect(); for ((_, b), t) in p.side.into_iter().zip(tops) { rows.push((RIGHT - b.w, t + b.a, Row { w: b.w, a: b.a, d: b.d, own: true, v: vec![(0.0, b)] })); }
        for (x0, base, r) in rows {
            let base = y0 + base;
            for (x, bx) in r.v { for (im, r) in &bx.img { on.push(b.put(0, IMAGE, &[], Some((*im, Rect { x0: r.x0 + x0 + x, y0: r.y0 + base, x1: r.x1 + x0 + x, y1: r.y1 + base })))); }
                // mỗi chữ, mỗi cụm công thức là một vật để tẩy và dời cho gọn
                for hi in [true, false] { let mut v = vec![]; for i in bx.ink.iter().filter(|i| i.hi == hi) { let l: Line = i.l.iter().map(|p| [p[0] + x0 + x, p[1] + base]).collect(); ink(&l, st.base * if i.bold { 1.35 } else { 1.0 }, st.feel, &mut v); } if !v.is_empty() { on.push(b.put(if hi { st.accent } else { st.color }, st.feel.kind, &v, None)); } } }
        }
        y = y0 + size[i]; if p.q { let low = on.iter().map(|i| b.strokes[*i as usize].bbox.y1).fold(y0 + 1.0, f32::max); let y1 = row_end(low) + blank; on.push(put_mark(b, y0, y1)); y = y1; }
    }
    for b in &mut pages { settle(b); } Report { pages, questions: n, lost: c.lost + (c.s * 0.0) as usize }
}

// ---- thêm và bớt dòng ----
fn put_mark(b: &mut Board, y0: f32, y1: f32) -> u32 { b.put(0, SOLID, &[Seg { a: [MARK_X, y0], b: [MARK_X, y1.max(y0 + 1.0)], r: [0.0; 2], d: [0.0; 2] }], None) }
pub fn is_mark(b: &Board, id: u32) -> bool { b.strokes[id as usize].bbox.x1 < MARK_X / 2.0 }
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Part { pub id: u32, pub y0: f32, pub y1: f32, /// đáy của nét cuối cùng trong câu
    pub ink: f32 }
impl Part { pub fn blank(&self) -> i32 { ((self.y1 - row_end(self.ink)) / ROW + 0.01).floor().max(0.0) as i32 } }
/// Dòng kẻ ngay dưới nét cuối; đuôi chữ thò xuống một chút không tính là chiếm thêm dòng.
fn row_end(ink: f32) -> f32 { ((ink - 8.0) / ROW).ceil() * ROW }
/// Các câu trên trang, từ trên xuống.
pub fn parts(b: &Board) -> Vec<Part> {
    let mut v: Vec<Part> = b.strokes.iter().enumerate().filter(|(i, s)| s.alive && is_mark(b, *i as u32)).map(|(i, s)| { let g = &b.segs[s.first as usize]; Part { id: i as u32, y0: g.a[1], y1: g.b[1], ink: g.a[1] } }).collect(); if v.is_empty() { return v; }
    v.sort_by(|a, b| a.y0.total_cmp(&b.y0));
    for (i, s) in b.strokes.iter().enumerate() { if !s.alive || s.kind == NEN || is_mark(b, i as u32) { continue; } let c = (s.bbox.y0 + s.bbox.y1) / 2.0; let k = v.partition_point(|p| p.y0 <= c); if k > 0 && c < v[k - 1].y1 { v[k - 1].ink = v[k - 1].ink.max(s.bbox.y1); } } v
}
/// Dời mọi thứ từ `y` trở xuống một đoạn `dy`; câu nào chứa `y` thì phần trống của nó dài hoặc ngắn theo. Một bước hoàn tác.
pub fn shift(b: &mut Board, y: f32, dy: f32) -> Vec<Rect> {
    if dy == 0.0 { return vec![]; } let mut ids = vec![]; let mut grow = vec![];
    for i in 0..b.strokes.len() as u32 { let s = &b.strokes[i as usize]; if !s.alive { continue; } if is_mark(b, i) { let g = b.segs[s.first as usize]; if g.a[1] > y { ids.push(i); } else if g.b[1] > y { grow.push((i, g.a[1], g.b[1] + dy)); } } else if s.kind != NEN && (s.bbox.y0 + s.bbox.y1) / 2.0 > y { ids.push(i); } }
    let r = b.transform(&ids, Xf { k: 1.0, d: [0.0, dy] }, false, None).1; if !grow.is_empty() { let mut op = Op::default(); for (i, y0, y1) in grow { b.hide(i); op.off.push(i); op.on.push(put_mark(b, y0, y1.max(y0 + ROW))); } b.push_op(op); if !ids.is_empty() { b.merge_last(); } } settle(b); r
}
/// Thêm (hoặc bớt, khi `n` âm) dòng trống của một câu. Không bao giờ lấn vào chỗ đã viết.
pub fn add_rows(b: &mut Board, p: Part, n: i32) -> Vec<Rect> { let n = n.max(-p.blank()); if n == 0 { vec![] } else { shift(b, p.y1 - 1.0, n as f32 * ROW) } }
/// Đặt mọi câu trên trang về đúng `f(số dòng trống hiện có)`. Gộp thành một bước hoàn tác.
pub fn set_rows(b: &mut Board, f: impl Fn(i32) -> i32) -> Vec<Rect> {
    let mut r = vec![]; let mut first = true; for p in parts(b).into_iter().rev() { let n = f(p.blank()).max(0) - p.blank(); let q = add_rows(b, p, n); if n != 0 { if !first { b.merge_last(); } first = false; } r.extend(q); } r
}
/// Tính lại đáy trang theo những gì còn trên bảng.
pub fn settle(b: &mut Board) { b.bottom = b.strokes.iter().filter(|s| s.alive).map(|s| s.bbox.y1).fold(0.0, f32::max); }
/// Đánh dấu một câu mới tại chỗ đang viết, cho bài không nhập từ file .tex.
pub fn add_mark(b: &mut Board, y0: f32, y1: f32) { let i = put_mark(b, y0, y1); b.push_op(Op { on: vec![i], ..Default::default() }); }

#[cfg(test)]
mod tests {
    use super::*;
    const F: Feel = Feel { contrast: 0.6, direction: false, kind: 0 };
    fn page(src: &str, blank: u32) -> Report { write(&parse(src), &Style::of((WHITE, 2.2, F), 54.0, blank), &mut |f| if f == "co.png" { Some((0, 400.0, 300.0)) } else { None }) }
    fn look(b: &Board) -> Vec<(i32, i32)> { let mut v: Vec<_> = b.strokes.iter().filter(|s| s.alive).map(|s| (s.bbox.y0.round() as i32, s.bbox.y1.round() as i32)).collect(); v.sort(); v }
    #[test] fn sample_exam_is_fully_understood() {
        let d = parse(include_str!("../de-mau.tex")); assert!(d.unknown.is_empty(), "{:?}", d.unknown); assert_eq!(d.b.iter().filter(|b| matches!(b, Bl::Q(_))).count(), 10); let r = page(include_str!("../de-mau.tex"), 4); assert_eq!((r.questions, r.lost), (10, 0));
        for b in &r.pages { for (i, s) in b.strokes.iter().enumerate() { if !is_mark(b, i as u32) { assert!(s.bbox.x0 > 100.0 && s.bbox.x1 < PAGE_W - 100.0 && s.bbox.y0 > 0.0 && s.bbox.y1 < page_height(b.bottom), "{:?}", s.bbox); } } }
    }
    #[test] fn blank_rows_grow_shrink_and_undo() {
        let mut b = page("\\begin{document}Câu 1. Một.\n\nCâu 2. Hai.\n\nCâu 3. Ba.\\end{document}", 5).pages.remove(0); let p = parts(&b); assert_eq!(p.len(), 3); assert!(p.iter().all(|p| p.blank() == 5), "{p:?}"); let a = look(&b);
        let r = add_rows(&mut b, p[0], 3); assert!(!r.is_empty()); let q = parts(&b); assert_eq!(q[0].blank(), 8); assert_eq!((q[1].y0 - p[1].y0, q[2].y0 - p[2].y0), (165.0, 165.0)); assert_eq!(q[0].y0, p[0].y0); b.undo(); assert_eq!(look(&b), a);
        // đã viết lời giải thì chỉ bỏ được phần thừa bên dưới
        let y = p[1].ink + 100.0; b.add(0, 0, &[Seg { a: [300.0, y], b: [500.0, y], r: [2.0; 2], d: [1.0; 2] }]); let q = parts(&b); assert!(q[1].ink > y && q[1].blank() < 5); let n = b.alive;
        set_rows(&mut b, |k| k.min(1)); let q = parts(&b); assert!(q.iter().all(|p| p.blank() == 1), "{q:?}"); assert!(q[1].ink > q[1].y0 && q[1].y1 > q[1].ink && q[2].y0 >= q[1].y1 - 1.0); assert_eq!(b.alive, n); b.undo(); assert_eq!(parts(&b).iter().map(|p| p.blank()).collect::<Vec<_>>()[0], 5); b.redo(); assert_eq!(parts(&b)[2].blank(), 1);
        let p = parts(&b)[0]; assert!(add_rows(&mut b, p, -9).len() > 0); let p = parts(&b)[0]; assert_eq!(p.blank(), 0); assert!(add_rows(&mut b, p, -1).is_empty());
    }
    #[test] fn blank_rows_survive_saving() {
        let mut l = crate::store::Lesson::default(); l.pages[0].1 = page("Câu 1. A.\n\nCâu 2. B.", 6).pages.remove(0); let p = parts(&l.pages[0].1); let (m, _, _) = crate::store::Lesson::parse(&l.full()).unwrap(); let q = parts(&m.pages[0].1); assert_eq!(p.iter().map(|p| (p.y0, p.y1, p.blank())).collect::<Vec<_>>(), q.iter().map(|p| (p.y0, p.y1, p.blank())).collect::<Vec<_>>());
    }
    #[test] fn figures_move_with_the_question() {
        let mut b = page("Câu 1. A \\includegraphics{co.png} \\includegraphics{mat.png}\n\nCâu 2. B \\includegraphics{co.png}", 3).pages.remove(0); let im = |b: &Board| b.strokes.iter().filter(|s| s.alive && s.img != geo::NONE).map(|s| s.bbox.y0).collect::<Vec<_>>(); let a = im(&b); assert_eq!(a.len(), 2); let p = parts(&b)[0]; add_rows(&mut b, p, 2); let c = im(&b); assert_eq!((c[0] - a[0], c[1] - a[1]), (0.0, 110.0));
    }
    #[test] fn odd_input_never_panics() {
        let s = format!("{}{}", r"\begin{ex}\immini{Cho \chemfig{CH_3-C(=[1]O)-[7]O?-[:30]*6(-=-(-OH)=-=)} và \chemfig{?A<[7]H}\haicot{1}{2}{3}{4}}{\begin{circuitikz}\draw (0,0) to[battery1,l=$E$,-*] (0,3) to[R=$R$,i=$I$] (3,3) node[ground]{} to[lamp] (0,0);\end{circuitikz}}\begin{tabular}{|c|c|c|}\hline\multirow{2}{*}{a}&\multicolumn{2}{c|}{b}\\\cline{2-3}&1&2\\\hline\end{tabular}\pu{2 mol L-1}\end{ex}", include_str!("../de-mau.tex")); let c: Vec<char> = s.chars().collect(); let mut r = Rng(9);
        for k in 0..150 { let a = (r.f() * c.len() as f32) as usize; let n = (r.f() * 900.0) as usize; let mut t: Vec<char> = c[a..(a + n).min(c.len())].to_vec(); for _ in 0..6 { if t.is_empty() { break; } let i = (r.f() * t.len() as f32) as usize % t.len(); match k % 3 { 0 => { t.remove(i); } 1 => t[i] = ['{', '}', '$', '\\', '&', '[', ']', '%', '^'][(r.f() * 9.0) as usize % 9], _ => t.insert(i, '\\') } } let t: String = t.into_iter().collect(); page(&t, 2); }
        for t in ["", "\\", "$", "{", "}", "\\begin{ex}", "\\choice", "\\frac", "$\\left($", "\\newcommand{\\a}{\\a}\\a", "\\newcommand{\\a}{\\b x}\\newcommand{\\b}{\\a y}\\a", "$x^{y^{z^{w}}}_$", "\\begin{tabular}", "\\tkzTabInit", "\\begin{tikzpicture}\\tkzTabInit{}{}\\end{tikzpicture}", "\\ce{", "😀"] { page(t, 1); }
        page(&"{".repeat(5000), 1); page(&"\\sqrt{".repeat(3000), 1); page(&format!("${}$", "\\frac{a}{".repeat(300)), 1);
    }
}
