//! Căn dòng: gom nét chữ thành cụm, cụm thành dòng, rồi đặt từng cụm lại cho thẳng theo dòng kẻ của bảng.
//! Chữ không bị bóp méo: mỗi cụm chỉ dời và xoay nguyên khối. Hình vẽ, ảnh, hình sống giữ nguyên chỗ.
use crate::{geo::{NONE, P}, Board, Op, Rect, Seg, IMAGE};

/// Cạnh ô bảng.
pub const O: f32 = 55.0;
/// Dời nguyên khối: xoay `a` quanh `c` rồi dời `d`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cung { pub c: P, pub a: f32, pub d: P }
impl Cung { pub fn at(&self, p: P) -> P { let (s, k) = self.a.sin_cos(); let q = [p[0] - self.c[0], p[1] - self.c[1]]; [self.c[0] + q[0] * k - q[1] * s + self.d[0], self.c[1] + q[0] * s + q[1] * k + self.d[1]] } }

/// Một cụm chữ dính nhau: một chữ, một số, một phân số.
#[derive(Clone, Debug)]
pub struct Cum { pub ids: Vec<u32>, pub b: Rect, /// chân chữ
    pub y: f32, /// chữ có chân rõ ràng, tin được khi tính độ nghiêng
    solid: bool }
#[derive(Clone, Debug)]
pub struct Dong { pub w: Vec<Cum>, /// cỡ chữ thường gặp
    pub h: f32 }

fn cx(r: &Rect) -> f32 { (r.x0 + r.x1) / 2.0 }
fn cy(r: &Rect) -> f32 { (r.y0 + r.y1) / 2.0 }
fn wd(r: &Rect) -> f32 { r.x1 - r.x0 }
fn ht(r: &Rect) -> f32 { r.y1 - r.y0 }
fn median(mut v: Vec<f32>) -> f32 { if v.is_empty() { return 0.0; } v.sort_by(f32::total_cmp); let n = v.len(); if n % 2 == 1 { v[n / 2] } else { (v[n / 2 - 1] + v[n / 2]) / 2.0 } }
fn root(u: &mut [usize], i: usize) -> usize { let mut i = i; while u[i] != i { u[i] = u[u[i]]; i = u[i]; } i }

/// Khung thật của nét, bỏ phần nới thêm khi tìm kiếm.
fn khung(b: &Board, i: u32) -> Rect { let s = &b.strokes[i as usize]; let mut r = Rect::EMPTY; for g in &b.segs[s.first as usize..(s.first + s.count) as usize] { for p in [g.a, g.b] { r.join(&Rect { x0: p[0], y0: p[1], x1: p[0], y1: p[1] }); } } r }

