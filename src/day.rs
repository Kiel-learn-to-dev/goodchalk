//! Tính năng lúc dạy: giữ yên bút để nắn hình, căn dòng, xoay phần chọn, tấm che, khoanh đáp án, đồng hồ, đồ thị hàm số.
use super::*;
use bangphan::{dong, dothi, trucso, nan::{self, Hinh}};

/// Giữ yên bút chừng này giây ở cuối nét thì nét được nắn.
const YEN: f32 = 0.45;
/// Viết xong chừng này giây mà chưa viết tiếp thì dòng tự thẳng lại.
const NGHI: f32 = 0.9;
/// Nét đang được giữ: hình vừa nhận ra, chỗ bút lúc đó, và nét phấn khoác lên hình.
pub struct Nan { goc: Hinh, hinh: Hinh, tai: P, cu: Vec<Seg>, pub net: Vec<Seg> }
pub struct Dem { end: i64, all: u32, left: Option<f32>, p: Panel, shown: (i32, bool), knock: u8 }
pub struct Day {
    /// giữ yên bút để nắn hình; tự căn dòng sau khi viết
    pub giu: bool, pub tu: bool,
    pub nan: Option<Nan>, yen: (P, i64), thu: bool, moi: Option<(u32, u32, i64)>, /// tấm che: tung độ mép trên, theo bảng
    pub che: Option<f32>, pub dem: Option<Dem>, /// đang chỉnh hệ trục, và hệ trục nào
    pub chinh: bool, pub truc: Option<u32>,
}
fn day_conf() -> PathBuf { conf().with_file_name("BangPhan-day.txt") }
impl Default for Day { fn default() -> Self { let t = std::fs::read_to_string(day_conf()).unwrap_or_default(); let mut v = t.split_whitespace().map(|x| x == "1"); Day { giu: v.next().unwrap_or(true), tu: v.next().unwrap_or(false), nan: None, yen: ([0.0; 2], 0), thu: true, moi: None, che: None, dem: None, chinh: false, truc: None } } }
impl Day { fn save(&self) { let _ = std::fs::write(day_conf(), format!("{} {}", self.giu as u8, self.tu as u8)); } }

