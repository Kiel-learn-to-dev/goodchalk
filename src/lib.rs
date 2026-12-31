//! Phần tính toán của trang thử, không phụ thuộc Windows để kiểm thử được ở mọi máy.
//! Đơn vị: "đơn vị bảng", cùng thang với trang Scrble (rộng 2500).

pub mod bpt; pub mod congthuc; pub mod dung;
pub mod chu; pub mod hinhmau; pub mod hoa; pub mod huuco; pub mod dongphan; pub mod hopchat; pub mod phuc; pub mod mau; pub mod nguyento; pub mod lewis; pub mod oxihoa; pub mod ly; pub mod ly_ve;
pub mod de; pub mod bieudo; pub mod lg; pub mod tichphan;
pub mod oxy; pub mod oxy_doc; pub mod geo; pub mod khong_gian;
pub mod dong; pub mod dothi; pub mod nan; pub mod nhan; pub mod anh;
pub mod oxyz; pub mod oxyz_lenh;
pub mod mopdf; pub mod pdf; pub mod sound;
pub mod store;
pub mod tay; pub mod telex; pub mod ten; pub mod tex; pub mod tomau; pub mod trucso;
pub mod phanung; pub mod phantu; pub mod bankinh; pub mod orbital; pub mod lienket; pub mod nhiethoa; pub mod tocdo; pub mod dienhoa; pub mod chuando;
use std::rc::Rc;
use geo::{Geo, NONE};

pub const PAGE_W: f32 = 2500.0;
pub const PAGE_H0: f32 = 3535.0;
/// Khe giữa hai trang liền nhau.
pub const GAP: f32 = 30.0;
pub fn page_height(bottom: f32) -> f32 { if bottom + 40.0 <= PAGE_H0 { PAGE_H0 } else { ((bottom + 60.0) / 55.0).ceil() * 55.0 } }
const CELL: f32 = 128.0;