/// Tách các dòng chữ trong những nét `ids`.
pub fn dong(b: &Board, ids: &[u32]) -> Vec<Dong> {
    let live: std::collections::HashSet<u32> = b.geo.n.iter().filter(|n| n.item != NONE).map(|n| n.item).collect();
    let mut v: Vec<(u32, Rect)> = ids.iter().filter(|i| { let s = &b.strokes[**i as usize]; s.alive && s.img == NONE && s.kind < crate::MARKER && s.kind != IMAGE && s.count > 0 && !live.contains(i) }).map(|&i| (i, khung(b, i))).collect();
    let tall: Vec<f32> = v.iter().map(|q| ht(&q.1)).filter(|h| (10.0..130.0).contains(h)).collect(); if tall.len() < 2 { return vec![]; } let h = median(tall).clamp(14.0, 90.0);
    // nét quá cao hoặc quá rộng là hình vẽ, khung bao; nét ngang dài vẫn có thể là gạch phân số
    v.retain(|(_, r)| ht(r) < 2.7 * h && (wd(r) < 5.0 * h || (ht(r) < 0.5 * h && wd(r) < 16.0 * h)));
    v.sort_by(|a, c| a.1.x0.total_cmp(&c.1.x0)); let n = v.len(); let mut u: Vec<usize> = (0..n).collect(); let widest = v.iter().map(|q| wd(&q.1)).fold(0.0, f32::max);
    let flat = |r: &Rect| ht(r) < 0.36 * h && wd(r) > 0.45 * h; let dot = |r: &Rect| ht(r) < 0.5 * h && wd(r) < 0.6 * h;
    for i in 0..n { for j in i + 1..n {
        let (a, c) = (v[i].1, v[j].1); if c.x0 - a.x0 > widest + h { break; } let gx = c.x0.max(a.x0) - c.x1.min(a.x1); if gx > 0.32 * h { continue; }
        let dy = (cy(&a) - cy(&c)).abs(); let gy = a.y0.max(c.y0) - a.y1.min(c.y1);
        let near = if flat(&a) && flat(&c) { dy < 0.6 * h && gx < 0.0 } else if flat(&a) || flat(&c) { gy < 0.05 * h && dy < 0.75 * h && wd(if flat(&a) { &a } else { &c }) < 1.6 * h } else if dot(&a) || dot(&c) { let small = if dot(&a) { &a } else { &c }; let big = if dot(&a) { &c } else { &a }; if small.y1 < cy(big) { gy < 0.4 * h } else { gy < 0.1 * h } } else { dy < 0.8 * h && gy < 0.2 * h };
        if near { let (p, q) = (root(&mut u, i), root(&mut u, j)); u[p] = q; }
    } }
    // phân số: gạch ngang mà cả trên lẫn dưới đều nằm gọn trong bề rộng của gạch
    let mut bars: Vec<usize> = (0..n).filter(|&i| flat(&v[i].1) && wd(&v[i].1) > 0.55 * h).collect(); bars.sort_by(|a, c| wd(&v[*a].1).total_cmp(&wd(&v[*c].1))); let mut frac = std::collections::HashMap::new();
    for i in bars {
        let r = v[i].1; let g: Vec<usize> = (0..n).map(|k| root(&mut u, k)).collect(); let mut box_of: std::collections::HashMap<usize, Rect> = Default::default(); for k in 0..n { if k != i { box_of.entry(g[k]).or_insert(Rect::EMPTY).join(&v[k].1); } }
        let at = |up: bool| -> Vec<usize> { box_of.iter().filter(|(_, q)| ht(q) > 0.4 * h && q.x1 > r.x0 - 0.1 * h && q.x0 < r.x1 + 0.1 * h && if up { q.y1 < r.y1 + 0.25 * h && r.y0 - q.y1 < 0.7 * h && cy(q) < r.y0 } else { q.y0 > r.y0 - 0.25 * h && q.y0 - r.y1 < 0.7 * h && cy(q) > r.y1 }).map(|q| *q.0).collect() };
        let fits = |w: &Vec<usize>| !w.is_empty() && w.iter().all(|k| { let q = &box_of[k]; q.x0 > r.x0 - 0.4 * h && q.x1 < r.x1 + 0.4 * h }); let (t, d) = (at(true), at(false)); if !fits(&t) || !fits(&d) { continue; }
        // gạch chân của dòng chữ còn viết tiếp: ngay cạnh vẫn có chữ cùng hàng mà không nằm dưới gạch nào khác
        let goes_on = |w: &Vec<usize>| { let y = median(w.iter().map(|k| cy(&box_of[k])).collect()); box_of.iter().any(|(k, q)| !w.contains(k) && ht(q) > 0.4 * h && (cy(q) - y).abs() < 0.35 * h && q.x0 < r.x1 + 1.3 * h && q.x1 > r.x0 - 1.3 * h && !(0..n).any(|j| j != i && flat(&v[j].1) && wd(&v[j].1) > 0.55 * h && v[j].1.x0 < cx(q) && v[j].1.x1 > cx(q) && (cy(&v[j].1) - cy(&r)).abs() < 0.6 * h)) }; if goes_on(&t) || goes_on(&d) { continue; }
        for k in t.into_iter().chain(d) { let (p, q) = (root(&mut u, k), root(&mut u, i)); u[p] = q; } let k = root(&mut u, i); frac.insert(k, cy(&r));
    }
    let mut m: std::collections::BTreeMap<usize, Vec<usize>> = Default::default(); for i in 0..n { m.entry(root(&mut u, i)).or_default().push(i); } let bar: std::collections::HashMap<usize, f32> = frac.into_iter().map(|(k, y)| (root(&mut u, k), y)).collect();
    let mut w: Vec<Cum> = m.into_iter().map(|(k, m)| {
        let mut r = Rect::EMPTY; for &i in &m { r.join(&v[i].1); } let feet: Vec<f32> = m.iter().map(|&i| v[i].1).filter(|q| ht(q) > 0.45 * h).map(|q| q.y1).collect();
        let (y, solid) = if let Some(y) = bar.get(&k) { (y + 0.5 * h, true) } else if feet.is_empty() { if ht(&r) < 0.45 * h && !flat(&r) && wd(&r) < 0.45 * h { (r.y1, false) } else { (cy(&r) + 0.5 * h, false) } } else { (median(feet), true) }; Cum { ids: m.iter().map(|&i| v[i].0).collect(), b: r, y, solid }
    }).collect(); w.sort_by(|a, c| a.b.x0.total_cmp(&c.b.x0));
    // nối cụm vào dòng: đoán chân chữ kế tiếp theo vài cụm vừa qua
    let mut l: Vec<Vec<Cum>> = vec![];
    for q in w {
        let guess = |g: &Vec<Cum>| -> f32 { let s: Vec<&Cum> = g.iter().rev().filter(|c| c.solid).take(6).collect(); if s.is_empty() { return g[g.len() - 1].y; } let y = median(s.iter().map(|c| c.y).collect()); let mx = median(s.iter().map(|c| cx(&c.b)).collect()); let mut k = vec![]; for (i, a) in s.iter().enumerate() { for c in &s[i + 1..] { let d = cx(&a.b) - cx(&c.b); if d.abs() > 1.2 * h { k.push((a.y - c.y) / d); } } } let k = if k.len() < 3 { 0.0 } else { median(k).clamp(-0.22, 0.22) }; y + k * (cx(&q.b) - mx) };
        let best = l.iter().enumerate().filter(|(_, g)| q.b.x0 - g.iter().map(|c| c.b.x1).fold(f32::MIN, f32::max) < 9.0 * h).map(|(i, g)| ((guess(g) - q.y).abs(), i)).min_by(|a, c| a.0.total_cmp(&c.0)); let reach = if q.solid { 0.62 } else { 0.95 } * h;
        match best { Some((d, i)) if d < reach => l[i].push(q), _ => l.push(vec![q]) }
    }
    let mut o: Vec<Dong> = l.into_iter().map(|w| Dong { w, h }).collect(); o.sort_by(|a, c| a.foot().total_cmp(&c.foot())); o
}
impl Dong {
    fn foot(&self) -> f32 { let s: Vec<f32> = self.w.iter().filter(|c| c.solid).map(|c| c.y).collect(); median(if s.is_empty() { self.w.iter().map(|c| c.y).collect() } else { s }) }
    pub fn khung(&self) -> Rect { let mut r = Rect::EMPTY; for c in &self.w { r.join(&c.b); } r }
    /// Độ dốc của dòng (Theil, Sen): vài chữ có đuôi hay số mũ không làm lệch.
    fn line(&self) -> (f32, f32) {
        let s: Vec<&Cum> = self.w.iter().filter(|c| c.solid).collect(); let r = self.khung(); let mut k = vec![]; for (i, a) in s.iter().enumerate() { for c in &s[i + 1..] { let d = cx(&c.b) - cx(&a.b); if d > 1.5 * self.h { k.push((d, (c.y - a.y) / d)); } } }
        // cặp xa nhau nói đúng độ dốc hơn cặp gần nhau
        k.sort_by(|a, c| a.1.total_cmp(&c.1)); let all: f32 = k.iter().map(|q| q.0).sum(); let mut t = 0.0; let mut m = 0.0; if s.len() >= 4 { for (d, q) in &k { t += d; if t >= all / 2.0 { m = *q; break; } } } let m = m.clamp(-0.4, 0.4); let x = cx(&r);
        let c = median(if s.is_empty() { self.w.iter().map(|c| c.y).collect() } else { s.iter().map(|c| c.y - m * (cx(&c.b) - x)).collect() }); (m, c)
    }
}

