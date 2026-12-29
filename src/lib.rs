//! Phần tính toán của trang thử, không phụ thuộc Windows để kiểm thử được ở mọi máy.
//! Đơn vị: "đơn vị bảng", cùng thang với trang Scrble (rộng 2500).

pub const PAGE_W: f32 = 2500.0;
pub const PAGE_H0: f32 = 3535.0;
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
    pub fn hits(&self, o: &Rect) -> bool { self.x0 <= o.x1 && o.x0 <= self.x1 && self.y0 <= o.y1 && o.y0 <= self.y1 }
}

#[derive(Clone, Copy, Debug)]
pub struct Feel {
    /// 0 = nét đều, 1 = thanh đậm rõ nhất
    pub contrast: f32,
    /// nét kéo xuống tự đậm hơn nét đưa lên
    pub direction: bool,
    /// loại đầu bút, xem `KINDS`
    pub kind: u8,
}
pub const KINDS: [&str; 5] = ["Phấn mịn", "Phấn thường", "Bút trơn", "Thư pháp", "Dạ quang"];
pub const FINE: u8 = 0; pub const SOLID: u8 = 2; pub const CHISEL: u8 = 3; pub const MARKER: u8 = 4;
/// Vị trí ba màu hay dùng trong bảng 30 màu.
pub const WHITE: u8 = 0; pub const YELLOW: u8 = 13; pub const CYAN: u8 = 19;

#[derive(Clone, Copy, Debug, Default)]
pub struct Pt { pub x: f32, pub y: f32, pub p: f32 }

/// Dựng nét dần theo từng điểm bút. Chi phí mỗi điểm không phụ thuộc độ dài nét.
pub struct Builder { base: f32, feel: Feel, pts: Vec<Pt>, dir: [f32; 2], last: Option<([f32; 2], f32, f32)>, raw: Pt }

impl Builder {
    pub fn new(base: f32, feel: Feel, p: Pt) -> Self {
        Builder { base, feel, pts: vec![p], dir: [0.0; 2], last: None, raw: p }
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
        let n = Pt { x: l.x + (raw.x - l.x) * 0.72, y: l.y + (raw.y - l.y) * 0.72, p: l.p + (raw.p - l.p) * 0.45 };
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
            out.push(Seg { a: [self.pts[0].x, self.pts[0].y], b: [m.x, m.y], r: [r0, r1], d: [d0, d1] });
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
            out.push(Seg { a: pa, b: q, r: [pr, r], d: [pd, d] });
            pa = q; pr = r; pd = d;
        }
        self.last = Some(([e.x, e.y], er, ed));
    }
    /// Đoạn nối từ phần đã chốt tới đúng đầu bút, vẽ lại mỗi khung.
    pub fn tail(&self) -> Seg {
        let (s, r, d) = self.last.unwrap_or_else(|| { let (r, d) = self.shape(self.pts[0].p); ([self.pts[0].x, self.pts[0].y], r, d) });
        let (r1, d1) = self.shape(self.raw.p);
        Seg { a: s, b: [self.raw.x, self.raw.y], r: [r, if self.last.is_some() { r1 * 0.85 } else { r1 }], d: [d, d1] }
    }
}
fn mid(a: Pt, b: Pt) -> Pt { Pt { x: (a.x + b.x) * 0.5, y: (a.y + b.y) * 0.5, p: (a.p + b.p) * 0.5 } }

pub struct Stroke { pub color: u8, pub kind: u8, pub first: u32, pub count: u32, pub bbox: Rect, pub alive: bool }

#[derive(Clone)]
pub enum Op { Add(u32), Erase(Vec<u32>) }