/// Một đoạn nét phấn: hai đầu, bán kính và độ phủ ở mỗi đầu. Trùng bố cục với shader.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Seg { pub a: [f32; 2], pub b: [f32; 2], pub r: [f32; 2], pub d: [f32; 2] }

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect { pub x0: f32, pub y0: f32, pub x1: f32, pub y1: f32 }
impl Rect {
    pub const EMPTY: Rect = Rect { x0: f32::MAX, y0: f32::MAX, x1: f32::MIN, y1: f32::MIN };
    pub fn is_empty(&self) -> bool { self.x0 > self.x1 }
    pub fn add_seg(&mut self, s: &Seg) {
        let m = s.r[0].max(s.r[1]) + 2.0;
        self.x0 = self.x0.min(s.a[0].min(s.b[0]) - m); self.y0 = self.y0.min(s.a[1].min(s.b[1]) - m);
        self.x1 = self.x1.max(s.a[0].max(s.b[0]) + m); self.y1 = self.y1.max(s.a[1].max(s.b[1]) + m);
    }
    pub fn join(&mut self, o: &Rect) { self.x0 = self.x0.min(o.x0); self.y0 = self.y0.min(o.y0); self.x1 = self.x1.max(o.x1); self.y1 = self.y1.max(o.y1); }
    pub fn hits(&self, o: &Rect) -> bool { self.x0 <= o.x1 && o.x0 <= self.x1 && self.y0 <= o.y1 && o.y0 <= self.y1 }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Feel {
    /// 0 = nét đều, 1 = thanh đậm rõ nhất
    pub contrast: f32,
    /// nét kéo xuống tự đậm hơn nét đưa lên
    pub direction: bool,
    /// loại đầu bút, xem `KINDS`
    pub kind: u8,
}
pub const KINDS: [&str; 5] = ["Phấn mịn", "Phấn thường", "Bút trơn", "Thư pháp", "Dạ quang"];
pub const FINE: u8 = 0; pub const SOLID: u8 = 2; pub const CHISEL: u8 = 3; pub const MARKER: u8 = 4; /// phần tô màu, không phải đầu bút
pub const TO: u8 = 5;
/// Vị trí ba màu hay dùng trong bảng 30 màu.
pub const WHITE: u8 = 0; pub const YELLOW: u8 = 13; pub const CYAN: u8 = 19;

#[derive(Clone, Copy, Debug, Default)]
pub struct Pt { pub x: f32, pub y: f32, pub p: f32 }

/// Dựng nét dần theo từng điểm bút. Chi phí mỗi điểm không phụ thuộc độ dài nét.
/// Kiểu nét: 0 liền, 1 đứt, 2 chấm, 3 chấm gạch. Trả về độ dài vạch, khoảng trống, vạch, khoảng trống.
pub fn dash_of(style: u8, base: f32) -> [f32; 4] {
    let (on, off) = (12.0 + base * 3.0, 9.0 + base * 2.9); let (dot, gap) = (0.6, 7.0 + base * 2.7);
    match style { 1 => [on, off, on, off], 2 => [dot, gap, dot, gap], 3 => [on * 1.3, gap, dot, gap], _ => [f32::MAX, 0.0, 0.0, 0.0] }
}
/// Đang ở vạch hay khoảng trống, và còn bao xa thì đổi.
fn dash_at(c: &[f32; 4], s: f32) -> (bool, f32) { let mut t = s % c.iter().sum::<f32>(); for (i, l) in c.iter().enumerate() { if t < *l { return (i % 2 == 0, l - t); } t -= l; } (true, 0.01) }
pub struct Builder { /// theo điểm mới bao nhiêu phần: vị trí, lực nhấn
    theo: (f32, f32), cyc: [f32; 4], run: f32, dash: bool, base: f32, feel: Feel, pts: Vec<Pt>, dir: [f32; 2], last: Option<([f32; 2], f32, f32)>, raw: Pt }

impl Builder {
    pub fn new(base: f32, feel: Feel, p: Pt) -> Self {
        Builder { theo: (0.72, 0.45), cyc: [0.0; 4], run: 0.0, dash: false, base, feel, pts: vec![p], dir: [0.0; 2], last: None, raw: p }
    }
    /// Dựng lại từ điểm `p`, giữ đầu bút và kiểu nét.
    fn moi(&self, p: Pt) -> Self { Builder { theo: self.theo, dash: self.dash, cyc: self.cyc, ..Builder::new(self.base, self.feel, p) } }
    /// Điểm vào đã khử rung sẵn thì đi sát theo, không làm mềm thêm.
    fn sat(mut self) -> Self { self.theo = (1.0, 0.8); self }
    /// Bản sao để vẽ thử phần cuối; chỉ cần vài điểm gần nhất.
    fn moi_ban(&self) -> Self { Builder { pts: self.pts[self.pts.len().saturating_sub(3)..].to_vec(), ..*self } }
    pub fn dashed(mut self, style: u8) -> Self { self.dash = style > 0; self.cyc = dash_of(style, self.base); self }
    /// Ngắt một đoạn theo kiểu nét đứt, tính theo quãng đường đã đi từ đầu nét.
    fn emit(&mut self, g: Seg, out: &mut Vec<Seg>) {
        if !self.dash { out.push(g); return; } let l = (g.b[0] - g.a[0]).hypot(g.b[1] - g.a[1]); let mix = |t: f32| [g.a[0] + (g.b[0] - g.a[0]) * t, g.a[1] + (g.b[1] - g.a[1]) * t]; let mut s = 0.0; let mut n = 0;
        while s < l && n < 400 { n += 1; let (on, left) = dash_at(&self.cyc, self.run + s); let e = (s + left.max(0.05)).min(l); if on { let (t0, t1) = (s / l, e / l); let m = |v: [f32; 2], t: f32| v[0] + (v[1] - v[0]) * t; out.push(Seg { a: mix(t0), b: mix(t1), r: [m(g.r, t0), m(g.r, t1)], d: [m(g.d, t0), m(g.d, t1)] }); } s = e; }
        self.run += l;
    }
    fn shape(&self, p: f32) -> (f32, f32) {
        let p = p.clamp(0.0, 1.0);
        let k = self.feel.contrast;
        match self.feel.kind {
            MARKER => return (self.base, 1.0),
            // đầu vát 45°: rộng nhất khi kéo chéo xuống phải, mảnh nhất khi đưa chéo lên
            CHISEL => { let c = ((self.dir[0] + self.dir[1]) * 0.7071).abs().min(1.0); return (self.base * (0.20 + 0.95 * c) * (1.0 + 0.5 * k * (p - 0.5)), 1.0); }
            _ => {}
        }
        let mut w = 1.0 + k * ((0.32 + 1.36 * p.powf(0.85)) - 1.0);
        if self.feel.direction { w *= 1.0 + 0.34 * self.dir[1]; }
        (self.base * w.max(0.22), (0.50 + 0.62 * p).min(1.0))
    }
    /// Thêm một điểm thô, đẩy các đoạn đã chốt vào `out`.
    pub fn push(&mut self, raw: Pt, out: &mut Vec<Seg>) {
        let l = *self.pts.last().unwrap();
        if (raw.x - self.raw.x).hypot(raw.y - self.raw.y) < 0.35 { self.raw.p = self.raw.p.max(raw.p); return; }
        self.raw = raw;
        // làm mượt nhẹ để bớt rung mà không kéo trễ thấy được
        let n = Pt { x: l.x + (raw.x - l.x) * self.theo.0, y: l.y + (raw.y - l.y) * self.theo.0, p: l.p + (raw.p - l.p) * self.theo.1 };
        let len = (n.x - l.x).hypot(n.y - l.y).max(1e-3);
        let g = (len / 24.0).min(1.0);
        let g = if self.pts.len() == 1 { 1.0 } else { g.max(0.08) };
        self.dir[0] += ((n.x - l.x) / len - self.dir[0]) * g; self.dir[1] += ((n.y - l.y) / len - self.dir[1]) * g;
        self.pts.push(n);
        let k = self.pts.len();
        if k == 2 {
            let m = mid(self.pts[0], self.pts[1]);
            let (r0, d0) = self.shape(self.pts[0].p);
            let (r1, d1) = self.shape(m.p);
            let g = Seg { a: [self.pts[0].x, self.pts[0].y], b: [m.x, m.y], r: [r0, r1], d: [d0, d1] }; self.emit(g, out);
            self.last = Some(([m.x, m.y], r1, d1));
            return;
        }
        let (c, e) = (self.pts[k - 2], mid(self.pts[k - 2], self.pts[k - 1]));
        let (s, sr, sd) = self.last.unwrap();
        let (er, ed) = self.shape(e.p);
        let steps = (((c.x - s[0]).hypot(c.y - s[1]) + (e.x - c.x).hypot(e.y - c.y)) / 4.0).ceil().clamp(1.0, 24.0) as i32;
        let mut pa = s; let mut pr = sr; let mut pd = sd;
        for i in 1..=steps {
            let t = i as f32 / steps as f32; let u = 1.0 - t;
            let q = [u * u * s[0] + 2.0 * u * t * c.x + t * t * e.x, u * u * s[1] + 2.0 * u * t * c.y + t * t * e.y];
            let (r, d) = (sr + (er - sr) * t, sd + (ed - sd) * t);
            self.emit(Seg { a: pa, b: q, r: [pr, r], d: [pd, d] }, out);
            pa = q; pr = r; pd = d;
        }
        self.last = Some(([e.x, e.y], er, ed));
    }
    /// Đoạn nối từ phần đã chốt tới đúng đầu bút, vẽ lại mỗi khung.
    pub fn tail(&self) -> Seg {
        let (s, r, d) = self.last.unwrap_or_else(|| { let (r, d) = self.shape(self.pts[0].p); ([self.pts[0].x, self.pts[0].y], r, d) });
        let (r1, d1) = self.shape(self.raw.p);
        let g = Seg { a: s, b: [self.raw.x, self.raw.y], r: [r, if self.last.is_some() { r1 * 0.85 } else { r1 }], d: [d, d1] };
        if !self.dash { return g; } let (on, left) = dash_at(&self.cyc, self.run); if !on { return Seg { b: g.a, r: [0.0; 2], d: [0.0; 2], ..g }; }
        let l = (g.b[0] - g.a[0]).hypot(g.b[1] - g.a[1]); if l <= left { return g; } let t = left / l; Seg { b: [g.a[0] + (g.b[0] - g.a[0]) * t, g.a[1] + (g.b[1] - g.a[1]) * t], ..g }
    }
}
fn mid(a: Pt, b: Pt) -> Pt { Pt { x: (a.x + b.x) * 0.5, y: (a.y + b.y) * 0.5, p: (a.p + b.p) * 0.5 } }

/// Các điểm chuột nằm giữa điểm đã xử lý `truoc` và điểm mới `nay`, xếp theo thời gian. `v` xếp từ mới tới cũ, mỗi điểm là (x, y, mili giây).
pub fn giua_hai_diem(truoc: (i32, i32, u32), nay: (i32, i32, u32), v: &[(i32, i32, u32)]) -> Vec<(i32, i32, u32)> {
    if v.first().is_none_or(|q| (q.0, q.1) != (nay.0, nay.1)) { return vec![]; }
    let xa = |a: (i32, i32, u32), b: (i32, i32, u32)| ((a.0 - b.0) as f32).hypot((a.1 - b.1) as f32); let gan = xa(truoc, nay) * 3.0 + 80.0;
    let mut o = vec![]; for &q in &v[1..] { if q == truoc || (q.2.wrapping_sub(truoc.2) as i32) < 0 { break; } if xa(q, truoc) > gan || xa(q, nay) > gan { return vec![]; } if (q.0, q.1) != o.last().map_or((nay.0, nay.1), |p: &(i32, i32, u32)| (p.0, p.1)) { o.push(q); } }
    o.reverse();
    // đường đi quay ngược gấp hay lùi thời gian là dữ liệu không đáng tin: bỏ cả, chỉ dùng điểm cuối như thường
    let mut d = vec![truoc]; d.extend(&o); d.push(nay); let nguoc = |w: &[(i32, i32, u32)]| { let (a, b) = (((w[1].0 - w[0].0) as f32, (w[1].1 - w[0].1) as f32), ((w[2].0 - w[1].0) as f32, (w[2].1 - w[1].1) as f32)); let (m, n) = (a.0.hypot(a.1), b.0.hypot(b.1)); let l = m * n; m.min(n) > 2.0 && a.0 * b.0 + a.1 * b.1 < -0.2 * l };
    if d.windows(3).any(nguoc) || d.windows(2).any(|w| (w[1].2.wrapping_sub(w[0].2) as i32) < 0) { return vec![]; } o
}

/// Độ đậm nhạt nằm trong 3 bit cao của số màu, 0 là đậm hẳn nên bài cũ không đổi. Hình, thước, compa, chữ chép đề đều tự theo.
pub const DAM: [f32; 8] = [1.0, 0.85, 0.7, 0.6, 0.5, 0.4, 0.3, 0.2];
/// Số màu, bỏ phần đậm nhạt.
pub const fn mau_so(c: u8) -> u8 { c & 31 }
/// Mức nhạt, 0 là đậm hẳn.
pub const fn muc(c: u8) -> u8 { c >> 5 }
pub const fn dam(c: u8) -> f32 { DAM[muc(c) as usize] }
pub const fn tron(mau: u8, muc: u8) -> u8 { mau & 31 | muc << 5 }

/// Loại riêng cho ảnh dán, không phải đầu bút.
pub const IMAGE: u8 = 100;
/// Trang PDF làm nền: viết lên được nhưng không chọn, không dời, không xóa nhầm.
pub const NEN: u8 = 101;
/// Một vật trên bảng: nét viết, nét của hình sống, hoặc ảnh (`img` khác NONE, nằm trọn trong `bbox`).
#[derive(Clone)]
pub struct Stroke { pub color: u8, pub kind: u8, pub first: u32, pub count: u32, pub bbox: Rect, pub alive: bool, pub img: u32 }

/// Một bước hoàn tác được: bỏ `off`, thêm `on`, kèm hình sống trước và sau.
#[derive(Clone, Default)]
pub struct Op { pub off: Vec<u32>, pub on: Vec<u32>, pub geo: Option<(Rc<Geo>, Rc<Geo>)> }
/// Việc cần ghi xuống file, theo đúng thứ tự xảy ra.
#[derive(Clone, Debug, PartialEq)]
pub enum Log { Item(u32), Vis(u32, bool), Geo }

/// Phép dời và phóng: x' = k·x + d
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Xf { pub k: f32, pub d: [f32; 2] }
impl Xf { pub fn at(&self, p: [f32; 2]) -> [f32; 2] { [self.k * p[0] + self.d[0], self.k * p[1] + self.d[1]] } }

/// Bảng: vật chỉ được thêm vào cuối, sửa là ẩn bản cũ và thêm bản mới. Lưới ô giúp tìm vật gần đầu tẩy.
#[derive(Default)]
pub struct Board {
    /// tên điểm viết tay đã gắn vào đâu: từ một nét ra cả chữ và chỗ gắn
    pub ten: std::collections::HashMap<u32, (Rc<Vec<u32>>, ten::Neo)>,
    pub segs: Vec<Seg>, pub strokes: Vec<Stroke>, pub alive: usize, pub geo: Rc<Geo>, pub log: Vec<Log>,
    grid: std::collections::HashMap<(i32, i32), Vec<u32>>, undo: Vec<Op>, redo: Vec<Op>, pub bottom: f32,
}
impl Board {
    /// Thêm một vật, chưa tính là một bước hoàn tác.
    pub fn put(&mut self, color: u8, kind: u8, segs: &[Seg], img: Option<(u32, Rect)>) -> u32 {
        let id = self.strokes.len() as u32;
        let mut bbox = img.map_or(Rect::EMPTY, |i| i.1);
        let mut seen: Vec<(i32, i32)> = Vec::new();
        let mut cells = |r: &Rect| for cy in (r.y0 / CELL).floor() as i32..=(r.y1 / CELL).floor() as i32 { for cx in (r.x0 / CELL).floor() as i32..=(r.x1 / CELL).floor() as i32 { if !seen.contains(&(cx, cy)) { seen.push((cx, cy)); } } };
        if img.is_some() { cells(&bbox); }
        for s in segs { bbox.add_seg(s); let mut r = Rect::EMPTY; r.add_seg(s); cells(&r); }
        for c in seen { self.grid.entry(c).or_default().push(id); }
        self.strokes.push(Stroke { color, kind, first: self.segs.len() as u32, count: segs.len() as u32, bbox, alive: true, img: img.map_or(NONE, |i| i.0) });
        self.segs.extend_from_slice(segs);
        self.alive += 1; self.bottom = self.bottom.max(bbox.y1); self.log.push(Log::Item(id));
        id
    }
    pub fn push_op(&mut self, o: Op) { if o.off.is_empty() && o.on.is_empty() && o.geo.is_none() { return; } self.undo.push(o); self.redo.clear(); }
    pub fn add(&mut self, color: u8, kind: u8, segs: &[Seg]) -> u32 { let id = self.put(color, kind, segs, None); self.push_op(Op { on: vec![id], ..Default::default() }); id }
    /// Bản sao đã dời của một vật.
    pub fn put_moved(&mut self, id: u32, x: Xf, recolor: Option<u8>) -> u32 {
        let s = &self.strokes[id as usize]; let (c, k, img, b) = (recolor.unwrap_or(s.color), s.kind, s.img, s.bbox);
        let v: Vec<Seg> = self.segs[s.first as usize..(s.first + s.count) as usize].iter().map(|g| Seg { a: x.at(g.a), b: x.at(g.b), r: [g.r[0] * x.k, g.r[1] * x.k], d: g.d }).collect();
        let (p, q) = (x.at([b.x0, b.y0]), x.at([b.x1, b.y1]));
        self.put(c, k, &v, if img == NONE { None } else { Some((img, Rect { x0: p[0], y0: p[1], x1: q[0], y1: q[1] })) })
    }
    /// Tẩy một đoạn: trả về các mảnh còn lại, None nếu không chạm.
    pub fn cut(&mut self, id: u32, p: [f32; 2], rad: f32) -> Option<Vec<u32>> {
        let s = &self.strokes[id as usize]; if s.img != NONE { return None; } let (c, k) = (s.color, s.kind);
        let v: Vec<Seg> = self.segs[s.first as usize..(s.first + s.count) as usize].to_vec(); let mut runs: Vec<Vec<Seg>> = vec![vec![]]; let mut any = false;
        for g in v {
            if dist_seg(p, g.a, g.b) > rad + g.r[0].max(g.r[1]) * 0.5 { runs.last_mut().unwrap().push(g); continue; }
            any = true;
            // chia nhỏ đoạn dài để vết tẩy gọn
            let n = ((g.a[0] - g.b[0]).hypot(g.a[1] - g.b[1]) / 2.0).ceil().max(1.0) as i32; let l = |a: f32, b: f32, t: f32| a + (b - a) * t;
            for i in 0..n { let (t, u) = (i as f32 / n as f32, (i + 1) as f32 / n as f32); let h = Seg { a: [l(g.a[0], g.b[0], t), l(g.a[1], g.b[1], t)], b: [l(g.a[0], g.b[0], u), l(g.a[1], g.b[1], u)], r: [l(g.r[0], g.r[1], t), l(g.r[0], g.r[1], u)], d: [l(g.d[0], g.d[1], t), l(g.d[0], g.d[1], u)] };
                if dist_seg(p, h.a, h.b) > rad { runs.last_mut().unwrap().push(h); } else if !runs.last().unwrap().is_empty() { runs.push(vec![]); } }
        }
        if !any { return None; }
        Some(runs.into_iter().filter(|r| !r.is_empty()).map(|r| self.put(c, k, &r, None)).collect())
    }
    /// Các nét còn sống chạm vùng, đúng thứ tự vẽ.
    pub fn query(&self, r: &Rect, out: &mut Vec<u32>) {
        out.clear();
        for cy in (r.y0 / CELL).floor() as i32..=(r.y1 / CELL).floor() as i32 {
            for cx in (r.x0 / CELL).floor() as i32..=(r.x1 / CELL).floor() as i32 {
                if let Some(v) = self.grid.get(&(cx, cy)) { out.extend_from_slice(v); }
            }
        }
        out.sort_unstable(); out.dedup();
        out.retain(|&i| { let s = &self.strokes[i as usize]; s.alive && s.bbox.hits(r) });
    }
    /// Thứ tự vẽ: phần tô màu lùi xuống dưới các nét có trước nó, nhưng vẫn nằm trên ảnh. Phần tô nhỏ (góc) nằm trên phần tô lớn (vùng).
    pub fn xep(&self, v: &mut [u32]) {
        if !v.iter().any(|&i| self.strokes[i as usize].kind == TO) { return; } let mut a = 0;
        for i in 0..=v.len() { if i == v.len() || self.strokes[v[i] as usize].img != NONE { v[a..i].sort_by_key(|&k| { let s = &self.strokes[k as usize]; let r = s.bbox; (s.kind != TO, if s.kind == TO { -((r.x1 - r.x0) * (r.y1 - r.y0)) as i64 } else { 0 }, k) }); a = i + 1; } }
    }
    pub fn hit(&self, x: f32, y: f32, rad: f32) -> Vec<u32> {
        // ảnh là nền, tẩy không làm mất
        let mut v = Vec::new();
        self.query(&Rect { x0: x - rad, y0: y - rad, x1: x + rad, y1: y + rad }, &mut v);
        v.retain(|&i| {
            let s = &self.strokes[i as usize];
            self.segs[s.first as usize..(s.first + s.count) as usize].iter().any(|g| dist_seg([x, y], g.a, g.b) <= rad + g.r[0].max(g.r[1]))
        });
        v
    }
    fn set(&mut self, id: u32, on: bool) -> Rect {
        let s = &mut self.strokes[id as usize];
        if s.alive != on { s.alive = on; if on { self.bottom = self.bottom.max(s.bbox.y1); } if on { self.alive += 1 } else { self.alive -= 1 } self.log.push(Log::Vis(id, on)); }
        s.bbox
    }
    pub fn hide(&mut self, id: u32) -> Rect { self.set(id, false) }
    pub fn show(&mut self, id: u32) -> Rect { self.set(id, true) }
    pub fn undo(&mut self) -> Vec<Rect> { match self.undo.pop() { Some(o) => { let r = self.apply(&o, false); self.redo.push(o); r } None => vec![] } }
    pub fn redo(&mut self) -> Vec<Rect> { match self.redo.pop() { Some(o) => { let r = self.apply(&o, true); self.undo.push(o); r } None => vec![] } }
    fn apply(&mut self, o: &Op, fwd: bool) -> Vec<Rect> {
        if let Some((a, b)) = &o.geo { self.geo = if fwd { b.clone() } else { a.clone() }; self.log.push(Log::Geo); }
        let mut r: Vec<Rect> = o.off.iter().map(|&i| self.set(i, !fwd)).collect(); r.extend(o.on.iter().map(|&i| self.set(i, fwd))); r
    }
    /// Thay hình sống bằng bản mới: chỉ dựng lại những nút thay đổi. Trả về vùng cần vẽ lại.
    pub fn set_geo(&mut self, new: Geo, dirty: &[bool], extra: Op) -> Vec<Rect> { let old = self.geo.clone(); self.set_geo_after(new, old, dirty, extra) }
    fn set_geo_after(&mut self, mut new: Geo, old: Rc<Geo>, dirty: &[bool], mut extra: Op) -> Vec<Rect> {
        let pos = new.eval(); let mut r = vec![];
        for i in 0..new.n.len() {
            let fresh = new.n[i].item == NONE && new.n[i].vis; let gone = !new.n[i].vis && new.n[i].item != NONE;
            if !(fresh || gone || dirty.get(i).copied().unwrap_or(false)) { continue; }
            let it = new.n[i].item; if it != NONE { if self.strokes[it as usize].alive { extra.off.push(it); } r.push(self.hide(it)); new.n[i].item = NONE; }
            if !new.n[i].vis { continue; }
            let mut v = vec![]; new.build(i as u32, &pos, &mut v); if v.is_empty() { continue; }
            let p = new.n[i].pen; let id = self.put(p.color, new.n[i].loai(), &v, None); new.n[i].item = id; extra.on.push(id); r.push(self.strokes[id as usize].bbox);
        }
        let new = Rc::new(new); self.geo = new.clone(); self.log.push(Log::Geo); extra.geo = Some((old, new)); self.push_op(extra); r
    }
    /// Nút hình sống ứng với một vật.
    pub fn node_of(&self, item: u32) -> Option<u32> { self.geo.n.iter().position(|n| n.item == item && n.vis).map(|i| i as u32) }
    /// Xong một lượt tẩy: vật thuộc hình sống thì đánh dấu đã xóa để không tự hiện lại.
    pub fn commit_erase(&mut self, off: Vec<u32>, on: Vec<u32>) -> Vec<Rect> {
        if off.is_empty() { return vec![]; }
        // mảnh sinh ra rồi lại bị tẩy ngay trong lượt này thì không cần nhớ
        let on2: Vec<u32> = on.iter().copied().filter(|i| !off.contains(i)).collect(); let off2: Vec<u32> = off.iter().copied().filter(|i| !on.contains(i)).collect();
        let mut op = Op { off: off2, on: on2, geo: None };
        if op.off.iter().any(|&i| self.node_of(i).is_some()) {
            let old = self.geo.clone(); let mut g = (*old).clone(); for n in &mut g.n { if n.item != NONE && op.off.contains(&n.item) { n.vis = false; n.item = NONE; } } g.orphan();
            // bỏ một đường thì vùng nó che phải được các đường sau gạch lại
            let d = g.rehatch(&old); if d.iter().any(|d| *d) { return self.set_geo_after(g, old, &d, op); }
            let g = Rc::new(g); self.geo = g.clone(); self.log.push(Log::Geo); op.geo = Some((old, g));
        }
        self.push_op(op); vec![]
    }
    /// Dời, phóng, chép hoặc đổi màu một nhóm. Hình sống dời cả hình. Trả về (nhóm mới, vùng vẽ lại).
    pub fn transform(&mut self, ids: &[u32], x: Xf, copy: bool, recolor: Option<u8>) -> (Vec<u32>, Vec<Rect>) {
        let (mut geo, mut plain) = (vec![], vec![]); for &i in ids { match self.node_of(i) { Some(n) if !copy => geo.push(n), _ => plain.push(i) } }
        let (mut r, mut op, mut out) = (vec![], Op::default(), vec![]);
        for i in plain { if !copy { r.push(self.hide(i)); op.off.push(i); } let n = self.put_moved(i, x, recolor); r.push(self.strokes[n as usize].bbox); op.on.push(n); out.push(n); }
        if geo.is_empty() { self.push_op(op); return (out, r); }
        let mut g = (*self.geo).clone(); let mut roots: Vec<u32> = geo.iter().flat_map(|&n| g.roots(n)).collect(); roots.sort_unstable(); roots.dedup();
        let moved = x != Xf { k: 1.0, d: [0.0; 2] }; let mut d = vec![false; g.n.len()];
        if moved { for &q in &roots { g.n[q as usize].f = x.at(g.n[q as usize].f); } d = g.affected(&roots); if x.k != 1.0 { g.scale(&d, x.k); for (n, d) in g.n.iter_mut().zip(&d) { if *d { n.pen.base = (n.pen.base * x.k).max(0.6); } } } }
        if let Some(c) = recolor { for &n in &geo { g.n[n as usize].pen.color = c; d[n as usize] = true; } }
        r.extend(self.set_geo(g, &d, op)); out.extend(self.geo.n.iter().enumerate().filter(|(i, n)| (d[*i] || geo.contains(&(*i as u32))) && n.item != NONE && n.vis).map(|(_, n)| n.item)); (out, r)
    }
    pub fn delete(&mut self, ids: &[u32]) -> Vec<Rect> { let mut r: Vec<Rect> = ids.iter().map(|&i| self.hide(i)).collect(); r.extend(self.commit_erase(ids.to_vec(), vec![])); r }
    /// Các vật nằm phần lớn trong vùng khoanh.
    pub fn inside(&self, poly: &[[f32; 2]]) -> Vec<u32> {
        let mut b = Rect::EMPTY; for p in poly { b.x0 = b.x0.min(p[0]); b.y0 = b.y0.min(p[1]); b.x1 = b.x1.max(p[0]); b.y1 = b.y1.max(p[1]); }
        if b.is_empty() { return vec![]; } let mut v = vec![]; self.query(&b, &mut v);
        let has = |p: [f32; 2]| { let mut c = false; let mut j = poly.len() - 1; for i in 0..poly.len() { let (a, d) = (poly[i], poly[j]); if (a[1] > p[1]) != (d[1] > p[1]) && p[0] < (d[0] - a[0]) * (p[1] - a[1]) / (d[1] - a[1]) + a[0] { c = !c; } j = i; } c };
        v.retain(|&i| { let s = &self.strokes[i as usize]; if s.kind == NEN { return false; } if s.img != NONE { return has([(s.bbox.x0 + s.bbox.x1) / 2.0, (s.bbox.y0 + s.bbox.y1) / 2.0]); }
            let g = &self.segs[s.first as usize..(s.first + s.count) as usize]; g.iter().filter(|g| has(g.a)).count() * 2 >= g.len().max(1) }); v
    }
    /// Vật trên cùng tại một điểm.
    pub fn top_at(&self, p: [f32; 2], rad: f32) -> Option<u32> {
        let h = self.hit(p[0], p[1], rad); if let Some(&i) = h.iter().rev().find(|i| self.strokes[**i as usize].kind != TO).or(h.last()) { return Some(i); }
        let mut v = vec![]; self.query(&Rect { x0: p[0], y0: p[1], x1: p[0], y1: p[1] }, &mut v); v.into_iter().rev().find(|&i| self.strokes[i as usize].img != NONE && self.strokes[i as usize].kind != NEN)
    }
    pub fn bounds(&self, ids: &[u32]) -> Rect { let mut r = Rect::EMPTY; for &i in ids { r.join(&self.strokes[i as usize].bbox); } r }
    /// Chèn khoảng trống: mọi vật bắt đầu từ `y` trở xuống dời thêm `dy`.
    pub fn insert_space(&mut self, y: f32, dy: f32) -> Vec<Rect> { de::shift(self, y, dy) }
    /// Gộp hai bước hoàn tác gần nhất làm một.
    pub fn merge_last(&mut self) {
        if self.undo.len() < 2 { return; } let (b, a) = (self.undo.pop().unwrap(), self.undo.pop().unwrap()); let geo = match (a.geo, b.geo) { (Some(x), Some(y)) => Some((x.0, y.1)), (x, y) => x.or(y) };
        let off = a.off.iter().chain(b.off.iter().filter(|i| !a.on.contains(i))).copied().collect(); let on = a.on.iter().filter(|i| !b.off.contains(i)).chain(&b.on).copied().collect(); self.undo.push(Op { off, on, geo });
    }
}

/// Chia nét thành các lượt vẽ gộp: nét chồng lên nhau luôn nằm ở lượt sau, nên hình
/// giống hệt vẽ từng nét một nhưng tốn ít lượt hơn nhiều.
pub fn layers(b: &Board, ids: &[u32], pad: f32) -> Vec<Vec<u32>> {
    let mut lv = vec![0usize; ids.len()]; let mut out: Vec<Vec<((u8, u8), Vec<u32>)>> = vec![];
    for i in 0..ids.len() {
        let s = &b.strokes[ids[i] as usize];
        let r = Rect { x0: s.bbox.x0 - pad, y0: s.bbox.y0 - pad, x1: s.bbox.x1 + pad, y1: s.bbox.y1 + pad };
        // nét nhạt cùng bút vẽ chung một lượt, chỗ cắt nhau không bị đậm lên
        let cung = |j: usize| { let q = &b.strokes[ids[j] as usize]; muc(s.color) > 0 && q.color == s.color && q.kind == s.kind && q.img == NONE && s.img == NONE };
        lv[i] = (0..i).filter(|&j| b.strokes[ids[j] as usize].bbox.hits(&r)).map(|j| if cung(j) { lv[j] } else { lv[j] + 1 }).max().unwrap_or(0);
        if out.len() <= lv[i] { out.push(vec![]); }
        let (l, k) = (&mut out[lv[i]], (s.color, s.kind)); if s.img != NONE { l.push((k, vec![ids[i]])); continue; }
        match l.iter_mut().find(|g| g.0 == k) { Some(g) => g.1.push(ids[i]), None => l.push((k, vec![ids[i]])) }
    }
    out.into_iter().flatten().map(|g| g.1).collect()
}

pub fn dist_seg(p: [f32; 2], a: [f32; 2], b: [f32; 2]) -> f32 {
    let (vx, vy) = (b[0] - a[0], b[1] - a[1]);
    let l = vx * vx + vy * vy;
    let t = if l < 1e-9 { 0.0 } else { (((p[0] - a[0]) * vx + (p[1] - a[1]) * vy) / l).clamp(0.0, 1.0) };
    (p[0] - a[0] - vx * t).hypot(p[1] - a[1] - vy * t)
}

/// Hai tiếp điểm kẻ từ M tới đường tròn (O, r). None khi M không nằm ngoài.
pub fn tangents(o: [f32; 2], r: f32, m: [f32; 2]) -> Option<([f32; 2], [f32; 2])> {
    let (dx, dy) = (m[0] - o[0], m[1] - o[1]);
    let d2 = dx * dx + dy * dy;
    if d2 <= r * r * 1.0001 { return None; }
    let (k, h) = (r * r / d2, r * (d2 - r * r).sqrt() / d2);
    Some(([o[0] + k * dx - h * dy, o[1] + k * dy + h * dx], [o[0] + k * dx + h * dy, o[1] + k * dy - h * dx]))
}

/// Vài ký tự toán vẽ bằng đường gấp khúc trong ô 1x1, mỗi phần tử là một nét bút.
pub fn glyph_lines(c: char) -> Vec<Vec<[f32; 2]>> {
    let arc = |cx: f32, cy: f32, rx: f32, ry: f32, a0: f32, a1: f32| -> Vec<[f32; 2]> {
        (0..=14).map(|i| { let t = (a0 + (a1 - a0) * i as f32 / 14.0).to_radians(); [cx + rx * t.cos(), cy + ry * t.sin()] }).collect()
    };
    let l = |v: &[[f32; 2]]| v.to_vec(); let j = |a: Vec<Vec<[f32; 2]>>| -> Vec<[f32; 2]> { a.concat() };
    match c {
        'A' => vec![l(&[[0.4, 0.0], [0.0, 1.0]]), l(&[[0.4, 0.0], [0.8, 1.0]]), l(&[[0.15, 0.62], [0.65, 0.62]])],
        'B' => vec![l(&[[0.1, 0.0], [0.1, 1.0]]), j(vec![arc(0.1, 0.25, 0.5, 0.25, -90.0, 90.0), arc(0.1, 0.75, 0.6, 0.25, -90.0, 90.0)])],
        'C' => vec![arc(0.45, 0.5, 0.4, 0.5, -50.0, -310.0)],
        'D' => vec![l(&[[0.1, 0.0], [0.1, 1.0]]), arc(0.1, 0.5, 0.65, 0.5, -90.0, 90.0)],
        'E' => vec![l(&[[0.65, 0.0], [0.1, 0.0]]), l(&[[0.1, 0.0], [0.1, 1.0]]), l(&[[0.1, 1.0], [0.68, 1.0]]), l(&[[0.1, 0.48], [0.55, 0.48]])],
        'F' => vec![l(&[[0.65, 0.0], [0.1, 0.0]]), l(&[[0.1, 0.0], [0.1, 1.0]]), l(&[[0.1, 0.48], [0.55, 0.48]])],
        'G' => vec![arc(0.45, 0.5, 0.4, 0.5, -50.0, -360.0), l(&[[0.5, 0.52], [0.86, 0.52]]), l(&[[0.86, 0.52], [0.86, 1.0]])],
        'H' => vec![l(&[[0.1, 0.0], [0.1, 1.0]]), l(&[[0.72, 0.0], [0.72, 1.0]]), l(&[[0.1, 0.5], [0.72, 0.5]])],
        'I' => vec![l(&[[0.35, 0.0], [0.35, 1.0]]), l(&[[0.15, 0.0], [0.55, 0.0]]), l(&[[0.15, 1.0], [0.55, 1.0]])],
        'J' => vec![j(vec![l(&[[0.55, 0.0], [0.55, 0.7]]), arc(0.3, 0.72, 0.25, 0.28, 0.0, 170.0)])],
        'K' => vec![l(&[[0.1, 0.0], [0.1, 1.0]]), l(&[[0.68, 0.0], [0.1, 0.58]]), l(&[[0.28, 0.42], [0.72, 1.0]])],
        'L' => vec![l(&[[0.1, 0.0], [0.1, 1.0], [0.65, 1.0]])],
        'M' => vec![l(&[[0.0, 1.0], [0.1, 0.0], [0.45, 0.7], [0.8, 0.0], [0.9, 1.0]])],
        'N' => vec![l(&[[0.1, 1.0], [0.1, 0.0], [0.72, 1.0], [0.72, 0.0]])],
        'O' => vec![arc(0.4, 0.5, 0.4, 0.5, -90.0, 270.0)],
        'P' => vec![l(&[[0.1, 0.0], [0.1, 1.0]]), arc(0.1, 0.28, 0.58, 0.28, -90.0, 90.0)],
        'Q' => vec![arc(0.4, 0.5, 0.4, 0.5, -90.0, 270.0), l(&[[0.5, 0.7], [0.85, 1.08]])],
        'R' => vec![l(&[[0.1, 0.0], [0.1, 1.0]]), arc(0.1, 0.27, 0.56, 0.27, -90.0, 90.0), l(&[[0.32, 0.54], [0.72, 1.0]])],
        'S' => vec![j(vec![arc(0.4, 0.26, 0.3, 0.26, -30.0, -250.0), arc(0.38, 0.75, 0.33, 0.25, -70.0, 160.0)])],
        'T' => vec![l(&[[0.02, 0.0], [0.78, 0.0]]), l(&[[0.4, 0.0], [0.4, 1.0]])],
        'U' => vec![j(vec![l(&[[0.08, 0.0], [0.08, 0.65]]), arc(0.4, 0.67, 0.32, 0.33, 180.0, 0.0), l(&[[0.72, 0.65], [0.72, 0.0]])])],
        'V' => vec![l(&[[0.02, 0.0], [0.4, 1.0], [0.78, 0.0]])],
        'W' => vec![l(&[[0.0, 0.0], [0.2, 1.0], [0.45, 0.3], [0.7, 1.0], [0.9, 0.0]])],
        'X' => vec![l(&[[0.05, 0.0], [0.75, 1.0]]), l(&[[0.75, 0.0], [0.05, 1.0]])],
        'Y' => vec![l(&[[0.02, 0.0], [0.4, 0.5]]), l(&[[0.78, 0.0], [0.4, 0.5]]), l(&[[0.4, 0.5], [0.4, 1.0]])],
        'Z' => vec![l(&[[0.06, 0.0], [0.72, 0.0], [0.05, 1.0], [0.75, 1.0]])],
        'x' => vec![l(&[[0.05, 0.35], [0.6, 1.0]]), l(&[[0.6, 0.35], [0.05, 1.0]])],
        'y' => vec![l(&[[0.05, 0.35], [0.3, 0.85]]), l(&[[0.6, 0.35], [0.1, 1.3]])],
        '=' => vec![l(&[[0.05, 0.5], [0.65, 0.5]]), l(&[[0.05, 0.75], [0.65, 0.75]])],
        '+' => vec![l(&[[0.35, 0.3], [0.35, 0.95]]), l(&[[0.02, 0.62], [0.68, 0.62]])],
        '0' => vec![arc(0.33, 0.5, 0.3, 0.5, -70.0, 290.0)],
        '1' => vec![l(&[[0.1, 0.22], [0.36, 0.0], [0.36, 1.0]])],
        '4' => vec![l(&[[0.45, 0.0], [0.03, 0.66], [0.68, 0.66]]), l(&[[0.5, 0.38], [0.5, 1.0]])],
        '5' => vec![j(vec![l(&[[0.6, 0.0], [0.14, 0.0], [0.1, 0.44]]), arc(0.28, 0.69, 0.33, 0.31, -110.0, 150.0)])],
        '6' => vec![j(vec![l(&[[0.52, 0.0]]), arc(0.75, 0.62, 0.7, 0.62, 230.0, 185.0), arc(0.34, 0.7, 0.29, 0.3, 180.0, -180.0)])],
        '7' => vec![l(&[[0.05, 0.0], [0.62, 0.0], [0.24, 1.0]])],
        '8' => vec![arc(0.33, 0.24, 0.25, 0.24, 90.0, 450.0), arc(0.33, 0.74, 0.3, 0.26, -90.0, 270.0)],
        '9' => vec![j(vec![arc(0.33, 0.3, 0.28, 0.3, 0.0, -360.0), l(&[[0.61, 0.3], [0.56, 0.7], [0.4, 1.0]])])],
        ',' => vec![l(&[[0.14, 0.9], [0.06, 1.16]])],
        ';' => vec![l(&[[0.13, 0.5], [0.15, 0.56]]), l(&[[0.16, 0.9], [0.07, 1.16]])],
        '2' => vec![j(vec![arc(0.32, 0.27, 0.28, 0.27, 180.0, 390.0), l(&[[0.05, 1.0], [0.65, 1.0]])])],
        '3' => vec![j(vec![arc(0.3, 0.25, 0.28, 0.25, 200.0, 450.0), arc(0.3, 0.74, 0.32, 0.26, -90.0, 160.0)])],
        '(' => vec![arc(0.6, 0.55, 0.4, 0.65, 240.0, 120.0)],
        ')' => vec![arc(0.0, 0.55, 0.4, 0.65, -60.0, 60.0)],
        _ => vec![vec![[0.1, 0.5], [0.6, 0.5]]],
    }
}
pub struct Rng(pub u32);
impl Rng { pub fn f(&mut self) -> f32 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 17; self.0 ^= self.0 << 5; (self.0 >> 8) as f32 / 16777216.0 } }

