//! Bộ vẽ hình mẫu Lý Hóa: đọc một chuỗi lệnh ngắn rồi dựng thành nét phấn bằng đúng cây bút đang chọn.
//! Các hình nằm ở `mau.rs`. Toạ độ tính bằng đơn vị bảng, trục y hướng xuống, góc tính theo chiều kim đồng hồ.
//!
//! Lệnh cách nhau bằng dấu `;`. Thêm `~` phía trước để nét mảnh, `-` để nét đứt, `!` để nét đậm.
//! `P x y ..` gấp khúc, `Z` khép kín, `R r x y ..` gấp khúc bo góc, `S x y ..` cong trơn, `C cx cy r [a0 a1]` cung tròn,
//! `E cx cy rx ry [a0 a1]` elip, `D w x y ..` ống dẫn hai mép, `L y r x y ..` chất lỏng dưới mức y trong một lòng bình,
//! `O y cx cy r` chất lỏng trong bầu tròn, `N x y ..` khối đặc gạch chéo, `H x0 y0 x1 y1 [d]` mặt có gạch,
//! `A x0 y0 x1 y1` mũi tên ở đầu, `M` mũi tên ở giữa, `V` chỉ đầu mũi tên, `G x0 y0 x1 y1 n w` lò xo, `B x y [r]` chấm, `F x y k` ngọn lửa,
//! `T x y h chữ` chữ canh giữa (`_` mở chỉ số dưới), `U tên x y k góc [-1]` chèn hình khác (số cuối -1 là lật ngang).
use crate::{geo::{Geo, Pen, P}, Feel, Rect, Seg};