/// Căn mọi dòng trong `ids`. `ke`: đặt chân chữ lên dòng kẻ của bảng. `only`: chỉ căn dòng chứa nét này.
pub fn can(b: &Board, ids: &[u32], ke: bool, only: Option<u32>) -> Vec<(u32, Cung)> {
    let ls = dong(b, ids); let fit: Vec<(f32, f32)> = ls.iter().map(|l| l.line()).collect(); let mut to: Vec<f32> = fit.iter().map(|f| f.1).collect();
    if ke { for i in 0..ls.len() { to[i] = (fit[i].1 / O).round() * O - 2.0; }
        // hai dòng viết sát hơn một ô: giữ khoảng cách cũ, đừng dồn chồng lên nhau
        for i in 0..ls.len() { let (r, m) = (ls[i].khung(), fit[i].1); let clash = |j: usize| { let q = ls[j].khung(); q.x0 < r.x1 && q.x1 > r.x0 && ((to[i] - to[j]) - (m - fit[j].1)).abs() > 0.3 * O && (to[i] - to[j]).abs() < (m - fit[j].1).abs() && (m - fit[j].1).abs() < 1.6 * O && (to[i] - to[j]).abs() < 1.1 * ls[i].h.max(ls[j].h) }; if (0..ls.len()).any(|j| j != i && clash(j)) { to[i] = m; } } }
    let mut o = vec![];
    for (i, l) in ls.iter().enumerate() {
        if only.is_some_and(|k| !l.w.iter().any(|c| c.ids.contains(&k))) { continue; } let (k, y0) = fit[i]; let x0 = cx(&l.khung());
        // chữ viết trên dòng dốc thường vẫn đứng: xem các gạch ngang (=, -, phân số) nghiêng bao nhiêu thì xoay lại bấy nhiêu
        let tilt: Vec<f32> = l.w.iter().flat_map(|c| &c.ids).filter_map(|&i| { let r = khung(b, i); if ht(&r) > 0.4 * l.h || wd(&r) < 0.4 * l.h { return None; } let g = b.net(i); let (p, q) = (g[0].a, g[g.len() - 1].b); let d = q[0] - p[0]; (d.abs() > 0.6 * wd(&r)).then(|| (q[1] - p[1]) / d) }).collect(); let lean = if tilt.len() < 2 { 0.0 } else { median(tilt).clamp(k.min(0.0), k.max(0.0)) };
        for c in &l.w {
            // chữ viết liền thành cụm dài thì cả cụm dốc theo dòng
            let a = -(if wd(&c.b) > 2.6 * l.h { k } else { lean }).atan();
            // phần lượn sóng còn lại: lấy trung vị của các cụm lân cận, có chặn để không kéo nhầm số mũ hay chữ có đuôi
            let e = |c: &Cum| c.y - (y0 + k * (cx(&c.b) - x0)); let mut near: Vec<f32> = l.w.iter().filter(|q| q.solid && (cx(&q.b) - cx(&c.b)).abs() < 3.2 * l.h).map(e).collect(); if c.solid && near.len() < 3 { near.clear(); } let wave = median(near).clamp(-0.6 * l.h, 0.6 * l.h); let wave = if wave.abs() < 0.05 * l.h { 0.0 } else { wave };
            // xoay quanh điểm chân chữ của chính cụm đó
            let p = [cx(&c.b), y0 + k * (cx(&c.b) - x0)]; let d = [0.0, to[i] - p[1] - wave]; if d[1].abs() < 1.2 && a.abs() < 0.008 { continue; } for &q in &c.ids { o.push((q, Cung { c: p, a, d })); }
        }
    }
    o
}