/// Điểm bút giả lập cho một nét chữ, lực nhấn mạnh khi đi xuống.
pub fn sample_line(l: &[[f32; 2]], at: [f32; 2], h: f32, rng: &mut Rng) -> Vec<Pt> {
    let mut v = Vec::new();
    let j = (rng.f() - 0.5) * 0.08;
    for (i, w) in l.windows(2).enumerate() {
        let n = (((w[1][0] - w[0][0]).hypot(w[1][1] - w[0][1]) * h / 3.5).ceil() as i32).max(1);
        for k in (if i == 0 { 0 } else { 1 })..=n {
            let t = k as f32 / n as f32;
            let (x, y) = (w[0][0] + (w[1][0] - w[0][0]) * t, w[0][1] + (w[1][1] - w[0][1]) * t);
            let down = (w[1][1] - w[0][1]).clamp(-1.0, 1.0).signum() * if (w[1][1] - w[0][1]).abs() > 0.02 { 1.0 } else { 0.0 };
            v.push(Pt { x: at[0] + (x + j * y) * h, y: at[1] + y * h, p: (0.48 + 0.22 * down + (rng.f() - 0.5) * 0.06).clamp(0.1, 1.0) });
        }
    }
    v
}
pub fn stroke_from(pts: &[Pt], base: f32, feel: Feel) -> Vec<Seg> {
    let mut b = Builder::new(base, feel, pts[0]); let mut o = Vec::new();
    for p in &pts[1..] { b.push(*p, &mut o); }
    o.push(b.tail()); o
}