impl App {
    fn sec(&self, t: i64) -> f32 { ((qpc() - t) as f64 / self.freq) as f32 }
    /// Việc theo giờ. Trả về số mili giây tới lần cần gọi lại; không có việc thì vòng lặp cứ ngủ.
    pub(super) unsafe fn tick(&mut self) -> Result<u32> {
        if self.bench.is_some() { return Ok(u32::MAX); } let mut w = u32::MAX; let ms = |s: f32| (s * 1000.0).ceil().max(1.0) as u32;
        if matches!(self.drag, Drag::Ink(_, _, _, None)) && self.d.giu && !self.d.thu { let t = self.sec(self.d.yen.1); if t >= YEN { self.d.thu = true; self.nan_thu(); } else { w = w.min(ms(YEN - t)); } }
        if let Some((page, id, t0)) = self.d.moi { if matches!(self.drag, Drag::None) { let t = self.sec(t0); if t >= NGHI { self.d.moi = None; if page == self.l.pages[self.p].0 && self.tool == Tool::Pen { self.tu_can(id); } } else { w = w.min(ms(NGHI - t)); } } }
        let now = qpc(); let mut hit = false;
        if let Some(q) = &mut self.d.dem { if q.left.is_none() {
            let r = ((q.end - now) as f64 / self.freq) as f32; let key = (r.max(0.0).ceil() as i32, false); if key != q.shown { q.shown = key; self.dirty = true; self.bar_dirty = true; }
            if r > 0.0 { w = w.min(ms((r - (r.ceil() - 1.0)).min(1.0) + 0.002)); }
            // hết giờ: ba tiếng gõ phấn
            else if q.knock < 6 { let due = q.knock as f32 * 0.16; if -r >= due { q.knock += 1; hit = true; w = w.min(1); } else { w = w.min(ms(due + r)); } }
        } }
        if hit { let k = self.d.dem.as_ref().map_or(0, |q| q.knock); if let Some(s) = &self.snd { s.send(if k % 2 == 1 { Cmd::Touch(0, 1.0, 0.5, 5.0) } else { Cmd::Lift }); } }
        Ok(w)
    }
    /// Bút vừa đặt xuống bảng.
    pub(super) fn yen_moi(&mut self, p: P) { self.d.nan = None; self.d.yen = (p, qpc()); self.d.thu = false; self.d.moi = None; }
    /// Bút đang chạy. Trả về `true` nếu nét đã nắn và đang được kéo chỉnh.
    pub(super) fn yen_chay(&mut self, w: P) -> bool {
        let (dead, near) = (self.px(7.0), self.px(14.0));
        if let Some(n) = &mut self.d.nan {
            if dist(n.tai, w) > dead { let mut h = n.goc.keo(n.tai, w); if let Hinh::Line(_, b) | Hinh::Arrow(_, b) = &mut h { if let Some(k) = dung::near(&self.b, *b, near) { *b = k; } } n.net = nan::khoac(&n.cu, &h.path()); n.hinh = h; } self.dirty = true; return true;
        }
        if dist(self.d.yen.0, w) > self.px(5.0) { self.d.yen = (w, qpc()); self.d.thu = false; } false
    }
    fn nan_thu(&mut self) {
        let Drag::Ink(b, s, ..) = &self.drag else { return }; let mut cu = s.clone(); cu.extend(b.tail()); let raw = nan::duong(&cu); let d = nan::diag(&raw); if d < 60.0 { return; }
        let Some(mut h) = nan::nhan(&raw) else { return }; let near = self.px(14.0);
        match &mut h { Hinh::Line(a, b) | Hinh::Arrow(a, b) => for q in [a, b] { if let Some(k) = dung::near(&self.b, *q, near) { *q = k; } }, _ => if d < 90.0 { return; } }
        self.d.nan = Some(Nan { goc: h.clone(), tai: self.d.yen.0, net: nan::khoac(&cu, &h.path()), cu, hinh: h }); self.dirty = true;
    }
    /// Nét vừa vào bảng: nếu đang nắn thì thay bằng hình, Ctrl+Z một lần là lấy lại nét tay.
    pub(super) fn net_xong(&mut self, id: u32) {
        if let Some(n) = self.d.nan.take() { let t = n.hinh.ten(); let (_, r) = self.b.thay(vec![(id, n.net)]); self.redraw(&r); self.note = format!("Đã nắn thành {t}. Ctrl+Z: nét cũ"); self.hud_dirty = true; }
        else if self.d.tu { self.d.moi = Some((self.l.pages[self.p].0, id, qpc())); }
    }
    fn tu_can(&mut self, id: u32) {
        let Some(s) = self.b.strokes.get(id as usize).filter(|s| s.alive) else { return }; let r = Rect { x0: -1e4, y0: s.bbox.y0 - 120.0, x1: 1e5, y1: s.bbox.y1 + 120.0 }; let mut v = vec![]; self.b.query(&r, &mut v);
        let m = dong::can(&self.b, &v, false, Some(id)); if m.is_empty() || m.iter().any(|(_, c)| c.d[1].abs() > 24.0 || c.a.abs() > 0.2) { return; }
        let (_, r) = self.b.doi(&m); self.b.gop(); self.redraw(&r); unsafe { self.flush(); } self.thumb_dirty = true; self.last_edit = qpc();
    }
    /// Các nút gọn gàng trên phần đang chọn.
    pub(super) unsafe fn gon_chon(&mut self, k: u8) -> Result<()> {
        let ids = std::mem::take(&mut self.sel); let b = &self.b;
        let (m, no) = match k { 0 => (dong::can(b, &ids, true, None), "Chữ đã thẳng hàng"), 1 => (dong::thang_bang(b, &ids), "Cần ít nhất hai dòng có dấu ="), 2 => (dong::thang_le(b, &ids), "Các dòng đã thẳng lề"), _ => (vec![], "Không có hình cần nắn") };
        let (new, r, off) = if k < 3 { let off: Vec<u32> = m.iter().map(|q| q.0).collect(); let (n, r) = self.b.doi(&m); (n, r, off) } else {
            let v: Vec<u32> = ids.iter().copied().filter(|&i| { let s = &b.strokes[i as usize]; s.alive && s.img == NONE && s.kind != TO && b.node_of(i).is_none() }).collect(); let h = nan::gon(&v.iter().map(|&i| nan::duong(b.net(i))).collect::<Vec<_>>());
            let q: Vec<(u32, Vec<Seg>)> = v.iter().zip(h).filter_map(|(&i, h)| h.map(|h| (i, nan::khoac(b.net(i), &h.path())))).collect(); let off: Vec<u32> = q.iter().map(|q| q.0).collect(); let (n, r) = self.b.thay(q); (n, r, off) };
        self.note = if new.is_empty() { no.into() } else { "Đã chỉnh. Ctrl+Z: như cũ".into() };
        self.sel = ids.into_iter().filter(|i| !off.contains(i)).chain(new).collect(); self.redraw(&r); self.open_strip()
    }
    /// Núm xoay phía trên khung chọn, sát thanh công cụ thì xuống dưới.
    pub(super) fn num_xoay(&self) -> P { let b = self.b.bounds(&self.sel); let y = b.y0 - self.px(40.0); [(b.x0 + b.x1) / 2.0, if self.screen([0.0, y])[1] < self.top() + 12.0 * self.s { b.y1 + self.px(40.0) } else { y }] }
    pub(super) fn xoay_anh(&self, c: P, a: f32, overs: &mut Vec<Over>, imgs: &mut Vec<(u32, Rect, View, f32)>) {
        // hình sống dựng lại từng nút, nên chữ và tên điểm vẫn đứng thẳng trong lúc xoay
        let m = dong::Cung { c, a, d: [0.0; 2] }; let g0 = &self.b.geo; let mut roi: Vec<u32> = self.ten.iter().flat_map(|t| t.ids.iter().copied()).collect();
        if self.sel.iter().any(|&i| self.b.node_of(i).is_some()) || !self.ten.is_empty() { let (g1, d) = self.b.xoay_thu(&self.sel, &m); Self::nodes(&g1, |i| d[i], self.v, overs); roi.extend(g0.n.iter().zip(&d).filter(|(n, d)| **d && n.item != NONE).map(|(n, _)| n.item)); self.ten_ve(&bangphan::ten::dat(&self.b, &self.ten, g0, &g1, &d, &m, &self.sel), overs); }
        let (g, im) = self.groups(self.sel.iter().copied().filter(|i| !roi.contains(i))); for (mut s, c, k) in g { for q in &mut s { q.a = m.at(q.a); q.b = m.at(q.b); } overs.push((s, c, k, self.v)); }
        for (i, r) in im { let (w, h) = ((r.x1 - r.x0) / 2.0, (r.y1 - r.y0) / 2.0); let q = m.at([r.x0 + w, r.y0 + h]); imgs.push((i, Rect { x0: q[0] - w, y0: q[1] - h, x1: q[0] + w, y1: q[1] + h }, self.v, a)); }
    }
    // ---- tên điểm viết tay đi theo hình ----
    /// Vừa nhấc một hình lên để kéo: nhấc luôn những chữ thuộc về hình đó.
    pub(super) fn ten_nhac(&mut self) { let t = match &self.drag { Drag::Geo { g0, dirty, .. } | Drag::Truc { g0, dirty, .. } => bangphan::ten::tim(&self.b, g0, dirty, &[]), _ => return }; for &i in t.iter().flat_map(|t| &t.ids) { let r = self.b.hide(i); self.g.invalidate(&r, self.v.zoom); } self.ten = t; }
    fn ten_ve(&self, v: &[dong::Cung], overs: &mut Vec<Over>) { for (t, m) in self.ten.iter().zip(v) { for (mut s, c, k) in self.groups(t.ids.iter().copied()).0 { for q in &mut s { q.a = m.at(q.a); q.b = m.at(q.b); } overs.push((s, c, k, self.v)); } } }
    pub(super) fn ten_anh(&self, g0: &Geo, g: &Geo, d: &[bool], overs: &mut Vec<Over>) { self.ten_ve(&bangphan::ten::dat(&self.b, &self.ten, g0, g, d, &dong::Cung { c: [0.0; 2], a: 0.0, d: [0.0; 2] }, &[]), overs) }
    /// Đặt chữ xuống chỗ mới, cùng bước hoàn tác với hình. `g` trống là hình không đổi.
    pub(super) fn ten_ha(&mut self, t: &[bangphan::ten::Ten], g: Option<(&Geo, &Geo, &[bool])>, op: &mut Op) {
        for i in t.iter().flat_map(|t| &t.ids) { let r = self.b.show(*i); self.g.invalidate(&r, self.v.zoom); } let Some((g0, g, d)) = g else { return };
        let v = bangphan::ten::dat(&self.b, t, g0, g, d, &dong::Cung { c: [0.0; 2], a: 0.0, d: [0.0; 2] }, &[]); let r = self.b.doi_ten(t, &v, op).1; self.redraw(&r);
    }
    /// Khoanh đáp án: chạm thì vòng ôm lấy chữ dưới bút, kéo thì vòng ôm cả vùng kéo.
    pub(super) unsafe fn khoanh(&mut self, a: P, b: P) -> Result<()> {
        let (mut c, mut r) = (b, [25.0, 23.0]);
        if dist(a, b) > self.px(18.0) { c = [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0]; r = [((a[0] - b[0]).abs() / 2.0).max(16.0), ((a[1] - b[1]).abs() / 2.0).max(16.0)]; }
        else { let mut o = vec![]; self.b.query(&Rect { x0: b[0] - 22.0, y0: b[1] - 22.0, x1: b[0] + 22.0, y1: b[1] + 22.0 }, &mut o); let mut k = Rect::EMPTY; for i in o { let s = &self.b.strokes[i as usize]; let q = s.bbox; if s.alive && s.img == NONE && s.kind != TO && q.x1 - q.x0 < 75.0 && q.y1 - q.y0 < 80.0 { k.join(&q); } }
            if !k.is_empty() && k.x1 - k.x0 < 130.0 { c = [(k.x0 + k.x1) / 2.0, (k.y0 + k.y1) / 2.0]; r = [((k.x1 - k.x0) * 0.62 + 6.0).max(23.0), ((k.y1 - k.y0) * 0.62 + 6.0).max(23.0)]; } }
        let q = self.pen(); let n = ((r[0] + r[1]) * 0.55) as i32 + 24; let pt = |i: i32| { let t = i as f32 / n as f32; let a = -2.1 + t * (std::f32::consts::TAU + 0.45); let k = 0.97 + 0.07 * t + 0.012 * (a * 2.0 + 0.6).sin(); Pt { x: c[0] + r[0] * k * a.cos(), y: c[1] + r[1] * k * a.sin(), p: 0.45 + 0.2 * (t * 3.1).sin() } };
        let mut bd = Builder::new(q.base, q.feel, pt(0)); let mut s = vec![]; for i in 1..=n { bd.push(pt(i), &mut s); } s.push(bd.tail());
        let id = self.b.add(q.color, q.feel.kind, &s); self.g.commit(&self.b, id, &self.v)?; self.grow(); if let Some(d) = &self.snd { d.send(Cmd::Auto(q.feel.kind, (r[0] + r[1]) * 3.3 * bangphan::sound::MM)); } Ok(())
    }
    // ---- tấm che ----
    pub(super) fn bat_che(&mut self) { self.d.che = if self.d.che.is_some() { None } else { Some(self.world(0.0, self.top() + (self.g.h as f32 - self.top()) * 0.35)[1]) }; }
    /// Bút chạm vào tấm che: trả về khoảng từ mép tấm tới bút.
    pub(super) fn cham_che(&self, i: &In) -> Option<f32> { let y = self.screen([0.0, self.d.che?])[1].max(self.top()); (i.y > y - 14.0 * self.s).then(|| i.y - y) }
    pub(super) unsafe fn ve_che(&self, p: &Paint, f: &windows::Win32::Graphics::DirectWrite::IDWriteTextFormat) {
        let Some(y) = self.d.che else { return }; let s = self.s; let (l, w, h) = (self.left(), self.g.w as f32, self.g.h as f32); let y = self.screen([0.0, y])[1].max(self.top()); if y > h { return; }
        p.round([l, y - 4.0 * s, w, y], 0.0, [0.0, 0.0, 0.0, 0.18]); p.round([l, y, w, h], 0.0, [0.16, 0.18, 0.2, 1.0]); p.round([l, y, w, y + 3.0 * s], 0.0, [0.62, 0.65, 0.68, 1.0]);
        let c = (l + w) / 2.0; for d in [8.0, 13.0] { p.round([c - 26.0 * s, y + d * s, c + 26.0 * s, y + (d + 2.0) * s], 1.0, [0.62, 0.65, 0.68, 1.0]); } p.text("Kéo xuống để mở dần", f, [l, y + 20.0 * s, w, y + 40.0 * s], [0.72, 0.75, 0.78, 1.0]);
    }
    // ---- đồng hồ ----
    pub(super) unsafe fn hen(&mut self, sec: u32) -> Result<()> { let s = self.s; self.d.dem = Some(Dem { end: qpc() + (sec as f64 * self.freq) as i64, all: sec, left: None, p: self.g.panel(176.0 * s, 50.0 * s)?, shown: (-1, false), knock: 0 }); self.bar_dirty = true; Ok(()) }
    pub(super) fn cho_dem(&self) -> Option<(f32, f32)> { self.d.dem.as_ref().map(|q| (self.g.w as f32 - q.p.w - 14.0 * self.s, self.top() + 12.0 * self.s)) }
    pub(super) fn anh_dem(&self) -> Option<Quad> { let (x, y) = self.cho_dem()?; Some(self.d.dem.as_ref()?.p.at(x.floor(), y.floor())) }
    /// Chạm số giờ để dừng hoặc chạy tiếp, chạm dấu nhân để cất.
    pub(super) fn cham_dem(&mut self, i: &In) -> bool {
        let Some((x, y)) = self.cho_dem() else { return false }; let q = self.d.dem.as_mut().unwrap(); if i.x < x || i.y < y || i.y > y + q.p.h || i.x > x + q.p.w { return false; } self.dirty = true; self.bar_dirty = true;
        let now = qpc(); if i.x > x + q.p.w - 44.0 * self.s || (q.left.is_none() && q.end <= now) { self.d.dem = None; return true; }
        match q.left.take() { Some(r) => q.end = now + (r as f64 * self.freq) as i64, None => { q.left = Some(((q.end - now) as f64 / self.freq) as f32); } } true
    }
    pub(super) unsafe fn ve_dem(&self) -> Result<()> {
        let Some(q) = &self.d.dem else { return Ok(()) }; let s = self.s; let r = q.left.unwrap_or(((q.end - qpc()) as f64 / self.freq) as f32).max(0.0).ceil() as u32; let (w, h) = (q.p.w, q.p.h); let (big, mid) = (self.g.font(26.0 * s, false)?, self.g.font(17.0 * s, false)?);
        let c = if r <= 10 { [0.78, 0.12, 0.1, 1.0] } else { TXT }; self.g.draw(&q.p, |p| {
            p.round([0.0, 0.0, w, h], 4.0 * s, [0.6, 0.62, 0.65, 1.0]); p.round([1.0, 1.0, w - 1.0, h - 1.0], 3.5 * s, BAR); let e = 2.0 + (w - 4.0) * r as f32 / q.all.max(1) as f32; p.round([2.0, h - 4.0 * s, e, h - 2.0], 0.0, if r <= 10 { c } else { ACC });
            if r == 0 { p.text("Hết giờ", &mid, [48.0 * s, 13.0 * s, w, h], c); } else { p.text(&format!("{}:{:02}", r / 60, r % 60), &big, [50.0 * s, 6.0 * s, w, h], c); }
            let (x, y) = (26.0 * s, 24.0 * s); if q.left.is_some() { p.fan(&[[x - 5.0 * s, y - 8.0 * s], [x + 9.0 * s, y], [x - 5.0 * s, y + 8.0 * s]], ACC); } else if r > 0 { for d in [-5.0, 3.0] { p.round([x + d * s, y - 7.0 * s, x + (d + 3.5) * s, y + 7.0 * s], 0.5, SUB); } } else { p.ring(x, y, 9.0 * s, 1.6 * s, c); p.poly(&[[x, y - 5.0 * s], [x, y], [x + 4.0 * s, y]], 1.6 * s, c); }
            let (x, y) = (w - 22.0 * s, 24.0 * s); let k = 5.5 * s; p.poly(&[[x - k, y - k], [x + k, y + k]], 1.6 * s, SUB); p.poly(&[[x + k, y - k], [x - k, y + k]], 1.6 * s, SUB);
        })
    }
    // ---- đồ thị ----
    /// Tâm của một chỗ trống cỡ `z` trên phần bảng đang nhìn; hết chỗ thì xuống dưới bài và cuộn tới đó.
    pub(super) fn cho_trong(&mut self, z: P) -> P {
        let (a, b) = (self.world(self.left(), self.top()), self.world(self.g.w as f32, self.g.h as f32 - self.hud.h)); let x0 = a[0].max(0.0); let (w, h) = (b[0].min(PAGE_W) - x0, b[1] - a[1]);
        let free = |c: P| { let r = Rect { x0: c[0] - z[0] / 2.0 - 25.0, y0: c[1] - z[1] / 2.0 - 20.0, x1: c[0] + z[0] / 2.0 + 25.0, y1: c[1] + z[1] / 2.0 + 20.0 }; let mut o = vec![]; self.b.query(&r, &mut o); r.x0 > 30.0 && r.x1 < PAGE_W - 30.0 && r.y0 > a[1] - 1.0 && r.y1 < b[1] + 1.0 && o.iter().all(|&i| self.b.strokes[i as usize].kind == NEN) };
        for fy in [0.5, 0.42, 0.58, 0.35, 0.65, 0.25, 0.75] { for fx in [0.5, 0.7, 0.3, 0.8, 0.2, 0.62, 0.38] { let c = [x0 + w * fx, a[1] + h * fy]; if free(c) { return c; } } }
        let y = self.b.strokes.iter().filter(|s| s.alive && s.kind != NEN).map(|s| s.bbox.y1).fold(0.0, f32::max) + 80.0; self.glide_y = (y - 50.0) * self.v.zoom - self.v.oy - self.top(); [PAGE_W / 2.0, y + z[1] / 2.0]
    }
    fn doc_ham(t: &str) -> std::result::Result<Vec<(dothi::Ham, dothi::KhaoSat)>, String> {
        let l: Vec<&str> = t.lines().map(str::trim).filter(|l| !l.is_empty()).collect(); if l.is_empty() { return Err("Nhập hàm số, ví dụ y = x^2 - 2x".into()); }
        l.iter().enumerate().map(|(i, t)| dothi::doc(t).map(|h| { let k = h.khao_sat(); (h, k) }).map_err(|e| if l.len() > 1 { format!("Dòng {}: {e}", i + 1) } else { let mut c = e.chars(); c.next().map_or(String::new(), |a| a.to_uppercase().collect::<String>() + c.as_str()) })).collect()
    }
    pub(super) unsafe fn ham_ve(&mut self, t: &str) -> Result<Option<String>> {
        let v = match Self::doc_ham(t) { Ok(v) => v, Err(e) => return Ok(Some(e)) }; let pen = self.pen(); let mut g = (*self.b.geo).clone(); let n0 = g.n.len(); let line = self.geo_line(); let old = self.axes_seen();
        let ax = match old { Some(a) => a, None => {
            let (f, st) = dothi::khung(&v); let k = (55.0f64).min(1210.0 / (f[1] - f[0])).min(880.0 / (f[3] - f[2])); let f = f.map(|x| (x * k) as f32); let c = self.cho_trong([f[1] - f[0], f[3] - f[2]]); let grid = |x: f32| (x / 55.0).round() * 55.0;
            let o = [grid(c[0] - (f[0] + f[1]) / 2.0), grid(c[1] + (f[2] + f[3]) / 2.0)]; axes_at(&mut g, Snap::New(K::Free, [0; 4], o), [f[0], -f[3]], [f[1], -f[2]], k as f32, [st[0] as f32, st[1] as f32], pen) } };
        let mut ids = vec![]; for l in t.lines().map(str::trim).filter(|l| !l.is_empty()) { ids.extend(g.func(ax, l, line, pen).unwrap_or_default()); }
        let pos = g.eval(); let mut s = vec![]; let mut hut = false; for &i in &ids { let k = s.len(); g.build(i, &pos, &mut s); if s.len() == k && g.n[i as usize].f[0] == 0.0 { hut = true; } }
        let mm = s.iter().map(|q| dist(q.a, q.b)).sum::<f32>() * bangphan::sound::MM; let d: Vec<bool> = (0..g.n.len()).map(|i| i >= n0 || ids.contains(&(i as u32))).collect(); let r = self.b.set_geo(g, &d, Op::default());
        // hàm vừa vẽ được điền sẵn cho bảng biến thiên
        if let Some(l) = t.lines().find(|l| !l.trim().is_empty()) { self.typed.insert(Ask::Bien, l.into()); } self.typed.remove(&Ask::Ham); self.d.truc = Some(ax); self.xong_ve(&r, mm);
        self.note = if hut { "Đồ thị nằm ngoài khung. Bấm Chỉnh trục, Vừa khung" } else { "Chỉnh trục: dời gốc O, phóng to, đổi khoảng x, y" }.into(); self.hud_dirty = true; Ok(None)
    }
    // ---- chỉnh hệ trục ----
    /// Hệ trục đang được chỉnh: cái chạm gần nhất, không thì cái đang thấy trên màn.
    fn truc_nay(&self) -> Option<u32> { let g = &self.b.geo; self.d.truc.filter(|&a| g.n.get(a as usize).is_some_and(|n| n.k == K::Axes && n.vis)).filter(|&a| { let f = g.frame(a, &g.eval()); let (p, q) = (self.world(self.left(), self.top()), self.world(self.g.w as f32, self.g.h as f32)); f[2] > p[0] && f[0] < q[0] && f[3] > p[1] && f[1] < q[1] }).or_else(|| self.axes_seen()) }
    /// Các núm: 1 gốc O, 2 trái, 3 trên, 4 phải, 5 dưới, 6 góc phóng to.
    fn num_truc(&self, g: &Geo, ax: u32) -> [P; 6] { let pos = g.eval(); let f = g.frame(ax, &pos); let m = self.px(16.0); // khung to hơn màn thì núm vẫn nằm trong tầm tay
        let e = 22.0 * self.s; let (lo, hi) = (self.world(self.left() + e, self.top() + e), self.world(self.g.w as f32 - e, self.g.h as f32 - 26.0 * self.s - e)); let kep = |p: P| [p[0].max(lo[0]).min(hi[0].max(lo[0])), p[1].max(lo[1]).min(hi[1].max(lo[1]))]; let (a, b) = (kep([f[0] - m, f[1] - m]), kep([f[2] + m, f[3] + m])); let c = [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0];
        [pos[ax as usize], [a[0], c[1]], [c[0], a[1]], [b[0], c[1]], [c[0], b[1]], b] }
    pub(super) unsafe fn truc_cham(&mut self, w: P) -> Result<()> {
        let g = self.b.geo.clone(); let pos = g.eval(); let near = |ax: u32| self.num_truc(&g, ax).iter().enumerate().map(|(i, p)| (dist(*p, w), i as u8 + 1)).filter(|d| d.0 < self.px(24.0)).min_by(|a, b| a.0.total_cmp(&b.0)).map(|d| (ax, d.1));
        let Some((ax, h)) = self.truc_nay().and_then(near).or_else(|| g.axes_at(&pos, w).map(|a| (a, 0))) else { self.note = "Bấm vào hệ trục cần chỉnh".into(); self.hud_dirty = true; return Ok(()) };
        self.d.truc = Some(ax); let f = g.frame(ax, &pos); let mut t = (*g).clone(); let dirty = t.set_axes(ax, pos[ax as usize], f, g.n[ax as usize].f[0], g.steps(ax)); for (n, d) in g.n.iter().zip(&dirty) { if *d && n.item != NONE { let r = self.b.hide(n.item); self.g.invalidate(&r, self.v.zoom); } }
        self.drag = Drag::Truc { g0: (*g).clone(), g: t, ax, h, from: w, dirty, moved: false }; Ok(())
    }
    pub(super) fn truc_keo(&mut self, w: P) {
        let z = self.px(9.0); let gap = self.px(26.0); let Drag::Truc { g0, g, ax, h, from, moved, .. } = &mut self.drag else { return }; let d = [w[0] - from[0], w[1] - from[1]]; if d[0].hypot(d[1]) > z * 0.4 { *moved = true; } if !*moved { return; }
        let pos = g0.eval(); let mut f = g0.frame(*ax, &pos); let mut o = pos[*ax as usize]; let mut u = g0.n[*ax as usize].f[0]; let st = g0.steps(*ax);
        // gốc O bắt nhẹ vào dòng kẻ của bảng
        let line = |x: f32| { let q = (x / 55.0).round() * 55.0; if (q - x).abs() < z { q } else { x } };
        match *h {
            0 => { let q = [line(o[0] + d[0]), line(o[1] + d[1])]; for i in 0..4 { f[i] += q[i % 2] - o[i % 2]; } o = q; }
            1 => for i in 0..2 { let (a, b) = (f[i] + gap, f[i + 2] - gap); if a < b { o[i] = line(o[i] + d[i]).clamp(a, b); } },
            2 | 3 => { let i = *h as usize - 2; f[i] = (f[i] + d[i]).min(o[i] - gap); } 4 | 5 => { let i = *h as usize - 4; f[i + 2] = (f[i + 2] + d[i]).max(o[i] + gap); }
            _ => { let e = [f[2] - f[0], f[3] - f[1]]; let k = (1.0 + (d[0] * e[0] + d[1] * e[1]) / (e[0] * e[0] + e[1] * e[1])).clamp(14.0 / u, 240.0 / u); let c = [f[0], f[1]]; for i in 0..4 { f[i] = c[i % 2] + (f[i] - c[i % 2]) * k; } for i in 0..2 { o[i] = c[i] + (o[i] - c[i]) * k; } u *= k; }
        }
        let mut t = g0.clone(); t.set_axes(*ax, o, f, u, st); *g = t;
    }
    /// Đặt hệ trục vào khoảng `r` (tính theo vạch), giữ gốc O gần chỗ cũ mà không tràn khỏi bảng.
    fn truc_dat(&mut self, ax: u32, r: [f32; 4], st: P, u: f32) {
        let mut g = (*self.b.geo).clone(); let pos = g.eval(); let mut o = pos[ax as usize]; let u = u.min((PAGE_W - 60.0) / (r[1] - r[0])).min(2400.0 / (r[3] - r[2])); let mut f = [o[0] + r[0] * u, o[1] - r[3] * u, o[0] + r[1] * u, o[1] - r[2] * u];
        let dx = if f[0] < 30.0 { 30.0 - f[0] } else if f[2] > PAGE_W - 30.0 { PAGE_W - 30.0 - f[2] } else { 0.0 }; let dy = (30.0 - f[1]).max(0.0); for i in 0..2 { f[2 * i] += dx; f[2 * i + 1] += dy; } o = [o[0] + dx, o[1] + dy];
        let g0 = (*self.b.geo).clone(); let d = g.set_axes(ax, o, f, u, st); let t = bangphan::ten::tim(&self.b, &g0, &d, &[]); let mut op = Op::default(); self.ten_ha(&t, Some((&g0, &g, &d)), &mut op); let r = self.b.set_geo(g, &d, op); self.redraw(&r); self.d.truc = Some(ax);
    }
    unsafe fn truc_nut(&mut self, k: u8) -> Result<()> {
        if k == 0 { self.d.chinh = !self.d.chinh; self.got.clear(); if self.d.chinh && self.truc_nay().is_none() { self.d.chinh = false; self.note = "Chưa có hệ trục".into(); } return self.open_strip(); }
        let Some(ax) = self.truc_nay() else { self.note = "Chưa có hệ trục".into(); return Ok(()) }; let g = self.b.geo.clone(); let pos = g.eval(); let (f, o, u, mut st) = (g.frame(ax, &pos), pos[ax as usize], g.n[ax as usize].f[0], g.steps(ax)); let r = [(f[0] - o[0]) / u, (f[2] - o[0]) / u, (o[1] - f[3]) / u, (o[1] - f[1]) / u];
        match k {
            1 | 2 => { let q = (u * if k == 1 { 1.2 } else { 1.0 / 1.2 }).clamp(14.0, 240.0); self.truc_dat(ax, r, st, q); }
            3..=6 => { let i = (k as usize - 3) / 2; let up = k % 2 == 0; let p = 10f32.powf((st[i] * 1.0001).log10().floor()); let m = (st[i] / p).round() as i32; st[i] = if i == 0 && dothi::theo_pi(st[0]).is_some_and(|k| up || k % 2 == 0) { st[0] * if up { 2.0 } else { 0.5 } } else { p * if up { match m { 1 => 2.0, 2..=4 => 5.0, _ => 10.0 } } else { match m { 1 => 0.5, 2 => 1.0, 3..=5 => 2.0, _ => 5.0 } } }; if i == 1 || dothi::theo_pi(st[0]).is_none() { st[i] = format!("{:.4}", st[i]).parse().unwrap_or(1.0f32).clamp(0.01, 100000.0); } self.truc_dat(ax, r, st, u); }
            7 => { let so = |v: f32| format!("{}", (v * 1e4).round() / 1e4).replace('.', ","); let l = |a: f32, b: f32, s: f32| format!("{}; {}; {}", so(((a + 0.3).ceil() * s).min(0.0)), so(((b - 0.72).floor() * s).max(0.0)), so(s)); let lx = match dothi::theo_pi(st[0]) { Some(k) => format!("{}; {}; {}", dothi::viet_pi(((r[0] + 0.3).ceil() as i32).min(0) * k), dothi::viet_pi(((r[1] - 0.72).floor() as i32).max(0) * k), dothi::viet_pi(k)), None => l(r[0], r[1], st[0]) }; let t = format!("x: {}\ny: {}", lx, l(r[2], r[3], st[1])); return self.ask(Ask::Khung, "Khoảng x, y: từ; đến; độ chia", "Ví dụ x: -2; 6; 1 hoặc x: -2π; 2π; π/2. Ctrl+Enter: vẽ", &t); }
            _ => { let mut t: Vec<u32> = g.n.iter().filter(|n| n.k == K::Func && n.vis && n.i[0] == ax).map(|n| n.i[1]).collect(); t.dedup(); let v: Vec<_> = t.iter().filter_map(|i| dothi::nho(&g.tx[*i as usize])).map(|q| (*q).clone()).collect(); if v.is_empty() { self.note = "Hệ trục chưa có đồ thị hàm số".into(); return Ok(()); } let (r, st) = dothi::khung(&v); self.truc_dat(ax, r.map(|x| x as f32), [st[0] as f32, st[1] as f32], u.max(40.0)); }
        }
        Ok(())
    }
    pub(super) unsafe fn khung_dat(&mut self, t: &str) -> Result<Option<String>> {
        let (r, st) = match dothi::doc_khung(t) { Ok(q) => q, Err(e) => return Ok(Some(e)) }; let Some(ax) = self.truc_nay() else { return Ok(Some("Hệ trục nằm ngoài màn hình".into())) }; let st = [st[0] as f32, st[1] as f32]; let r = [r[0] as f32 / st[0] - 0.5, r[1] as f32 / st[0] + 0.95, r[2] as f32 / st[1] - 0.5, r[3] as f32 / st[1] + 0.95];
        let u = self.b.geo.n[ax as usize].f[0]; self.truc_dat(ax, r, st, u); self.typed.remove(&Ask::Khung); self.flush(); self.thumb_dirty = true; self.last_edit = qpc(); self.entry = None; self.bar_dirty = true; Ok(None)
    }
    pub(super) unsafe fn ve_truc(&self, p: &Paint) {
        if !self.d.chinh || self.tool != Tool::Plot { return; } let (g, ax, cur) = match &self.drag { Drag::Truc { g, ax, h, .. } => (g, Some(*ax), *h), _ => (&*self.b.geo, self.truc_nay(), 255) }; let Some(ax) = ax else { return }; let s = self.s; let f = g.frame(ax, &g.eval()); let (a, b) = (self.screen([f[0], f[1]]), self.screen([f[2], f[3]])); let m = 16.0 * s;
        p.frame([a[0] - m, a[1] - m, b[0] + m, b[1] + m], 1.2 * s, [0.45, 0.75, 1.0, 0.9]);
        for (i, q) in self.num_truc(g, ax).iter().enumerate() { let q = self.screen(*q); let on = cur == i as u8 + 1; let (w, h) = if i == 2 || i == 4 { (13.0 * s, 4.5 * s) } else { (4.5 * s, 13.0 * s) };
            if i == 0 { p.ring(q[0], q[1], 13.0 * s, 2.4 * s, ACC); p.ring(q[0], q[1], 15.0 * s, 1.4 * s, [1.0; 4]); } else if i == 5 { p.dot(q[0], q[1], 9.0 * s, [1.0; 4]); p.ring(q[0], q[1], 9.0 * s, 2.0 * s, ACC); } else { p.round([q[0] - w - 1.5 * s, q[1] - h - 1.5 * s, q[0] + w + 1.5 * s, q[1] + h + 1.5 * s], 5.0 * s, ACC); p.round([q[0] - w, q[1] - h, q[0] + w, q[1] + h], 4.0 * s, if on { ACC } else { [1.0; 4] }); } }
    }
    pub(super) unsafe fn bang_ve(&mut self, t: &str) -> Result<Option<String>> {
        let v = match Self::doc_ham(t) { Ok(v) => v, Err(e) => return Ok(Some(e)) }; let (h, k) = &v[0]; let pen = self.pen(); let z = match dothi::bang(h, k, [0.0; 2], pen) { Ok(q) => q.1, Err(e) => return Ok(Some(e.into())) }; if z[0] > PAGE_W - 40.0 { return Ok(Some("Bảng quá dài. Thêm đoạn xét, ví dụ [0; 3]".into())); }
        let c = self.cho_trong(z); let Ok((s, _)) = dothi::bang(h, k, [c[0] - z[0] / 2.0, c[1] - z[1] / 2.0], pen) else { return Ok(None) }; let mm = s.iter().flatten().map(|q| dist(q.a, q.b)).sum::<f32>() * bangphan::sound::MM;
        let on: Vec<u32> = s.iter().map(|s| self.b.put(pen.color, pen.feel.kind, s, None)).collect(); let r = self.b.bounds(&on); self.b.push_op(Op { on, ..Default::default() }); self.xong_ve(&[r], mm); Ok(None)
    }
    pub(super) unsafe fn mot_ve(&mut self, t: &str) -> Result<Option<String>> {
        let v = match trucso::doc(t) { Ok(v) => v, Err(e) => return Ok(Some(e)) }; let pen = self.pen(); let z = trucso::ve(&v, [0.0; 2], pen).1; if z[0] > PAGE_W - 40.0 { return Ok(Some("Trục số quá dài".into())); }
        let c = self.cho_trong(z); let (s, _) = trucso::ve(&v, [c[0] - z[0] / 2.0, c[1] - z[1] / 2.0], pen); let mm = s.iter().flatten().map(|q| dist(q.a, q.b)).sum::<f32>() * bangphan::sound::MM;
        let on: Vec<u32> = s.iter().map(|s| self.b.put(pen.color, pen.feel.kind, s, None)).collect(); let r = self.b.bounds(&on); self.b.push_op(Op { on, ..Default::default() }); self.typed.remove(&Ask::Mot); self.xong_ve(&[r], mm); Ok(None)
    }
    unsafe fn xong_ve(&mut self, r: &[Rect], mm: f32) { if let Some(d) = &self.snd { d.send(Cmd::Auto(self.pen().feel.kind, mm.min(900.0))); } self.redraw(r); self.flush(); self.thumb_dirty = true; self.last_edit = qpc(); self.entry = None; self.bar_dirty = true; }