/// Cách đặt hình lên bảng.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Dat {
    /// chạm để đặt cỡ chuẩn, kéo để chọn cỡ
    Khung,
    /// kéo từ đầu này sang đầu kia: thân giữ cỡ, hai đầu nối dài; số là nửa bề rộng thân
    Truc(f32),
    /// như `Truc` nhưng cả hình co giãn theo độ dài kéo, dùng `W` thay cho nửa độ dài
    Gian,
}
#[derive(Clone, Copy)]
pub enum Ve { S(&'static str), F(fn() -> String) }
pub struct Mau { pub khoa: &'static str, pub ten: &'static str, pub nhom: u8, pub dat: Dat, pub ve: Ve }
impl Mau { pub fn lenh(&self) -> String { match self.ve { Ve::S(s) => s.to_string(), Ve::F(f) => f() } } }

/// Phép đặt: lật, phóng, xoay rồi dời.
#[derive(Clone, Copy, Debug)]
pub struct Tf { pub k: f32, pub rot: f32, pub flip: bool, pub d: P }
impl Tf {
    pub const ID: Tf = Tf { k: 1.0, rot: 0.0, flip: false, d: [0.0; 2] };
    pub fn at(&self, p: P) -> P { let x = if self.flip { -p[0] } else { p[0] } * self.k; let y = p[1] * self.k; let (s, c) = self.rot.sin_cos(); [x * c - y * s + self.d[0], x * s + y * c + self.d[1]] }
}

fn add(a: P, b: P, k: f32) -> P { [a[0] + b[0] * k, a[1] + b[1] * k] }
fn sub(a: P, b: P) -> P { [a[0] - b[0], a[1] - b[1]] }
fn len(a: P) -> f32 { a[0].hypot(a[1]) }
fn unit(a: P) -> P { let l = len(a).max(1e-6); [a[0] / l, a[1] / l] }

/// Bo tròn góc của đường gấp khúc.
pub fn bo(v: &[P], r: f32) -> Vec<P> {
    if v.len() < 3 { return v.to_vec(); } let mut o = vec![v[0]];
    for i in 1..v.len() - 1 {
        let (a, b) = (sub(v[i - 1], v[i]), sub(v[i + 1], v[i])); let (la, lb) = (len(a), len(b)); let (a, b) = (unit(a), unit(b));
        let turn = std::f32::consts::PI - (a[0] * b[0] + a[1] * b[1]).clamp(-1.0, 1.0).acos(); if turn < 0.05 || la < 1e-3 || lb < 1e-3 { o.push(v[i]); continue; }
        let h = (turn / 2.0).tan(); let t = (r * h).min(la / 2.0).min(lb / 2.0); let rr = t / h; let (p, q) = (add(v[i], a, t), add(v[i], b, t)); let c = add(v[i], unit(add(a, b, 1.0)), (t * t + rr * rr).sqrt());
        let a0 = (p[1] - c[1]).atan2(p[0] - c[0]); let mut d = (q[1] - c[1]).atan2(q[0] - c[0]) - a0; let pi = std::f32::consts::PI; if d > pi { d -= 2.0 * pi; } if d < -pi { d += 2.0 * pi; }
        let n = ((d.abs() * rr / 3.0).ceil() as i32).clamp(3, 40); for k in 0..=n { let t = a0 + d * k as f32 / n as f32; o.push([c[0] + rr * t.cos(), c[1] + rr * t.sin()]); }
    }
    o.push(v[v.len() - 1]); o
}
/// Đường cong trơn đi qua mọi điểm.
fn tron(v: &[P]) -> Vec<P> {
    if v.len() < 3 { return v.to_vec(); } let n = v.len(); let closed = len(sub(v[0], v[n - 1])) < 0.01; let mut o = vec![v[0]];
    let g = |i: i32| -> P { if i < 0 { if closed { v[n - 2] } else { v[0] } } else if i as usize >= n { if closed { v[1] } else { v[n - 1] } } else { v[i as usize] } };
    for i in 0..n as i32 - 1 { let (a, b, c, d) = (g(i - 1), g(i), g(i + 1), g(i + 2)); let m = ((len(sub(c, b)) / 4.0).ceil() as i32).clamp(3, 30);
        for k in 1..=m { let t = k as f32 / m as f32; let f = |x: usize| 0.5 * (2.0 * b[x] + (c[x] - a[x]) * t + (2.0 * a[x] - 5.0 * b[x] + 4.0 * c[x] - d[x]) * t * t + (3.0 * b[x] - a[x] - 3.0 * c[x] + d[x]) * t * t * t); o.push([f(0), f(1)]); } }
    o
}
pub fn cung(cx: f32, cy: f32, rx: f32, ry: f32, a0: f32, a1: f32) -> Vec<P> {
    let n = (((a1 - a0).to_radians().abs() * rx.max(ry) / 4.0).ceil() as i32).clamp(6, 160); (0..=n).map(|i| { let t = (a0 + (a1 - a0) * i as f32 / n as f32).to_radians(); [cx + rx * t.cos(), cy + ry * t.sin()] }).collect()
}
/// Các khoảng nằm trong đa giác trên đường ngang `y`.
fn quet(poly: &[P], y: f32) -> Vec<[f32; 2]> {
    let mut x = vec![]; let n = poly.len(); for i in 0..n { let (a, b) = (poly[i], poly[(i + 1) % n]); if (a[1] > y) != (b[1] > y) { x.push(a[0] + (y - a[1]) / (b[1] - a[1]) * (b[0] - a[0])); } }
    x.sort_by(|a, b| a.total_cmp(b)); x.chunks_exact(2).map(|c| [c[0], c[1]]).collect()
}

/// Nơi gom nét. `pen` là bút của người dùng, `fine` là hệ số nét mảnh.
pub struct But { pub pen: Pen, pub out: Vec<Seg>, pub long: bool }
impl But {
    pub fn new(pen: Pen, long: bool) -> Self { But { pen, out: vec![], long } }
    /// Vẽ một đường; gặp góc gắt thì tách nét để góc sắc như kẻ thước.
    pub fn net(&mut self, v: &[P], w: f32, style: u8) {
        let pen = Pen { base: (self.pen.base * w).max(0.9), ..self.pen }; let mut run: Vec<P> = vec![]; if style > 0 { Geo::path(pen, v, style, &mut self.out); return; }
        for (i, p) in v.iter().enumerate() {
            if run.last().is_some_and(|l| len(sub(*l, *p)) < 0.02) { continue; } run.push(*p); if i + 1 == v.len() || run.len() < 2 { continue; }
            let (a, b) = (unit(sub(run[run.len() - 1], run[run.len() - 2])), unit(sub(v[i + 1], *p))); if a[0] * b[0] + a[1] * b[1] < 0.86 && len(sub(v[i + 1], *p)) > 0.02 { Geo::path(pen, &run, 0, &mut self.out); run = vec![*p]; }
        }
        if run.len() > 1 { Geo::path(pen, &run, 0, &mut self.out); }
    }
    pub fn cham(&mut self, p: P, r: f32) { self.out.push(Seg { a: p, b: p, r: [r, r], d: [1.0, 1.0] }); }
    fn mui(&mut self, a: P, b: P, w: f32, k: f32) { let u = unit(sub(a, b)); for s in [0.42f32, -0.42] { let (y, x) = s.sin_cos(); self.net(&[b, add(b, [u[0] * x - u[1] * y, u[0] * y + u[1] * x], k)], w, 0); } }
    /// Chất lỏng: mặt thoáng liền, bên dưới là các vạch ngắn so le.
    fn nuoc(&mut self, poly: &[P], y: f32, k: f32) {
        if !self.long { return; } let bot = poly.iter().map(|p| p[1]).fold(f32::MIN, f32::max); let gap = 15.0 * k; for s in quet(poly, y) { if s[1] - s[0] > 2.0 { self.net(&[[s[0], y], [s[1], y]], 0.7, 0); } }
        let (dash, sp) = (17.0 * k, 15.0 * k); let mut row = 1; loop { let q = y + gap * row as f32; if q > bot - 4.0 * k { break; }
            for s in quet(poly, q) { let (a, b) = (s[0] + 7.0 * k, s[1] - 7.0 * k); if b - a < 6.0 * k { continue; } let per = dash + sp; let mut x = (a / per).floor() * per + if row % 2 == 0 { per * 0.5 } else { 0.0 }; while x < b { let (u, v) = (x.max(a), (x + dash).min(b)); if v - u > 5.0 * k { self.net(&[[u, q], [v, q]], 0.45, 0); } x += per; } }
            row += 1; if row > 60 { break; } }
    }
    fn gach(&mut self, poly: &[P], gap: f32) {
        // gạch chéo 45°: xoay đa giác rồi quét ngang
        let c = std::f32::consts::FRAC_1_SQRT_2; let r: Vec<P> = poly.iter().map(|p| [(p[0] - p[1]) * c, (p[0] + p[1]) * c]).collect(); let (lo, hi) = r.iter().fold((f32::MAX, f32::MIN), |a, p| (a.0.min(p[1]), a.1.max(p[1]))); let mut y = lo + gap * 0.5; let mut n = 0;
        while y < hi && n < 400 { for s in quet(&r, y) { if s[1] - s[0] > 1.5 { let f = |x: f32| [(x + y) * c, (y - x) * c]; self.net(&[f(s[0]), f(s[1])], 0.45, 0); } } y += gap; n += 1; }
    }
    /// Chữ canh giữa tại `p`, cao `h`.
    pub fn chu(&mut self, p: P, h: f32, t: &str, w: f32) { let w = w.min(h * 0.075 / self.pen.base); let (v, wd) = chu_net(t, h); for l in v { let l: Vec<P> = l.iter().map(|q| [q[0] + p[0] - wd / 2.0, q[1] + p[1] - h / 2.0]).collect(); self.chu_1(&l, w); } }
    pub fn chu_1(&mut self, l: &[P], w: f32) { if l.len() == 1 { let r = self.pen.base * w * 1.2; self.cham(l[0], r); } else { self.net(l, w, 0); } }
    pub fn lenh(&mut self, s: &str, tf: Tf, nua: f32, sau: u8) -> Result<(), String> {
        for cmd in s.split(';') {
            let mut c = cmd.trim(); if c.is_empty() { continue; } let (mut w, mut style) = (1.0, 0);
            loop { match c.as_bytes()[0] { b'~' => w = 0.55, b'-' => { style = 1; w = 0.7; } b'!' => w = 1.9, _ => break } c = &c[1..]; if c.is_empty() { return Err(cmd.into()); } }
            let mut it = c.split_whitespace(); let op = it.next().ok_or(cmd)?; let rest: Vec<&str> = it.collect();
            // W là nửa độ dài kéo, chỉ có nghĩa với hình co giãn
            let num = |t: &str| -> Result<f32, String> { if let Some(r) = t.strip_prefix("-W") { let e: f32 = if r.is_empty() { 0.0 } else { r.parse().map_err(|_| cmd.to_string())? }; return Ok(-nua + e); } if let Some(r) = t.strip_prefix('W') { let e: f32 = if r.is_empty() { 0.0 } else { r.parse().map_err(|_| cmd.to_string())? }; return Ok(nua + e); } t.parse().map_err(|_| cmd.to_string()) };
            if op == "T" { if rest.len() < 4 { return Err(cmd.into()); } let p = tf.at([num(rest[0])?, num(rest[1])?]); let h = num(rest[2])? * tf.k * 1.12; self.chu(p, h, &rest[3..].join(" "), if w == 1.0 { 0.75 } else { w }); continue; }
            if op == "U" {
                if rest.len() < 5 || sau > 4 { return Err(cmd.into()); } let m = crate::mau::tim(rest[0]).ok_or_else(|| cmd.to_string())?; let (d, k, r) = (tf.at([num(rest[1])?, num(rest[2])?]), num(rest[3])?, num(rest[4])?.to_radians()); let fl = rest.len() > 5;
                let t = Tf { k: tf.k * k, rot: tf.rot + if tf.flip { -r } else { r }, flip: tf.flip != fl, d }; self.lenh(&m.lenh(), t, nua, sau + 1)?; continue;
            }
            let n: Vec<f32> = rest.iter().map(|t| num(t)).collect::<Result<_, _>>()?; let k = tf.k; let need = |m: usize| if n.len() >= m { Ok(()) } else { Err(cmd.to_string()) }; let pts = |a: usize| -> Vec<P> { n[a..].chunks_exact(2).map(|c| [c[0], c[1]]).collect() }; let go = |v: Vec<P>| -> Vec<P> { v.into_iter().map(|p| tf.at(p)).collect() };
            match op {
                "P" => { need(4)?; let v = go(pts(0)); self.net(&v, w, style); }
                "Z" => { need(6)?; let mut v = pts(0); v.push(v[0]); let v = go(v); self.net(&v, w, style); }
                "R" => { need(5)?; let v = go(bo(&pts(1), n[0])); self.net(&v, w, style); }
                "S" => { need(4)?; let v = go(tron(&pts(0))); self.net(&v, w, style); }
                "C" => { need(3)?; let (a, b) = if n.len() >= 5 { (n[3], n[4]) } else { (-90.0, 270.0) }; let v = go(cung(n[0], n[1], n[2], n[2], a, b)); self.net(&v, w, style); }
                "E" => { need(4)?; let (a, b) = if n.len() >= 6 { (n[4], n[5]) } else { (-90.0, 270.0) }; let v = go(cung(n[0], n[1], n[2], n[3], a, b)); self.net(&v, w, style); }
                "D" => { need(5)?; let h = n[0] / 2.0; let v = bo(&pts(1), h * 2.4); let m = v.len(); for s in [h, -h] { let mut o = vec![]; for i in 0..m { let d = if i == 0 { sub(v[1], v[0]) } else if i == m - 1 { sub(v[i], v[i - 1]) } else { add(unit(sub(v[i], v[i - 1])), unit(sub(v[i + 1], v[i])), 1.0) }; let u = unit(d); o.push([v[i][0] - u[1] * s, v[i][1] + u[0] * s]); } let o = go(o); self.net(&o, w * 0.8, 0); } }
                "L" => { need(8)?; let raw = pts(2); let mid = raw.iter().map(|p| p[0]).sum::<f32>() / raw.len() as f32; let lv = tf.at([mid, n[0]])[1]; let v = go(bo(&raw, n[1])); self.nuoc(&v, lv, k); }
                "O" => { need(4)?; let lv = tf.at([n[1], n[2]])[1] + (n[0] - n[2]) * k; let v = go(cung(n[1], n[2], n[3], n[3], 0.0, 360.0)); self.nuoc(&v, lv, k); }
                "N" => { need(6)?; let mut v = go(pts(0)); self.gach(&v, 9.0 * k); v.push(v[0]); self.net(&v, w * 0.8, 0); }
                "H" => { need(4)?; let (a, b) = ([n[0], n[1]], [n[2], n[3]]); let l = len(sub(b, a)); let u = unit(sub(b, a)); let s = n.get(4).copied().unwrap_or(1.0); let v = go(vec![a, b]); self.net(&v, w, 0); let m = (l / 14.0).floor().max(1.0) as i32; for i in 0..m { let q = add(a, u, (i as f32 + 0.75) * l / m as f32); let e = [q[0] - u[0] * 10.0 - u[1] * 11.0 * s, q[1] - u[1] * 10.0 + u[0] * 11.0 * s]; let v = go(vec![q, e]); self.net(&v, 0.5, 0); } }
                "V" => { need(4)?; let v = go(vec![[n[0], n[1]], [n[2], n[3]]]); self.mui(v[0], v[1], w, 11.0 * k + self.pen.base * 1.2); }
                "A" | "M" => { need(4)?; let v = go(vec![[n[0], n[1]], [n[2], n[3]]]); self.net(&v, w, style); let q = if op == "A" { v[1] } else { add(v[0], sub(v[1], v[0]), 0.56) }; self.mui(v[0], q, w, (13.0 * k + self.pen.base * 1.5).min(len(sub(v[1], v[0])) * 0.45)); }
                "G" => { need(6)?; let (a, b) = ([n[0], n[1]], [n[2], n[3]]); let u = unit(sub(b, a)); let l = len(sub(b, a)); let m = n[4].max(2.0) as i32; let e = 8.0f32.min(l * 0.08); let q = |t: f32, s: f32| [a[0] + u[0] * t - u[1] * s, a[1] + u[1] * t + u[0] * s]; let mut v = vec![a, q(e, 0.0)]; for i in 0..m { let st = (l - 2.0 * e) / m as f32; let t = e + st * i as f32; v.push(q(t + st * 0.25, -n[5])); v.push(q(t + st * 0.75, n[5])); } v.push(q(l - e, 0.0)); v.push(b); let v = go(v); self.net(&v, w * 0.85, 0); }
                "B" => { need(2)?; let r = n.get(2).map_or(self.pen.base * 1.3 + 1.6 * k, |r| r * k); self.cham(tf.at([n[0], n[1]]), r); }
                "F" => { need(3)?; let q = n[2]; let f = |v: &[[f32; 2]], s: f32| -> Vec<P> { tron(&v.iter().map(|p| [n[0] + p[0] * q * s, n[1] + p[1] * q * s]).collect::<Vec<_>>()) }; let sh = [[0.0, -58.0], [9.0, -36.0], [15.0, -17.0], [10.0, -3.0], [0.0, 0.0], [-10.0, -3.0], [-15.0, -17.0], [-9.0, -36.0], [0.0, -58.0]]; let v = go(f(&sh, 1.0)); self.net(&v, w * 0.8, 0); let v = go(f(&sh, 0.5)); self.net(&v, 0.5, 0); }
                _ => return Err(cmd.into()),
            }
        }
        Ok(())
    }
}

/// Chỉ số trên, dưới viết bằng ký tự Unicode: (chữ thường, cỡ, độ hạ chân chữ).
pub fn chi_so(c: char) -> (char, f32, f32) {
    if let Some(i) = "₀₁₂₃₄₅₆₇₈₉₊₋ₙₓ".chars().position(|q| q == c) { return ("0123456789+−nx".chars().nth(i).unwrap(), 0.62, 0.22); }
    if let Some(i) = "⁰¹²³⁴⁵⁶⁷⁸⁹⁺⁻".chars().position(|q| q == c) { return ("0123456789+−".chars().nth(i).unwrap(), 0.6, -0.55); }
    (c, 1.0, 0.0)
}
/// Chữ thành nét viết tay: đỉnh chữ hoa ở y = 0, chân chữ ở y = `h`. Trả về cả bề rộng. `_` mở chỉ số dưới tới khoảng trắng kế.
pub fn chu_net(t: &str, h: f32) -> (Vec<Vec<P>>, f32) {
    let mut duoi = false; let mut v = vec![];
    for c in t.chars() { match c { '_' => duoi = true, ' ' => { duoi = false; v.push((c, 1.0, 0.0)); } _ => v.push(if duoi { (c, 0.62, 0.22) } else { chi_so(c) }) } }
    viet(&v, h)
}
/// Như trên, cho từng ký tự kèm cỡ và độ hạ chân chữ riêng.
pub fn viet(t: &[(char, f32, f32)], h: f32) -> (Vec<Vec<P>>, f32) {
    let (mut o, mut x) = (vec![], 0.0f32);
    for &(c, z, dy) in t {
        if c == ' ' { x += 0.3 * h * z; continue; } let Some(mut g) = crate::chu::glyph(c) else { continue }; let k = h * z / 960.0; let y = h * (1.0 + dy);
        // chữ l của bộ chữ dễ nhầm với dấu ngoặc trong HCl, nên viết gần thẳng
        if c == 'l' { g = crate::chu::Glyph { adv: 270.0, lines: vec![vec![[150.0, 960.0], [118.0, 500.0], [96.0, 130.0], [112.0, 40.0], [160.0, 12.0], [215.0, 40.0]]] }; }
        for l in &g.lines { let v: Vec<P> = l.iter().map(|p| [p[0] * k + x, y - p[1] * k]).collect(); o.push(crate::chu::smooth(&v, (h * z * 0.09).clamp(1.5, 5.0))); } x += g.adv * k;
    }
    (o, x)
}

/// Nét gọn lại khi hình nhỏ, để chi tiết không dính vào nhau.
fn but_hop(pen: Pen, k: f32) -> Pen { Pen { base: pen.base.min((5.2 * k).max(1.1)), feel: Feel { direction: false, ..pen.feel }, ..pen } }
pub fn khung(s: &[Seg]) -> Rect { let mut r = Rect::EMPTY; for g in s { r.add_seg(g); } r }
fn chuan() -> Pen { Pen { color: 0, base: 1.0, feel: Feel { contrast: 0.0, direction: false, kind: 2 } } }
/// Khung của hình ở cỡ chuẩn.
pub fn kho(m: &Mau) -> Rect { let mut b = But::new(chuan(), true); let _ = b.lenh(&m.lenh(), Tf::ID, 100.0, 0); khung(&b.out) }

/// Dựng hình đặt trong khung kéo từ `a` tới `b`; khung quá nhỏ thì lấy cỡ chuẩn, tâm tại `a`.
pub fn dung(m: &Mau, a: P, b: P, pen: Pen, long: bool) -> Vec<Seg> {
    let (tf, nua) = match m.dat {
        Dat::Khung => { let r = kho(m); let (w, h) = (r.x1 - r.x0, r.y1 - r.y0); let c = [(r.x0 + r.x1) / 2.0, (r.y0 + r.y1) / 2.0]; let d = sub(b, a);
            if len(d) < 30.0 { (Tf { d: sub(a, c), ..Tf::ID }, 0.0) } else { let k = (d[0].abs() / w).max(d[1].abs() / h).clamp(0.25, 6.0); let e = [if d[0] < 0.0 { a[0] - w * k } else { a[0] }, if d[1] < 0.0 { a[1] - h * k } else { a[1] }]; (Tf { k, d: [e[0] - r.x0 * k, e[1] - r.y0 * k], ..Tf::ID }, 0.0) } }
        Dat::Truc(_) | Dat::Gian => { let b = if len(sub(b, a)) < 30.0 { [a[0] + 165.0, a[1]] } else { b }; let d = sub(b, a); (Tf { k: 1.0, rot: d[1].atan2(d[0]), flip: false, d: add(a, d, 0.5) }, len(d) / 2.0) }
    };
    let mut o = But::new(but_hop(pen, tf.k), long); let k = if let Dat::Truc(h) = m.dat { (nua / (h + 8.0)).min(1.0) } else { 1.0 };
    if let Dat::Truc(h) = m.dat { let t = Tf { k: 1.0, ..tf }; if nua - h * k > 1.0 { for s in [-1.0, 1.0] { let v = [t.at([s * nua, 0.0]), t.at([s * h * k, 0.0])]; o.net(&v, 1.0, 0); } } }
    let _ = o.lenh(&m.lenh(), Tf { k: tf.k * k, ..tf }, nua, 0); o.out
}
/// Hình thu nhỏ vừa ô `w` × `h`: các đường gấp khúc và bề dày, cho bảng chọn.
pub fn thu_nho(m: &Mau, w: f32, h: f32, pen: Pen) -> Vec<Seg> {
    let s = match m.dat { Dat::Khung => dung(m, [0.0; 2], [0.0; 2], pen, true), Dat::Truc(q) => dung(m, [0.0; 2], [q * 2.0 + 60.0, 0.0], pen, true), Dat::Gian => dung(m, [0.0; 2], [170.0, 0.0], pen, true) };
    vua(&s, w, h, pen.base)
}
/// Co một nhóm nét cho vừa ô, bề dày nét giữ theo `base`.
pub fn vua(s: &[Seg], w: f32, h: f32, base: f32) -> Vec<Seg> {
    let r = khung(s); if r.is_empty() { return vec![]; } let k = (w / (r.x1 - r.x0)).min(h / (r.y1 - r.y0)).min(0.75); let (cx, cy) = ((r.x0 + r.x1) / 2.0, (r.y0 + r.y1) / 2.0); let top = s.iter().map(|g| g.r[0]).fold(0.1, f32::max);
    let f = |p: P| [(p[0] - cx) * k + w / 2.0, (p[1] - cy) * k + h / 2.0]; s.iter().map(|g| Seg { a: f(g.a), b: f(g.b), r: g.r.map(|q| (q / top).max(0.42) * base), d: g.d }).collect()
}