/// Thêm đúng `n` nét chữ viết giả lập, bắt đầu từ dòng `y0`.
pub fn fill(board: &mut Board, n: usize, y0: f32, feel: Feel) {
    let mut rng = Rng(0x9E3779B9 ^ board.strokes.len() as u32 | 1);
    let set: Vec<char> = "xy=+23()ABOMx2=3".chars().collect();
    let (mut x, mut y, mut left, mut color) = (150.0, y0, n, 0u8);
    while left > 0 {
        let c = set[(rng.f() * set.len() as f32) as usize % set.len()];
        let h = 30.0 + rng.f() * 6.0;
        for l in glyph_lines(c) {
            if left == 0 { break; }
            let s = stroke_from(&sample_line(&l, [x, y + (rng.f() - 0.5) * 5.0], h, &mut rng), 3.0, feel);
            board.add(color, feel.kind, &s); left -= 1;
        }
        x += 36.0;
        if x > PAGE_W - 170.0 { x = 150.0; y += 55.0; color = match (rng.f() * 6.0) as u8 { 0 => YELLOW, 1 => CYAN, _ => WHITE }; }
    }
}

pub fn percentile(v: &[f32], q: f32) -> f32 {
    if v.is_empty() { return 0.0; }
    let mut s = v.to_vec(); s.sort_by(|a, b| a.total_cmp(b));
    s[((s.len() - 1) as f32 * q).round() as usize]
}