    pub(super) unsafe fn act_day(&mut self, a: Act) -> Result<()> {
        match a {
            Act::Neat(k) => return self.gon_chon(k), Act::Truc(k) => return self.truc_nut(k),
            Act::Hold => { self.d.giu = !self.d.giu; self.d.save(); self.note = if self.d.giu { "Tự nắn hình: bật. Vẽ xong giữ bút nửa giây" } else { "Tự nắn hình: tắt" }.into(); }
            Act::Line2 => { self.d.tu = !self.d.tu; self.d.save(); self.note = if self.d.tu { "Tự căn dòng: bật" } else { "Tự căn dòng: tắt" }.into(); }
            Act::Curtain => self.bat_che(), Act::Timer(m) => self.hen(m as u32 * 60)?,
            Act::Ham => return self.ask(Ask::Ham, "Hàm số (mỗi dòng một hàm số)", "Phím: / phân số, ^ số mũ, → ra khỏi ô. Xét trên đoạn: sin x [0; 2π]. Ctrl+Enter: vẽ", ""),
            Act::Mot => return self.ask(Ask::Mot, "Hệ bất phương trình một ẩn (mỗi dòng một bất phương trình)", "Ví dụ: 2x - 3 ≤ 5 hoặc 1 < x ≤ 3. Ctrl+Enter: vẽ", ""),
            Act::Bien => return self.ask(Ask::Bien, "Bảng biến thiên", "Phím: / phân số, ^ số mũ, → ra khỏi ô. Xét trên đoạn: x^2 [0; 3]. Enter: vẽ", ""),
            _ => {}
        }
        Ok(())
    }
}
/// Biểu tượng các nút của phần này.
pub(super) unsafe fn icon_day(p: &Paint, a: Act, x: f32, y: f32, k: f32, c: [f32; 4]) {
    let l = |v: &[P]| { let q: Vec<P> = v.iter().map(|q| [x + q[0] * k, y + q[1] * k]).collect(); p.poly(&q, 1.4 * k, c); }; let o = |a: f32, b: f32, r: f32| p.ring(x + a * k, y + b * k, r * k, 1.4 * k, c);
    match a {
        Act::Tool(Tool::Teach) => { l(&[[2., 3.], [18., 3.], [18., 13.], [2., 13.], [2., 3.]]); l(&[[10., 13.], [10., 17.5]]); l(&[[6., 17.5], [14., 17.5]]); l(&[[5., 9.5], [8., 7.], [11., 9.], [15., 6.]]); }
        Act::Neat(0) => { for t in [4., 10., 16.] { l(&[[2., t + 1.5], [18., t + 1.5]]); } for t in [4., 9., 14.] { l(&[[t, 1.5], [t, 4.]]); l(&[[t, 7.5], [t, 10.]]); } }
        Act::Neat(1) => { l(&[[10., 1.], [10., 4.]]); l(&[[10., 16.], [10., 19.]]); for t in [6., 9., 12.5, 15.5] { l(&[[10., t - 0.7], [16.5, t - 0.7]]); } l(&[[3., 7.], [7., 7.]]); l(&[[5., 13.5], [7., 13.5]]); }
        Act::Neat(2) => { l(&[[3., 2.], [3., 18.]]); for (t, e) in [(5., 17.), (10., 13.), (15., 16.)] { l(&[[6., t], [e, t]]); } }
        Act::Neat(_) => { l(&[[2., 8.], [4.5, 2.8], [6., 3.4], [9., 8.2], [5.5, 7.6], [2., 8.]]); l(&[[11., 18.], [15., 9.], [19., 18.], [11., 18.]]); l(&[[5., 12.], [5., 15.5], [8.5, 15.5]]); }
        Act::Hold => { l(&[[3., 16.], [15., 4.]]); o(15., 4., 3.0); l(&[[8., 17.], [17., 17.]]); }
        Act::Line2 => { l(&[[2., 15.], [18., 15.]]); l(&[[3., 11.], [5., 5.], [7., 11.]]); o(11., 9., 2.2); l(&[[17., 5.], [17., 11.]]); }
        Act::Curtain => { l(&[[2., 3.], [18., 3.], [18., 17.], [2., 17.], [2., 3.]]); for t in [10., 12.3, 14.6] { l(&[[2., t], [18., t]]); } }
        Act::Mark => { o(8., 10., 6.5); l(&[[5.5, 13.], [8., 6.5], [10.5, 13.]]); l(&[[6.5, 10.8], [9.5, 10.8]]); l(&[[16.5, 7.], [18.5, 7.]]); l(&[[16.5, 13.], [18.5, 13.]]); }
        Act::Timer(_) => { o(10., 11., 7.); l(&[[10., 7.], [10., 11.], [13., 12.5]]); l(&[[8., 1.8], [12., 1.8]]); }
        Act::Ham => { l(&[[1., 12.], [19., 12.]]); l(&[[10., 18.], [10., 2.]]); let v: Vec<P> = (0..=20).map(|i| { let t = i as f32 / 20.0 * 3.4 - 1.7; [10. + 4.6 * t, 11. - 3.2 * (t * t * t - 2.2 * t)] }).collect(); l(&v); }
        Act::Mot => { l(&[[1., 10.], [19., 10.]]); l(&[[16., 7.], [19., 10.], [16., 13.]]); l(&[[10., 5.], [8., 5.], [8., 15.], [10., 15.]]); for x in [2.5, 5.5] { l(&[[x + 1., 7.], [x - 1., 13.]]); } }
        Act::Truc(0) => { l(&[[2., 13.], [18., 13.]]); l(&[[7., 18.], [7., 2.]]); o(7., 13., 3.2); l(&[[12., 8.], [17., 3.]]); l(&[[13.5, 3.], [17., 3.], [17., 6.5]]); }
        Act::Truc(k @ (1 | 2)) => { o(8.5, 8.5, 6.); l(&[[13., 13.], [18., 18.]]); l(&[[5.5, 8.5], [11.5, 8.5]]); if k == 1 { l(&[[8.5, 5.5], [8.5, 11.5]]); } }
        Act::Truc(k @ 3..=6) => { let (y, out) = (k > 4, k % 2 == 1); for s in [-1.0f32, 1.0] { let (a, b): (f32, f32) = if out { (3.0, 8.5) } else { (8.5, 3.0) }; let e = b - (b - a).signum() * 3.0; let f = |u: f32, v: f32| if y { [10. + v, 10. + s * u] } else { [10. + s * u, 10. + v] }; l(&[f(a, 0.), f(b, 0.)]); l(&[f(e, -3.), f(b, 0.), f(e, 3.)]); } if y { l(&[[4., 10.], [16., 10.]]) } else { l(&[[10., 4.], [10., 16.]]) } }
        Act::Truc(7) => { l(&[[2., 5.], [2., 3.], [18., 3.], [18., 17.], [2., 17.], [2., 5.]]); for t in [7.5, 12.5] { l(&[[5., t], [7., t]]); l(&[[10., t], [15., t]]); } }
        Act::Truc(_) => { for q in [[[2., 6.], [2., 2.], [6., 2.]], [[14., 2.], [18., 2.], [18., 6.]], [[18., 14.], [18., 18.], [14., 18.]], [[6., 18.], [2., 18.], [2., 14.]]] { l(&q); } let v: Vec<P> = (0..=12).map(|i| { let t = i as f32 / 6.0 - 1.0; [10. + 5. * t, 14. - 9. * t * t] }).collect(); l(&v); }
        Act::Bien => { l(&[[1., 3.], [19., 3.], [19., 17.], [1., 17.], [1., 3.]]); l(&[[1., 7.5], [19., 7.5]]); l(&[[6., 3.], [6., 17.]]); l(&[[8., 15.], [12., 10.], [17., 15.]]); }
        _ => {}
    }
}