/// Bảng: nét chỉ được thêm vào cuối, lưới ô giúp tìm nét gần đầu tẩy.
#[derive(Default)]
pub struct Board {
    pub segs: Vec<Seg>, pub strokes: Vec<Stroke>, pub alive: usize,
    grid: std::collections::HashMap<(i32, i32), Vec<u32>>, undo: Vec<Op>, redo: Vec<Op>, pub bottom: f32,
}
impl Board {
    pub fn add(&mut self, color: u8, kind: u8, segs: &[Seg]) -> u32 {
        let id = self.strokes.len() as u32;
        let mut bbox = Rect::EMPTY;
        let mut seen: Vec<(i32, i32)> = Vec::new();
        for s in segs {
            bbox.add_seg(s);
            let mut r = Rect::EMPTY; r.add_seg(s);
            for cy in (r.y0 / CELL).floor() as i32..=(r.y1 / CELL).floor() as i32 {
                for cx in (r.x0 / CELL).floor() as i32..=(r.x1 / CELL).floor() as i32 {
                    if !seen.contains(&(cx, cy)) { seen.push((cx, cy)); }
                }
            }
        }
        for c in seen { self.grid.entry(c).or_default().push(id); }
        self.strokes.push(Stroke { color, kind, first: self.segs.len() as u32, count: segs.len() as u32, bbox, alive: true });
        self.segs.extend_from_slice(segs);
        self.alive += 1; self.bottom = self.bottom.max(bbox.y1);
        self.undo.push(Op::Add(id)); self.redo.clear();
        id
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
    pub fn hit(&self, x: f32, y: f32, rad: f32) -> Vec<u32> {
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
        if s.alive != on { s.alive = on; if on { self.alive += 1 } else { self.alive -= 1 } }
        s.bbox
    }
    pub fn hide(&mut self, id: u32) -> Rect { self.set(id, false) }
    pub fn commit_erase(&mut self, ids: Vec<u32>) { if !ids.is_empty() { self.undo.push(Op::Erase(ids)); self.redo.clear(); } }
    pub fn undo(&mut self) -> Vec<Rect> { match self.undo.pop() { Some(o) => { let r = self.apply(&o, false); self.redo.push(o); r } None => vec![] } }
    pub fn redo(&mut self) -> Vec<Rect> { match self.redo.pop() { Some(o) => { let r = self.apply(&o, true); self.undo.push(o); r } None => vec![] } }
    fn apply(&mut self, o: &Op, forward: bool) -> Vec<Rect> {
        match o { Op::Add(i) => vec![self.set(*i, forward)], Op::Erase(v) => v.iter().map(|&i| self.set(i, !forward)).collect() }
    }
}

/// Chia nét thành các lượt vẽ gộp: nét chồng lên nhau luôn nằm ở lượt sau, nên hình
/// giống hệt vẽ từng nét một nhưng tốn ít lượt hơn nhiều.
pub fn layers(b: &Board, ids: &[u32], pad: f32) -> Vec<Vec<u32>> {
    let mut lv = vec![0usize; ids.len()]; let mut out: Vec<Vec<((u8, u8), Vec<u32>)>> = vec![];
    for i in 0..ids.len() {
        let s = &b.strokes[ids[i] as usize];
        let r = Rect { x0: s.bbox.x0 - pad, y0: s.bbox.y0 - pad, x1: s.bbox.x1 + pad, y1: s.bbox.y1 + pad };
        lv[i] = (0..i).filter(|&j| b.strokes[ids[j] as usize].bbox.hits(&r)).map(|j| lv[j] + 1).max().unwrap_or(0);
        if out.len() <= lv[i] { out.push(vec![]); }
        let (l, k) = (&mut out[lv[i]], (s.color, s.kind));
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

/// Hình sống: đường tròn tâm O và hai tiếp tuyến kẻ từ M.
#[derive(Clone, Copy)]
pub struct Figure { pub o: [f32; 2], pub r: f32, pub m: [f32; 2] }
impl Figure {
    pub fn handles(&self) -> [[f32; 2]; 3] { [self.o, [self.o[0], self.o[1] - self.r], self.m] }
    pub fn drag(&mut self, h: usize, p: [f32; 2]) {
        match h {
            0 => { let v = [p[0] - self.o[0], p[1] - self.o[1]]; self.o = p; self.m = [self.m[0] + v[0], self.m[1] + v[1]]; }
            1 => self.r = (p[0] - self.o[0]).hypot(p[1] - self.o[1]).max(20.0),
            _ => self.m = p,
        }
    }
    /// (nét trắng, nét vàng)
    pub fn build(&self, w: &mut Vec<Seg>, y: &mut Vec<Seg>) {
        w.clear(); y.clear();
        let line = |v: &mut Vec<Seg>, a: [f32; 2], b: [f32; 2], r: f32| v.push(Seg { a, b, r: [r, r], d: [0.86, 0.86] });
        let n = 120;
        for i in 0..n {
            let f = |i: i32| { let t = i as f32 / n as f32 * std::f32::consts::TAU; [self.o[0] + self.r * t.cos(), self.o[1] + self.r * t.sin()] };
            line(w, f(i), f(i + 1), 2.6);
        }
        line(w, self.o, self.o, 6.0); line(w, self.m, self.m, 6.0);
        glyph('O', [self.o[0] - 34.0, self.o[1] + 8.0], 30.0, w);
        glyph('M', [self.m[0] + 14.0, self.m[1] - 36.0], 30.0, w);
        if let Some((a, b)) = tangents(self.o, self.r, self.m) {
            line(w, self.o, a, 2.0); line(w, self.o, b, 2.0);
            for (t, c) in [(a, 'A'), (b, 'B')] {
                line(y, self.m, t, 2.8); line(w, t, t, 6.0);
                let u = unit(t, self.o); let v = unit(t, self.m); let k = 18.0;
                let (p, q, s) = ([t[0] + u[0] * k, t[1] + u[1] * k], [t[0] + (u[0] + v[0]) * k, t[1] + (u[1] + v[1]) * k], [t[0] + v[0] * k, t[1] + v[1] * k]);
                line(w, p, q, 1.8); line(w, q, s, 1.8);
                glyph(c, [t[0] - u[0] * 34.0 - 12.0, t[1] - u[1] * 34.0 - 15.0], 30.0, w);
            }
        }
    }
}
fn unit(a: [f32; 2], b: [f32; 2]) -> [f32; 2] { let (x, y) = (b[0] - a[0], b[1] - a[1]); let l = x.hypot(y).max(1e-6); [x / l, y / l] }

/// Vài ký tự toán vẽ bằng đường gấp khúc trong ô 1x1, mỗi phần tử là một nét bút.
pub fn glyph_lines(c: char) -> Vec<Vec<[f32; 2]>> {
    let arc = |cx: f32, cy: f32, rx: f32, ry: f32, a0: f32, a1: f32| -> Vec<[f32; 2]> {
        (0..=14).map(|i| { let t = (a0 + (a1 - a0) * i as f32 / 14.0).to_radians(); [cx + rx * t.cos(), cy + ry * t.sin()] }).collect()
    };
    match c {
        'A' => vec![vec![[0.4, 0.0], [0.0, 1.0]], vec![[0.4, 0.0], [0.8, 1.0]], vec![[0.15, 0.62], [0.65, 0.62]]],
        'B' => vec![vec![[0.1, 0.0], [0.1, 1.0]], { let mut v = arc(0.1, 0.25, 0.5, 0.25, -90.0, 90.0); v.extend(arc(0.1, 0.75, 0.6, 0.25, -90.0, 90.0)); v }],
        'O' => vec![arc(0.4, 0.5, 0.4, 0.5, -90.0, 270.0)],
        'M' => vec![vec![[0.0, 1.0], [0.1, 0.0], [0.45, 0.7], [0.8, 0.0], [0.9, 1.0]]],
        'x' => vec![vec![[0.05, 0.35], [0.6, 1.0]], vec![[0.6, 0.35], [0.05, 1.0]]],
        'y' => vec![vec![[0.05, 0.35], [0.3, 0.85]], vec![[0.6, 0.35], [0.1, 1.3]]],
        '=' => vec![vec![[0.05, 0.5], [0.65, 0.5]], vec![[0.05, 0.75], [0.65, 0.75]]],
        '+' => vec![vec![[0.35, 0.3], [0.35, 0.95]], vec![[0.02, 0.62], [0.68, 0.62]]],
        '2' => vec![{ let mut v = arc(0.32, 0.27, 0.28, 0.27, 180.0, 390.0); v.extend([[0.05, 1.0], [0.65, 1.0]]); v }],
        '3' => vec![{ let mut v = arc(0.3, 0.25, 0.28, 0.25, 200.0, 450.0); v.extend(arc(0.3, 0.74, 0.32, 0.26, -90.0, 160.0)); v }],
        '(' => vec![arc(0.6, 0.55, 0.4, 0.65, 240.0, 120.0)],
        ')' => vec![arc(0.0, 0.55, 0.4, 0.65, -60.0, 60.0)],
        _ => vec![vec![[0.1, 0.5], [0.6, 0.5]]],
    }
}
fn glyph(c: char, at: [f32; 2], h: f32, out: &mut Vec<Seg>) {
    for l in glyph_lines(c) { for w in l.windows(2) {
        let f = |p: [f32; 2]| [at[0] + p[0] * h, at[1] + p[1] * h];
        out.push(Seg { a: f(w[0]), b: f(w[1]), r: [2.0, 2.0], d: [0.85, 0.85] });
    } }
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
        for &i in &h { b.hide(i); } let n = h.len(); b.commit_erase(h);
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
    #[test] fn grain_uniform() { let g = grain(128, 1.1); assert_eq!(g.iter().filter(|&&x| x < 128).count(), 128 * 64); }
}