/// Vân mặt bảng lát kín được, phân bố đều 0..255. `blotch` = độ loang thành mảng, 0 là hạt mịn đều.
pub fn grain(n: usize, blotch: f32) -> Vec<u8> {
    let mut r = Rng(0x1234567);
    let white: Vec<f32> = (0..n * n).map(|_| r.f()).collect();
    let at = |x: i32, y: i32| white[(y.rem_euclid(n as i32) as usize) * n + x.rem_euclid(n as i32) as usize];
    let mut v: Vec<(f32, usize)> = (0..n * n).map(|i| {
        let (x, y) = ((i % n) as i32, (i / n) as i32);
        let mut s = 0.0; for dy in -1..=1 { for dx in -1..=1 { s += at(x + dx, y + dy) * if dx == 0 && dy == 0 { 2.0 } else { 0.7 }; } }
        let mut c = 0.0; for dy in -3..=3 { for dx in -3..=3 { c += at(x + dx + 91, y + dy + 37); } }
        (s / 7.6 + (c / 49.0 - 0.5) * blotch, i)
    }).collect();
    v.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut o = vec![0u8; n * n];
    for (k, (_, i)) in v.iter().enumerate() { o[*i] = (k * 256 / (n * n)) as u8; }
    o
}

/// Màu mặt bảng: nền, ô kẻ, lề, và phần ngoài trang.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Face { pub board: [u8; 3], pub grid: [u8; 3], pub edge: [u8; 3], pub out: [u8; 3] }
pub const FACES: [(&str, Face); 7] = [
    ("Xanh lá", Face { board: [0x03, 0x6e, 0x34], grid: [0x26, 0x73, 0x4d], edge: [0xc4, 0x72, 0x8d], out: [5, 43, 23] }),
    ("Xanh rêu đậm", Face { board: [0x1f, 0x47, 0x36], grid: [0x33, 0x58, 0x48], edge: [0xa8, 0x6a, 0x7c], out: [0x0e, 0x22, 0x1a] }),
    ("Xanh ngọc", Face { board: [0x0b, 0x5a, 0x5c], grid: [0x25, 0x6b, 0x6d], edge: [0xb8, 0x72, 0x88], out: [0x05, 0x2b, 0x2c] }),
    ("Xanh dương đậm", Face { board: [0x17, 0x35, 0x5c], grid: [0x2c, 0x48, 0x6e], edge: [0xa8, 0x6a, 0x84], out: [0x0a, 0x19, 0x2c] }),
    ("Đen", Face { board: [0x1b, 0x1d, 0x1f], grid: [0x2f, 0x32, 0x35], edge: [0x7c, 0x4e, 0x5a], out: [0x08, 0x09, 0x0a] }),
    ("Xám đá", Face { board: [0x3b, 0x42, 0x47], grid: [0x4d, 0x54, 0x59], edge: [0xa0, 0x6c, 0x7a], out: [0x1c, 0x20, 0x22] }),
    ("Nâu", Face { board: [0x4a, 0x34, 0x28], grid: [0x5c, 0x47, 0x3b], edge: [0xb0, 0x78, 0x78], out: [0x24, 0x19, 0x13] })];