/// Hoành độ dấu bằng đầu tiên của dòng: hai gạch ngang ngắn, chồng nhau, cùng cỡ.
pub fn dau_bang(b: &Board, l: &Dong) -> Option<f32> {
    let mut r: Vec<Rect> = l.w.iter().flat_map(|c| &c.ids).map(|&i| khung(b, i)).filter(|r| (0.25 * l.h..1.9 * l.h).contains(&wd(r)) && ht(r) < 0.3 * l.h.max(wd(r))).collect(); r.sort_by(|a, c| a.x0.total_cmp(&c.x0));
    let all: Vec<Rect> = l.w.iter().flat_map(|c| &c.ids).map(|&i| khung(b, i)).collect(); let mut best: Option<f32> = None;
    for i in 0..r.len() { for j in i + 1..r.len() { let (a, c) = (r[i], r[j]); let over = a.x1.min(c.x1) - a.x0.max(c.x0); let dy = (cy(&a) - cy(&c)).abs(); if over < 0.6 * wd(&a).max(wd(&c)) || !(0.1 * l.h..0.65 * l.h).contains(&dy) { continue; }
        // có nét khác chen vào hoặc đè lên thì là chữ E, dấu ≠, phân số
        let u = Rect { x0: a.x0.min(c.x0), y0: a.y0.min(c.y0) - 0.12 * l.h, x1: a.x1.max(c.x1), y1: a.y1.max(c.y1) + 0.12 * l.h }; if all.iter().any(|q| *q != a && *q != c && (q.hits(&Rect { x0: u.x0 + 0.1 * l.h, x1: u.x1 - 0.1 * l.h, ..u }) || (ht(q) > 0.6 * l.h && wd(q) < 0.25 * l.h && (cx(q) - u.x0).abs() < 0.14 * l.h && q.y0 < a.y0.min(c.y0) + 2.0 && q.y1 > a.y1.max(c.y1) - 2.0))) { continue; }
        let x = u.x0; if best.map_or(true, |q| x < q) { best = Some(x); } } }
    best
}
/// Dời ngang cả dòng để các dấu bằng thẳng một cột. Dòng nào lệch quá xa thì coi là không cùng cột.
pub fn thang_bang(b: &Board, ids: &[u32]) -> Vec<(u32, Cung)> {
    let ls = dong(b, ids); let x: Vec<Option<f32>> = ls.iter().map(|l| dau_bang(b, l)).collect(); let have: Vec<f32> = x.iter().flatten().copied().collect(); if have.len() < 2 { return vec![]; } let m = median(have.clone()); let h = ls[0].h;
    let mate = |q: f32| (q - m).abs() < 7.0 * h; let mut to = have.iter().copied().filter(|q| mate(*q)).fold(f32::MIN, f32::max);
    // không đẩy dòng nào quá lề phải
    for (l, q) in ls.iter().zip(&x) { if let Some(q) = q.filter(|q| mate(*q)) { to = to.min(q + (crate::PAGE_W - 40.0 - l.khung().x1).max(0.0)); } }
    ls.iter().zip(&x).filter_map(|(l, q)| q.filter(|q| mate(*q) && (to - q).abs() > 1.0).map(|q| (l, to - q))).flat_map(|(l, d)| l.w.iter().flat_map(move |c| c.ids.iter().map(move |&i| (i, Cung { c: [0.0; 2], a: 0.0, d: [d, 0.0] })))).collect()
}
/// Đưa đầu các dòng về cùng lề trái. Dòng thụt vào rõ rệt (hơn 1,3 ô) là cố ý, giữ nguyên mức thụt.
pub fn thang_le(b: &Board, ids: &[u32]) -> Vec<(u32, Cung)> {
    let ls = dong(b, ids); let mut x: Vec<(f32, usize)> = ls.iter().enumerate().map(|(i, l)| (l.khung().x0, i)).collect(); x.sort_by(|a, c| a.0.total_cmp(&c.0)); let mut o = vec![]; let mut i = 0;
    while i < x.len() { let mut j = i; while j < x.len() && x[j].0 - x[i].0 < 1.3 * O { j += 1; } if j - i > 1 { let t = median(x[i..j].iter().map(|q| q.0).collect()); for (q, k) in &x[i..j] { if (t - q).abs() > 1.0 { for c in &ls[*k].w { for &id in &c.ids { o.push((id, Cung { c: [0.0; 2], a: 0.0, d: [t - q, 0.0] })); } } } } } i = j; } o
}