/// Bảng màu tự chọn: ô kẻ và phần ngoài trang suy ra từ màu nền.
pub fn face_of(c: [u8; 3]) -> Face {
    let lum = 0.3 * c[0] as f32 + 0.59 * c[1] as f32 + 0.11 * c[2] as f32; let to = if lum > 140.0 { 0.0 } else { 255.0 };
    let mix = |t: f32, k: f32| c.map(|v| (v as f32 + (t - v as f32) * k).round() as u8); let e = [0xc4u8, 0x72, 0x8d]; let m = mix(0.0, 0.0);
    Face { board: c, grid: mix(to, 0.09), edge: [0, 1, 2].map(|i| ((m[i] as f32 + e[i] as f32 * 2.0) / 3.0) as u8), out: mix(0.0, 0.55) }
}
static FACE: std::sync::RwLock<Face> = std::sync::RwLock::new(FACES[0].1);
pub fn face() -> Face { *FACE.read().unwrap() }
pub fn set_face(f: Face) { *FACE.write().unwrap() = f; }
pub fn unit(c: [u8; 3]) -> [f32; 4] { [c[0] as f32 / 255.0, c[1] as f32 / 255.0, c[2] as f32 / 255.0, 1.0] }

/// Con trỏ viên phấn, ảnh RGBA cạnh `n`, đầu phấn nằm ở `CHALK_TIP * n`. `k` là tỉ lệ màn hình.
pub const CHALK_TIP: [f32; 2] = [0.20, 0.06];
pub fn chalk_cursor(n: usize, k: f32, col: [f32; 3]) -> Vec<u8> {
    let (sn, cs) = (68.0f32).to_radians().sin_cos(); let tip = [CHALK_TIP[0] * n as f32, CHALK_TIP[1] * n as f32]; let (len, hw) = (62.0 * k, 5.0 * k); let coat = 19.0 * k; let mut rng = Rng(77);
    // nửa bề rộng tại khoảng cách t tính từ đầu phấn: đầu đã mòn tròn, thân thẳng
    let half = |t: f32| { let nose = hw * 1.15; if t < 0.0 || t > len { 0.0 } else if t < nose { let q = 1.0 - t / nose; hw * (1.0 - q * q).max(0.0).sqrt() } else { hw } };
    let lum = 0.3 * col[0] + 0.59 * col[1] + 0.11 * col[2]; let mut o = vec![0u8; n * n * 4];
    for y in 0..n { for x in 0..n {
        let g = (rng.f() - 0.5) * 0.05; let mut a = [0.0f32; 4];
        for sy in 0..4 { for sx in 0..4 {
            let p = [x as f32 + (sx as f32 + 0.5) / 4.0 - tip[0], y as f32 + (sy as f32 + 0.5) / 4.0 - tip[1]];
            let (t, d) = (p[0] * cs + p[1] * sn, -p[0] * sn + p[1] * cs); let h = half(t);
            // nắp sau hình bầu dục cho thấy đây là một thỏi tròn
            let e = ((t - len) / (hw * 0.38)).powi(2) + (d / hw).powi(2);
            let c = if e <= 1.0 { let v = 1.0 - 0.10 * (d / hw + 0.3); Some([v, v, v]) }
            else if h > 0.0 && d.abs() <= h {
                let q = d / hw; let gloss = (-((q + 0.38) / if t > coat { 0.16 } else { 0.42 }).powi(2)).exp();
                let mut v = 0.90 - 0.34 * ((q + 0.15).max(0.0)).powi(2) - 0.10 * (-(q + 0.55)).max(0.0) + g; let w = if t > coat { 0.42 } else { 0.16 } * gloss;
                if (t - coat).abs() < 0.7 * k { v *= 0.82; } if h - d.abs() < 0.8 * k { v *= 0.80; }
                v += w * 0.25; Some([v + w * 0.25, v + w * 0.25, v + w * 0.25])
            } else { None };
            match c {
                Some(v) => { for i in 0..3 { let b = if lum < 0.2 { col[i] * 0.8 + 0.16 } else { col[i] }; let m = b * v[i] + (v[i] - 0.95).max(0.0) * 0.9; a[i] += m.clamp(0.0, 1.0); } a[3] += 1.0; }
                None => { // bóng đổ nhẹ xuống mặt bảng, càng xa đầu phấn càng rời ra
                    let q = [p[0] - 2.0 * k - t.max(0.0) * 0.05, p[1] - 2.0 * k - t.max(0.0) * 0.07]; let (t2, d2) = (q[0] * cs + q[1] * sn, -q[0] * sn + q[1] * cs);
                    if t2 > 0.0 && t2 < len { a[3] += 0.26 * (1.0 - ((d2.abs() - hw * 0.4) / (hw * 0.95)).clamp(0.0, 1.0)); } }
            }
        } }
        let i = (y * n + x) * 4; let w = a[3]; if w > 0.0 { for c in 0..3 { o[i + c] = (a[c] / w * 255.0) as u8; } o[i + 3] = (w / 16.0 * 255.0) as u8; }
    } }
    o
}