impl Board {
    /// Thay từng vật bằng các nét mới, thành một bước hoàn tác. Trả về (vật mới, vùng vẽ lại).
    pub fn thay(&mut self, v: Vec<(u32, Vec<Seg>)>) -> (Vec<u32>, Vec<Rect>) {
        let (mut op, mut r) = (Op::default(), vec![]); for (i, s) in v { if !self.strokes[i as usize].alive || s.is_empty() { continue; } let (c, k) = (self.strokes[i as usize].color, self.strokes[i as usize].kind); r.push(self.hide(i)); op.off.push(i); let n = self.put(c, k, &s, None); r.push(self.strokes[n as usize].bbox); op.on.push(n); }
        let on = op.on.clone(); self.push_op(op); (on, r)
    }
    pub fn net(&self, i: u32) -> &[Seg] { let s = &self.strokes[i as usize]; &self.segs[s.first as usize..(s.first + s.count) as usize] }
    /// Dời, xoay nguyên khối một loạt nét chữ.
    pub fn doi(&mut self, v: &[(u32, Cung)]) -> (Vec<u32>, Vec<Rect>) { let v = v.iter().map(|(i, m)| (*i, self.net(*i).iter().map(|g| Seg { a: m.at(g.a), b: m.at(g.b), ..*g }).collect())).collect(); self.thay(v) }
    /// Gộp hai bước hoàn tác cuối làm một, khi bước sau chỉ sửa lại thứ bước trước vừa vẽ.
    pub fn gop(&mut self) {
        let n = self.undo.len(); if n < 2 || self.undo[n - 2..].iter().any(|o| o.geo.is_some()) { return; } let b = self.undo.pop().unwrap(); let a = self.undo.last_mut().unwrap(); if !b.off.iter().any(|i| a.on.contains(i)) { self.undo.push(b); return; }
        for i in b.off { if let Some(k) = a.on.iter().position(|q| *q == i) { a.on.remove(k); } else { a.off.push(i); } } a.on.extend(b.on);
    }
    /// Hình sống sau khi xoay nhóm `ids`, và những nút đổi theo.
    pub fn xoay_thu(&self, ids: &[u32], m: &Cung) -> (crate::geo::Geo, Vec<bool>) { let v: Vec<u32> = ids.iter().filter_map(|&i| self.node_of(i)).collect(); let mut g = (*self.geo).clone(); let d = xoay_hinh(&mut g, &v, m); (g, d) }
    /// Xoay cả nhóm quanh một điểm. Hình sống xoay cả hình. `anh` là những ảnh đã xoay sẵn điểm ảnh kèm khung mới; ảnh khác chỉ dời chỗ. `ten` là tên điểm viết tay: đi theo hình mà vẫn đứng thẳng.
    pub fn xoay(&mut self, ids: &[u32], c: P, a: f32, ten: &[crate::ten::Ten], anh: &[(u32, u32, Rect)]) -> (Vec<u32>, Vec<Rect>) {
        let m = Cung { c, a, d: [0.0; 2] }; let (mut op, mut r, mut out, mut geo) = (Op::default(), vec![], vec![], vec![]);
        if !ten.is_empty() { let (g, d) = self.xoay_thu(ids, &m); let v = crate::ten::dat(self, ten, &self.geo.clone(), &g, &d, &m, ids); let q = self.doi_ten(ten, &v, &mut op); out.extend(q.0); r.extend(q.1); }
        for &i in ids {
            if ten.iter().any(|t| t.ids.contains(&i)) { continue; }
            if let Some(n) = self.node_of(i) { geo.push(n); continue; } let s = &self.strokes[i as usize]; let (col, k, img, b) = (s.color, s.kind, s.img, s.bbox); let v: Vec<Seg> = self.net(i).iter().map(|g| Seg { a: m.at(g.a), b: m.at(g.b), ..*g }).collect();
            let im = if let Some(q) = anh.iter().find(|q| q.0 == i) { Some((q.1, q.2)) } else if img == NONE { None } else { let q = m.at([cx(&b), cy(&b)]); let (w, h) = (wd(&b) / 2.0, ht(&b) / 2.0); Some((img, Rect { x0: q[0] - w, y0: q[1] - h, x1: q[0] + w, y1: q[1] + h })) }; r.push(self.hide(i)); op.off.push(i); let n = self.put(col, k, &v, im); r.push(self.strokes[n as usize].bbox); op.on.push(n); out.push(n);
        }
        if geo.is_empty() { self.push_op(op); return (out, r); }
        let mut g = (*self.geo).clone(); let d = xoay_hinh(&mut g, &geo, &m); r.extend(self.set_geo(g, &d, op)); out.extend(self.geo.n.iter().enumerate().filter(|(i, n)| (d[*i] || geo.contains(&(*i as u32))) && n.item != NONE && n.vis).map(|(_, n)| n.item)); (out, r)
    }
}
/// Xoay các điểm gốc của hình sống; trả về những nút phải dựng lại.
pub fn xoay_hinh(g: &mut crate::geo::Geo, nodes: &[u32], m: &Cung) -> Vec<bool> {
    let mut q: Vec<u32> = nodes.iter().flat_map(|&n| g.roots(n)).collect(); q.sort_unstable(); q.dedup(); for &i in &q { let f = g.n[i as usize].f; g.n[i as usize].f = m.at(f); }
    let d = g.affected(&q); for (n, d) in g.n.iter_mut().zip(&d) { if *d && n.k == crate::geo::K::OnCirc { n.f[0] += m.a; } if *d && n.k == crate::geo::K::Ly { crate::ly::xoay(n, m.a); } }
    // khối không gian: tâm dời theo, cả hình nghiêng đi một góc; hệ trục Oxyz thì vẫn đứng
    for i in 0..g.n.len() { if g.n[i].k == crate::geo::K::Base && q.contains(&g.n[i].i[0]) && g.oxyz_of(i as u32).is_none() { let n = &mut g.n[i]; n.i[1] = (f32::from_bits(n.i[1]) + m.a).to_bits(); } } d
}

#[cfg(test)]
mod tests {
    use super::*; use crate::{glyph_lines, sample_line, stroke_from, Feel, Rng, geo::*};
    const F: Feel = Feel { contrast: 0.5, direction: false, kind: 0 };
    /// Viết một dòng chữ giả lập có dốc và lượn sóng, trả về các nét.
    fn viet(b: &mut Board, t: &str, x: f32, y: f32, slope: f32, wave: f32, seed: u32) -> Vec<u32> {
        let mut r = Rng(seed * 2 + 1); let mut o = vec![]; let mut px = x; for c in t.chars() { if c == ' ' { px += 26.0; continue; } let h = 33.0 + r.f() * 5.0; let py = y + slope * (px - x) + wave * ((px - x) / 130.0).sin() + (r.f() - 0.5) * 4.0; for l in glyph_lines(c) { let s = stroke_from(&sample_line(&l, [px, py - h], h, &mut r), 2.5, F); o.push(b.add(0, 0, &s)); } px += 33.0 + r.f() * 5.0; } o
    }
    fn feet(b: &Board, ids: &[u32]) -> Vec<f32> { ids.iter().map(|&i| khung(b, i)).filter(|r| ht(r) > 25.0).map(|r| r.y1).collect() }
    fn alive(b: &Board) -> Vec<u32> { (0..b.strokes.len() as u32).filter(|&i| b.strokes[i as usize].alive).collect() }
    fn spread(v: &[f32]) -> f32 { v.iter().fold(f32::MIN, |a, b| a.max(*b)) - v.iter().fold(f32::MAX, |a, b| a.min(*b)) }
    /// Tự thẳng dòng không thêm bước hoàn tác: một lần Ctrl+Z vừa bỏ nét mới vừa trả các nét cũ về chỗ.
    #[test]
    fn auto_align_shares_the_undo_step() {
        let mut b = Board::default(); let v = viet(&mut b, "2A3B4", 200.0, 400.0, 0.1, 3.0, 5); let mut before = alive(&b); before.pop(); let last = *v.last().unwrap(); let m = can(&b, &v, false, Some(last)); assert!(!m.is_empty());
        let after = b.doi(&m).0; b.gop(); assert_eq!(after.len(), m.len()); let done = alive(&b); b.undo(); assert_eq!(alive(&b), before); b.redo(); assert_eq!(alive(&b), done);
    }
    #[test] fn crooked_lines_become_straight_on_the_ruling() {
        for seed in 1..40 { let mut b = Board::default(); let s = 0.07 * ((seed as f32).sin()); let t = ["2x+3=ABC2x+3=y2", "x2+AB=MNH+3x=2", "MNA BC=2AB xx3"]; let mut n = 0; for (i, t) in t.iter().enumerate() { n += viet(&mut b, t, 160.0, 300.0 + 110.0 * i as f32 + 9.0 * (seed as f32 * 1.7 + i as f32).cos(), s, 7.0, seed * 5 + i as u32).len(); }
            let ids = alive(&b); let l = dong(&b, &ids); assert_eq!(l.len(), 3, "seed {seed}, dốc {s}"); assert_eq!(l.iter().flat_map(|l| &l.w).map(|c| c.ids.len()).sum::<usize>(), n); let m = can(&b, &ids, true, None); b.doi(&m); assert_eq!(b.alive, n);
            for l in dong(&b, &alive(&b)) { let q: Vec<u32> = l.w.iter().flat_map(|c| c.ids.clone()).collect(); let mut f = feet(&b, &q); f.sort_by(f32::total_cmp); f.pop(); /* chữ y có đuôi */ let m = median(f.clone()); assert!(spread(&f) < 17.0, "seed {seed}: {f:?}"); assert!((m - (m / O).round() * O + 2.0).abs() < 6.0, "seed {seed}: {m} {f:?}"); }
            // làm lại lần nữa thì gần như đứng yên
            let again = can(&b, &alive(&b), true, None); assert!(again.iter().all(|(_, c)| c.d[1].abs() < 7.0 && c.a.abs() < 0.03), "seed {seed}: {again:?}"); b.undo(); assert_eq!(alive(&b), ids); }
    }
    #[test] fn letters_keep_their_shape() { let mut b = Board::default(); let v = viet(&mut b, "ABMx2", 200.0, 300.0, 0.08, 0.0, 3); let len = |b: &Board, i: u32| b.net(i).iter().map(|g| dist(g.a, g.b)).sum::<f32>(); let l0: Vec<f32> = v.iter().map(|&i| len(&b, i)).collect(); let m = can(&b, &v, true, None); let mut m2 = m.clone(); m2.sort_by_key(|q| q.0); let (n, _) = b.doi(&m2); assert_eq!(n.len(), v.len()); for (a, i) in l0.iter().zip(&n) { assert!((a - len(&b, *i)).abs() < 0.1); } }
    fn bar(b: &mut Board, x0: f32, x1: f32, y: f32) -> u32 { let s = stroke_from(&(0..=20).map(|i| crate::Pt { x: x0 + (x1 - x0) * i as f32 / 20.0, y, p: 0.5 }).collect::<Vec<_>>(), 2.5, F); b.add(0, 0, &s) }
    #[test] fn fraction_moves_as_one_and_underline_does_not_glue_lines() {
        let mut b = Board::default(); viet(&mut b, "x=", 160.0, 330.0, 0.0, 0.0, 1); let k = bar(&mut b, 240.0, 330.0, 312.0); viet(&mut b, "3x", 252.0, 302.0, 0.0, 0.0, 2); viet(&mut b, "2A", 252.0, 360.0, 0.0, 0.0, 3); viet(&mut b, "+AB=2", 345.0, 330.0, 0.0, 0.0, 4);
        let l = dong(&b, &alive(&b)); assert_eq!(l.len(), 1, "{l:?}"); let c = l[0].w.iter().find(|c| c.ids.contains(&k)).unwrap(); assert_eq!(c.ids.len(), 1 + 3 + 4, "{c:?}");
        let mut b = Board::default(); viet(&mut b, "ABMNHA", 160.0, 300.0, 0.0, 0.0, 1); bar(&mut b, 160.0, 350.0, 307.0); viet(&mut b, "x+2=3AB=2MN", 160.0, 355.0, 0.0, 0.0, 2); assert_eq!(dong(&b, &alive(&b)).iter().filter(|l| l.w.len() > 2).count(), 2);
    }
    #[test] fn figures_and_pictures_stay() {
        let mut b = Board::default(); viet(&mut b, "ABC=2x+3", 160.0, 310.0, 0.05, 0.0, 1); let f = bar(&mut b, 200.0, 1500.0, 700.0); let pen = Pen { color: 0, base: 3.0, feel: F }; let mut g = Geo::default(); make(&mut g, T::Tri, Snap::New(K::Free, [0; 4], [800.0, 800.0]), Snap::New(K::Free, [0; 4], [1000.0, 800.0]), 0, pen); b.set_geo(g, &[], Op::default()); let im = b.put(0, IMAGE, &[], Some((0, Rect { x0: 300.0, y0: 900.0, x1: 500.0, y1: 1000.0 })));
        let m = can(&b, &alive(&b), true, None); assert!(!m.is_empty()); assert!(m.iter().all(|q| q.0 != f && q.0 != im && b.node_of(q.0).is_none()));
    }
    #[test] fn equals_signs_line_up() {
        let mut b = Board::default(); for (i, t) in ["2x+3=ABC", "x=2A", "AB+BC=MN", "ABC"].iter().enumerate() { viet(&mut b, t, 160.0, 300.0 + 110.0 * i as f32, 0.0, 0.0, i as u32 + 1); } let m = thang_bang(&b, &alive(&b)); assert!(!m.is_empty()); b.doi(&m);
        let x: Vec<f32> = dong(&b, &alive(&b)).iter().filter_map(|l| dau_bang(&b, l)).collect(); assert_eq!(x.len(), 3); assert!(spread(&x) < 1.5, "{x:?}"); assert!(thang_bang(&b, &alive(&b)).is_empty());
        let m = thang_le(&b, &alive(&b)); for (_, c) in m { assert!(c.d[0].abs() < 1.3 * O); }
    }
    #[test] fn letter_e_is_not_an_equals_sign() { let mut b = Board::default(); viet(&mut b, "ABE", 160.0, 300.0, 0.0, 0.0, 1); let l = dong(&b, &alive(&b)); assert_eq!(dau_bang(&b, &l[0]), None); }
    #[test] fn turning_keeps_figures_alive() {
        let mut b = Board::default(); let pen = Pen { color: 0, base: 3.0, feel: F }; let mut g = Geo::default(); make(&mut g, T::Equi, Snap::New(K::Free, [0; 4], [800.0, 800.0]), Snap::New(K::Free, [0; 4], [1000.0, 800.0]), 0, pen); b.set_geo(g, &[], Op::default()); viet(&mut b, "AB", 700.0, 700.0, 0.0, 0.0, 1);
        let ids = alive(&b); let p0 = b.geo.eval(); let c = [900.0, 750.0]; let (n, _) = b.xoay(&ids, c, 0.7, &[], &[]); assert_eq!(n.len(), ids.len()); let m = Cung { c, a: 0.7, d: [0.0; 2] }; for (p, q) in p0.iter().zip(b.geo.eval()) { if p[0] != 0.0 { assert!(dist(m.at(*p), q) < 0.1); } } b.undo(); assert_eq!(alive(&b), ids); assert_eq!(b.geo.eval(), p0);
    }
    #[test] fn whole_page_is_fast() { let mut b = Board::default(); crate::fill(&mut b, 3000, 60.0, F); let t = std::time::Instant::now(); let m = can(&b, &alive(&b), true, None); b.doi(&m); assert!(t.elapsed().as_millis() < 3000, "{:?}", t.elapsed()); }
}