#[cfg(test)]
mod tests {
    use super::*;
    const F: Feel = Feel { contrast: 0.8, direction: false, kind: 1 };
    #[test] fn tangent_is_perpendicular_and_equal() {
        for m in [[500.0, 90.0], [-300.0, 20.0], [101.0, 0.0]] {
            let (a, b) = tangents([0.0, 0.0], 100.0, m).unwrap();
            for t in [a, b] {
                assert!((t[0].hypot(t[1]) - 100.0).abs() < 0.01);
                assert!((t[0] * (m[0] - t[0]) + t[1] * (m[1] - t[1])).abs() < 1.0, "{t:?}");
            }
            assert!(((a[0] - m[0]).hypot(a[1] - m[1]) - (b[0] - m[0]).hypot(b[1] - m[1])).abs() < 0.01);
        }
        assert!(tangents([0.0, 0.0], 100.0, [50.0, 0.0]).is_none());
    }
    #[test] fn press_makes_thick() {
        let s = |p| stroke_from(&(0..20).map(|i| Pt { x: i as f32 * 5.0, y: 0.0, p }).collect::<Vec<_>>(), 3.0, F)[8].r[1];
        assert!(s(0.9) > 1.8 * s(0.2));
    }
    #[test] fn chisel_depends_on_direction() {
        let f = Feel { contrast: 0.0, direction: false, kind: CHISEL };
        let s = |x: f32, y: f32| stroke_from(&(0..20).map(|i| Pt { x: x * i as f32 * 6.0, y: y * i as f32 * 6.0, p: 0.5 }).collect::<Vec<_>>(), 5.0, f).last().unwrap().r[0];
        assert!(s(1.0, 1.0) > 4.0 * s(1.0, -1.0));
    }
    #[test] fn net_nhat_khong_chong_dam() {
        let g = |a: [f32; 2], b: [f32; 2]| vec![Seg { a, b, r: [3.0; 2], d: [1.0; 2] }]; let mut b = Board::default(); let c = tron(13, 3); assert_eq!((mau_so(c), muc(c), dam(c), dam(13)), (13, 3, 0.6, 1.0));
        for (c, k) in [(c, 0), (c, 0), (13, 0), (c, 0), (c, 0)] { let n = b.strokes.len() as f32 * 5.0; b.put(c, k, &if n % 2.0 == 0.0 { g([0.0, n], [100.0, 90.0]) } else { g([100.0, n], [0.0, 90.0]) }, None); }
        assert_eq!(layers(&b, &[0, 1, 2, 3, 4], 1.0), vec![vec![0, 1], vec![2], vec![3, 4]]); let mut l = store::Lesson::default(); l.pages[0].1 = b; let (l, _, _) = store::Lesson::parse(&l.full()).unwrap(); assert!(!l.hurt); assert_eq!(l.pages[0].1.strokes[1].color, c);
        let d = pdf::export(&[&l.pages[0].1], pdf::Paper::White, &[[1.0; 4]; 30], |_| None); let t = String::from_utf8_lossy(&d); assert_eq!(t.matches("/S/Transparency").count(), 2); assert!(t.contains("/A3 "));
    }
    #[test] fn diem_chuot_bi_gop() {
        let v = [(50, 9, 108), (40, 8, 106), (30, 6, 104), (20, 3, 102), (10, 0, 100), (0, 0, 98)];
        assert_eq!(giua_hai_diem((20, 3, 102), (50, 9, 108), &v), [(30, 6, 104), (40, 8, 106)]);
        assert!(giua_hai_diem((40, 8, 106), (50, 9, 108), &v).is_empty()); assert!(giua_hai_diem((20, 3, 102), (51, 9, 108), &v).is_empty());
        assert!(giua_hai_diem((20, 3, 102), (50, 9, 108), &[(50, 9, 108), (30, 6, 106), (42, 8, 104), (20, 3, 102)]).is_empty()); assert!(giua_hai_diem((20, 3, 102), (50, 9, 108), &[(50, 9, 108), (40, 8, 109), (20, 3, 102)]).is_empty());
        assert_eq!(giua_hai_diem((21, 3, 102), (50, 9, 108), &v).len(), 3); assert!(giua_hai_diem((20, 3, 102), (50, 9, 108), &[(50, 9, 108), (4000, 8, 106), (20, 3, 102)]).is_empty());
    }
    #[test] fn figure_edit_and_undo() {
        use geo::*; let pen = Pen { color: 13, base: 3.0, feel: F }; let fr = |x, y| Snap::New(K::Free, [0; 4], [x, y]);
        let mut b = Board::default(); b.add(0, 0, &[Seg { a: [900.0, 900.0], b: [950.0, 900.0], r: [3.0; 2], d: [1.0; 2] }]);
        let mut g = Geo::default(); make(&mut g, T::Equi, fr(100.0, 400.0), fr(400.0, 400.0), 0, pen); b.set_geo(g, &[], Op::default());
        assert_eq!(b.alive, 1 + 6); let before = b.geo.eval();
        // xóa một cạnh rồi kéo đỉnh: cạnh đã xóa không được hiện lại
        let e = b.geo.n.iter().find(|n| n.k == K::Seg).unwrap().item; b.delete(&[e]); assert_eq!(b.alive, 6);
        let mut g = (*b.geo).clone(); let r = g.drag(1, [500.0, 300.0], [0.0; 2]); let d = g.affected(&r); b.set_geo(g, &d, Op::default()); assert_eq!(b.alive, 6);
        b.undo(); b.undo(); b.undo(); assert_eq!(b.alive, 1); assert!(b.geo.n.is_empty()); b.redo(); assert_eq!(b.alive, 7); assert_eq!(b.geo.eval(), before);
        // dời cả nhóm có hình sống và chữ
        let all: Vec<u32> = (0..b.strokes.len() as u32).filter(|&i| b.strokes[i as usize].alive).collect(); b.transform(&all, Xf { k: 2.0, d: [10.0, 0.0] }, false, None); assert_eq!(b.alive, 7); assert_eq!(b.geo.eval()[0], [210.0, 800.0]); b.undo(); assert_eq!(b.geo.eval(), before);
    }
    #[test] fn cut_splits_a_stroke() {
        let mut b = Board::default(); let s = stroke_from(&(0..40).map(|i| Pt { x: i as f32 * 10.0, y: 50.0, p: 0.5 }).collect::<Vec<_>>(), 3.0, F); let id = b.add(0, 0, &s);
        let v = b.cut(id, [200.0, 50.0], 10.0).unwrap(); assert_eq!(v.len(), 2); b.hide(id); b.commit_erase(vec![id], v); assert_eq!(b.alive, 2); assert!(b.hit(200.0, 50.0, 3.0).is_empty()); assert!(!b.hit(150.0, 50.0, 3.0).is_empty()); b.undo(); assert_eq!(b.alive, 1);
    }
    #[test] fn space_and_lasso() {
        let mut b = Board::default(); fill(&mut b, 1500, 60.0, F); let n = b.alive; let low = b.bottom; b.insert_space(200.0, 300.0); assert_eq!(b.alive, n); assert!(b.bottom >= low + 299.0);
        let mut v = vec![]; b.query(&Rect { x0: 0.0, y0: 260.0, x1: 2500.0, y1: 470.0 }, &mut v); assert!(v.is_empty(), "{:?}", v.iter().map(|&i| b.strokes[i as usize].bbox).collect::<Vec<_>>()); assert!(!b.inside(&[[0.0, 0.0], [1200.0, 0.0], [1200.0, 130.0], [0.0, 130.0]]).is_empty()); b.undo(); assert_eq!(b.bottom, low + 300.0);
    }
    #[test] fn direction_thickens_down() {
        let f = Feel { contrast: 0.5, direction: true, kind: 0 };
        let s = |k: f32| stroke_from(&(0..30).map(|i| Pt { x: 0.0, y: k * i as f32 * 6.0, p: 0.5 }).collect::<Vec<_>>(), 3.0, f).last().unwrap().r[0];
        assert!(s(1.0) > 1.5 * s(-1.0));
    }
    #[test] fn segments_are_continuous_and_reach_pen() {
        let p: Vec<Pt> = (0..50).map(|i| Pt { x: i as f32 * 7.0, y: (i as f32 * 0.4).sin() * 40.0, p: 0.5 }).collect();
        let s = stroke_from(&p, 3.0, F);
        for w in s.windows(2) { assert_eq!(w[0].b, w[1].a); assert!((w[0].r[1] - w[1].r[0]).abs() < 1e-4); }
        assert_eq!(s.last().unwrap().b, [p[49].x, p[49].y]);
    }
    #[test] fn fill_erase_undo() {
        let mut b = Board::default(); fill(&mut b, 5000, 60.0, F);
        assert_eq!(b.alive, 5000);
        assert!(b.bottom < 6000.0, "{}", b.bottom);
        let s = b.segs[b.strokes[10].first as usize];
        let h = b.hit(s.a[0], s.a[1], 4.0); assert!(h.contains(&10));
        for &i in &h { b.hide(i); } let n = h.len(); b.commit_erase(h, vec![]);
        assert_eq!(b.alive, 5000 - n);
        assert!(!b.hit(s.a[0], s.a[1], 4.0).contains(&10));
        b.undo(); assert_eq!(b.alive, 5000); b.redo(); assert_eq!(b.alive, 5000 - n);
        b.undo(); b.undo(); assert_eq!(b.alive, 4999);
    }
    #[test] fn query_matches_brute_force() {
        let mut b = Board::default(); fill(&mut b, 800, 60.0, F);
        let r = Rect { x0: 700.0, y0: 100.0, x1: 1210.0, y1: 400.0 }; let mut v = vec![];
        b.query(&r, &mut v);
        let e: Vec<u32> = (0..800).filter(|&i| b.strokes[i as usize].bbox.hits(&r)).collect();
        assert_eq!(v, e);
    }
    #[test] fn layers_keep_order_of_overlaps() {
        let mut b = Board::default(); fill(&mut b, 600, 60.0, F);
        let mut ids = vec![]; b.query(&Rect { x0: 100.0, y0: 0.0, x1: 900.0, y1: 600.0 }, &mut ids);
        let l = layers(&b, &ids, 0.0); let pos = |id: u32| l.iter().position(|v| v.contains(&id)).unwrap();
        assert_eq!(l.iter().map(|v| v.len()).sum::<usize>(), ids.len());
        for (i, &x) in ids.iter().enumerate() { for &y in &ids[i + 1..] { if b.strokes[x as usize].bbox.hits(&b.strokes[y as usize].bbox) { assert!(pos(x) < pos(y)); } } }
        assert!(l.len() * 5 < ids.len(), "{} luot cho {} net", l.len(), ids.len());
    }
    #[test] fn chalk_cursor_touches_its_tip() {
        let n = 128; let c = chalk_cursor(n, 1.0, [1.0, 0.9, 0.0]); if let Ok(p) = std::env::var("CHALK_OUT") { for (i, q) in [[0.96, 0.97, 0.94], [1.0, 0.9, 0.0], [0.18, 0.94, 1.0], [1.0, 0.62, 0.72], [0.06, 0.08, 0.07]].iter().enumerate() { std::fs::write(format!("{p}{i}.rgba"), chalk_cursor(n, 1.0, *q)).unwrap(); } }
        let a = |x: i32, y: i32| c[((y * n as i32 + x) * 4 + 3) as usize]; let (x, y) = ((CHALK_TIP[0] * 128.0) as i32, (CHALK_TIP[1] * 128.0) as i32);
        assert!(a(x + 1, y + 3) > 200); assert!(a(x - 3, y - 1) < 90); assert_eq!(a(3, 120), 0); assert_eq!(a(120, 3), 0);
    }
    #[test] fn dashed_pen_leaves_gaps_and_same_length() {
        for style in 1..4u8 { let mut b = Builder::new(3.0, F, Pt { x: 0.0, y: 0.0, p: 0.5 }).dashed(style); let mut o = vec![]; for i in 1..=150 { b.push(Pt { x: i as f32 * 4.0, y: 0.0, p: 0.5 }, &mut o); } o.push(b.tail());
            let gaps = o.windows(2).filter(|w| w[1].a[0] - w[0].b[0] > 3.0 + 2.0 * 3.0).count(); assert!(gaps > 12, "{style} {gaps}"); assert!(o.iter().all(|s| s.a[0] >= 0.0 && s.b[0] <= 601.0)); assert!(o.last().unwrap().b[0] > 540.0); }
    }
    #[test] fn grain_uniform() { let g = grain(128, 1.1); assert_eq!(g.iter().filter(|&&x| x < 128).count(), 128 * 64); }
}
