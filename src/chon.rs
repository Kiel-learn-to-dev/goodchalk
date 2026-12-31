//! Nút Chọn: xoay trong mặt phẳng bảng, xoay hình khối, cắt ảnh. Kèm thanh cỡ tẩy, vẽ đoạn bằng hai lần chọn điểm, và lời nhắc hiện ngay cạnh bút.
use super::*;
use bangphan::{anh, nhan};

pub const KHUNG: u8 = 0; pub const XOAY: u8 = 1; pub const KHOI: u8 = 2; pub const CAT: u8 = 3;
const TAY: [f32; 2] = [5.0, 70.0];
pub struct Chon { pub kieu: u8, /// cỡ vòng tẩy, chưa nhân tỉ lệ màn hình
    pub tay: f32, /// điểm đầu của đoạn đang vẽ bằng cách chọn hai điểm, và chỗ bút đang đứng
    pub dau: Option<P>, pub tro: P, /// lời nhắc cạnh bút: các dòng, chỗ trên màn hình, lúc hiện
    pub bao: Option<(Vec<String>, P, i64)>, trum: f32 }
fn tay_conf() -> PathBuf { conf().with_file_name("BangPhan-tay.txt") }
impl Chon {
    /// Kiểu tẩy và cỡ tẩy của lần trước.
    pub fn moi() -> (u8, Chon) { let v: Vec<f32> = std::fs::read_to_string(tay_conf()).unwrap_or_default().split_whitespace().filter_map(|t| t.parse().ok()).filter(|x: &f32| x.is_finite()).collect(); let (k, c) = if let [k, c] = v[..] { ((k > 0.0) as u8, c.clamp(TAY[0], TAY[1])) } else { (0, 14.0) }; (k, Chon { kieu: KHUNG, tay: c, dau: None, tro: [0.0; 2], bao: None, trum: 0.0 }) }
}
pub(super) unsafe fn icon(p: &Paint, k: u8, x: f32, y: f32, z: f32, c: [f32; 4]) {
    let l = |v: &[P]| { let q: Vec<P> = v.iter().map(|q| [x + q[0] * z, y + q[1] * z]).collect(); p.poly(&q, 1.4 * z, c); }; let cung = |o: P, r: P, a: f32, b: f32| -> Vec<P> { (0..=18).map(|i| { let t = (a + (b - a) * i as f32 / 18.0).to_radians(); [o[0] + r[0] * t.cos(), o[1] + r[1] * t.sin()] }).collect() };
    match k {
        KHUNG => for q in [[[3., 7.], [3., 3.], [7., 3.]], [[13., 3.], [17., 3.], [17., 7.]], [[17., 13.], [17., 17.], [13., 17.]], [[7., 17.], [3., 17.], [3., 13.]]] { l(&q); },
        XOAY => { l(&cung([10.0, 10.5], [7.0, 7.0], -60.0, 215.0)); l(&[[9.3, 2.4], [13.6, 4.4], [11.0, 8.2]]); }
        KHOI => { l(&[[10., 2.5], [14.5, 4.8], [14.5, 10.2], [10., 12.5], [5.5, 10.2], [5.5, 4.8], [10., 2.5]]); l(&[[5.5, 4.8], [10., 7.1], [14.5, 4.8]]); l(&[[10., 7.1], [10., 12.5]]); l(&cung([10.0, 13.0], [8.0, 4.2], 165.0, 20.0)); l(&[[14.2, 13.9], [17.6, 14.3], [17.2, 17.6]]); }
        _ => { l(&[[5.5, 1.5], [5.5, 14.5], [18.5, 14.5]]); l(&[[1.5, 5.5], [14.5, 5.5], [14.5, 18.5]]); }
    }
}

impl App {
    /// Nhắc ngay cạnh chỗ bấm, vì dòng chữ dưới cùng dễ bị bỏ qua.
    pub(super) fn bao(&mut self, t: &str, w: P) { self.note = t.into(); self.ch.bao = Some((chidan::ngat(t, 40), self.screen(w), qpc())); self.hud_dirty = true; self.dirty = true; }
    /// Còn lời nhắc trên màn hình không; quá giờ thì cất.
    pub(super) fn bao_con(&mut self) -> bool { let t = self.ch.bao.as_ref().map(|b| (self.ms(b.2, qpc()), 2200.0 + 700.0 * b.0.len() as f64)); if t.is_some_and(|t| t.0 as f64 > t.1) { self.ch.bao = None; } self.ch.bao.is_some() }
    pub(super) fn bao_cat(&mut self) { if self.ch.bao.take().is_some() { self.dirty = true; } }
    pub(super) unsafe fn bao_ve(&self, p: &Paint) {
        let Some((v, q, _)) = &self.ch.bao else { return }; let s = self.s; let Ok(f) = self.g.font(13.5 * s, false) else { return }; let w = v.iter().map(|t| self.g.measure(t, &f).unwrap_or(200.0)).fold(0.0, f32::max) + 28.0 * s; let h = (v.len() as f32 * 20.0 + 16.0) * s;
        let x = (q[0] + 18.0 * s).min(self.g.w as f32 - w - 8.0 * s).max(self.left() + 8.0 * s); let y = if q[1] + 26.0 * s + h > self.g.h as f32 - self.hud.h { q[1] - h - 22.0 * s } else { q[1] + 26.0 * s };
        p.round([x - 1.0, y - 1.0, x + w + 1.0, y + h + 1.0], 5.0 * s, [0.62, 0.65, 0.7, 1.0]); p.round([x, y, x + w, y + h], 4.5 * s, BAR); for (i, t) in v.iter().enumerate() { let y = y + (8.0 + 20.0 * i as f32) * s; p.text(t, &f, [x + 14.0 * s, y, x + w, y + 20.0 * s], TXT); }
    }
    // ---- tẩy ----
    pub(super) unsafe fn tay_ve(&self, p: &Paint, b: &Btn, f: &windows::Win32::Graphics::DirectWrite::IDWriteTextFormat) {
        let (r, s) = (b.r, self.s); let (x0, x1, y) = (r[0] + 14.0 * s, r[2] - 54.0 * s, r[1] + 17.0 * s); let x = x0 + (x1 - x0) * ((self.ch.tay - TAY[0]) / (TAY[1] - TAY[0])).sqrt();
        p.poly(&[[x0, y], [x1, y]], 3.0 * s, [0.78, 0.8, 0.83, 1.0]); p.poly(&[[x0, y], [x, y]], 3.0 * s, ACC); p.dot(x, y, 8.0 * s, ACC); p.dot(x, y, 3.5 * s, [1.0; 4]); p.text("Cỡ tẩy", f, [x0, r[3] - 21.0 * s, x1, r[3] - 4.0 * s], SUB); p.text(&format!("{:.0}", self.ch.tay * 2.0), f, [x1 + 8.0 * s, y - 9.0 * s, r[2], y + 9.0 * s], TXT);
    }
    pub(super) unsafe fn tay_keo(&mut self, x: f32) { let Some(b) = self.sbtns.iter().find(|b| b.a == Act::CoTay) else { return }; let s = self.s; let (x0, x1) = (self.left() + b.r[0] + 14.0 * s, self.left() + b.r[2] - 54.0 * s); let t = ((x - x0) / (x1 - x0)).clamp(0.0, 1.0); self.ch.tay = (TAY[0] + (TAY[1] - TAY[0]) * t * t).round(); self.ch.trum = x.clamp(x0, x1); self.bar_dirty = true; self.dirty = true; }
    pub(super) unsafe fn tay_luu(&mut self) { let _ = std::fs::write(tay_conf(), format!("{} {}", self.erase, self.ch.tay)); self.cursor(); }
    /// Lớp vẽ đè của các nút này: vòng xem cỡ tẩy, điểm đầu của đoạn, khung cắt ảnh.
    pub(super) unsafe fn chon_ve(&self, p: &Paint) {
        let s = self.s; let blue = [0.45, 0.75, 1.0, 1.0];
        if let Drag::Slider(Act::CoTay) = self.drag { let r = self.erase_px(); p.ring(self.ch.trum.max(self.left() + r + 6.0), self.top() + r + 12.0 * s, r, 1.6 * s, [1.0; 4]); }
        if let Some(a) = self.ch.dau { let q = self.screen(a); p.ring(q[0], q[1], 8.0 * s, 1.8 * s, blue); if matches!(self.drag, Drag::None) && self.ch.tro[1] > self.top() { p.poly(&[q, self.ch.tro], 1.2 * s, [0.45, 0.75, 1.0, 0.6]); } }
        if let Drag::Cat(a, b) = &self.drag { let (a, b) = (self.screen(*a), self.screen(*b)); let r = [a[0].min(b[0]), a[1].min(b[1]), a[0].max(b[0]), a[1].max(b[1])];
            // phần sắp bỏ của ảnh tối đi
            if let Some(i) = self.anh_duoi(self.world(a[0], a[1]), self.world(b[0], b[1])) { let t = self.b.strokes[i as usize].bbox; let (m, n) = (self.screen([t.x0, t.y0]), self.screen([t.x1, t.y1])); let c = [r[0].clamp(m[0], n[0]), r[1].clamp(m[1], n[1]), r[2].clamp(m[0], n[0]), r[3].clamp(m[1], n[1])]; for q in [[m[0], m[1], n[0], c[1]], [m[0], c[3], n[0], n[1]], [m[0], c[1], c[0], c[3]], [c[2], c[1], n[0], c[3]]] { if q[2] > q[0] && q[3] > q[1] { p.round(q, 0.0, [0.0, 0.0, 0.0, 0.5]); } } }
            p.frame(r, 1.5 * s, blue); }
    }
    pub(super) fn chon_hint(&self) -> &'static str { match self.ch.kieu { XOAY if self.sel.is_empty() => "Kéo trên hình hoặc ảnh để xoay. Nhiều nét: kéo khung chọn trước", XOAY => "Kéo để xoay trên mặt bảng", KHOI => "Kéo trong hình khối để xoay trong không gian", CAT => "Kéo khung quanh phần ảnh cần giữ lại", _ if self.sel.is_empty() => "Kéo khung quanh phần cần chọn, hoặc bấm vào nét, ảnh", _ => "Kéo để di chuyển. Góc dưới: đổi cỡ. Nút tròn phía trên: xoay" } }

    // ---- xoay ----
    /// Kéo ở đâu cũng xoay phần đang chọn. Chưa chọn gì thì lấy vật ngay dưới bút.
    pub(super) fn xoay_phang(&mut self, w: P) -> bool {
        if !self.sel.is_empty() { let b = self.b.bounds(&self.sel); let m = self.px(70.0); if w[0] < b.x0 - m || w[0] > b.x1 + m || w[1] < b.y0 - m || w[1] > b.y1 + m { self.sel.clear(); } }
        if self.sel.is_empty() { let g = &self.b.geo; let pos = g.eval(); let k = self.b.top_at(w, self.px(12.0)).or_else(|| { let b = g.khoi_tai(&pos, w)?; let s = g.space(); g.n.iter().find(|n| n.vis && n.item != NONE && !n.k.is_point() && bangphan::khong_gian::owner(n, &s.base) == b).map(|n| n.item) }); let Some(k) = k else { return false }; self.sel = vec![k]; }
        self.lift(); let b = self.b.bounds(&self.sel); let c = [(b.x0 + b.x1) / 2.0, (b.y0 + b.y1) / 2.0]; self.drag = Drag::Turn { c, a0: (w[1] - c[1]).atan2(w[0] - c[0]), a: 0.0 }; true
    }
    pub(super) fn xoay_khoi(&mut self, w: P) {
        let g = self.b.geo.clone(); let pos = g.eval(); if let Some(k) = g.khoi_tai(&pos, w) { self.keo_hinh(k, false, w); return; }
        // hình chóp, lăng trụ tự vẽ bằng nút Đoạn: dựng thành khối rồi xoay
        if let Some(k) = nhan::tai(&g, w) { self.geo_commit(k.g); self.keo_hinh(k.b, false, w); return; } self.bao("Bấm vào trong hình khối rồi kéo để xoay", w);
    }
    // ---- ảnh ----
    fn anh_duoi(&self, a: P, b: P) -> Option<u32> { let r = Rect { x0: a[0].min(b[0]), y0: a[1].min(b[1]), x1: a[0].max(b[0]), y1: a[1].max(b[1]) }; let mut v = vec![]; self.b.query(&r, &mut v); let s = |i: &u32| { let q = &self.b.strokes[*i as usize].bbox; ((q.x1.min(r.x1) - q.x0.max(r.x0)).max(0.0)) * ((q.y1.min(r.y1) - q.y0.max(r.y0)).max(0.0)) }; v.retain(|&i| { let q = &self.b.strokes[i as usize]; q.alive && q.img != NONE && q.kind == IMAGE && s(&i) > 0.0 }); v.into_iter().max_by(|x, y| s(x).total_cmp(&s(y)).then(x.cmp(y))) }
    /// Ghi ảnh vừa sửa thành một ảnh mới của bài; ảnh gốc còn đó để Ctrl+Z.
    unsafe fn anh_moi(&mut self, w: u32, h: u32, mut px: Vec<u8>, jpg: bool) -> Option<u32> { for p in px.chunks_exact_mut(4) { let a = p[3] as u32; if a > 0 && a < 255 { for c in &mut p[..3] { *c = (*c as u32 * 255 / a).min(255) as u8; } } } let d = self.g.goi(w, h, &px, !jpg).ok()?; let id = self.l.images.len() as u32; self.g.load_image(id, &d).ok()?; self.l.images.push(std::sync::Arc::new(d)); Some(id) }
    unsafe fn anh_doc(&self, item: u32) -> Option<(u32, u32, Vec<u8>, bool)> { let d = self.l.images.get(self.b.strokes[item as usize].img as usize)?.clone(); if mopdf::read_entry(&d).is_some() { return None; } let (w, h, px) = self.g.giai(&d).ok()?; Some((w, h, px, d.starts_with(&[0xff, 0xd8]))) }
    pub(super) unsafe fn cat_anh(&mut self, a: P, b: P) -> Result<()> {
        if (a[0] - b[0]).abs() < self.px(8.0) || (a[1] - b[1]).abs() < self.px(8.0) { self.bao("Kéo khung quanh phần ảnh cần giữ lại", b); return Ok(()); } let Some(i) = self.anh_duoi(a, b) else { self.bao("Khung này không có ảnh. Kéo khung trên ảnh cần cắt", b); return Ok(()) };
        let (r, k) = (self.b.strokes[i as usize].bbox, self.b.strokes[i as usize].kind); let (rw, rh) = (r.x1 - r.x0, r.y1 - r.y0); let t = [(a[0].min(b[0]) - r.x0) / rw, (a[1].min(b[1]) - r.y0) / rh, (a[0].max(b[0]) - r.x0) / rw, (a[1].max(b[1]) - r.y0) / rh].map(|x| x.clamp(0.0, 1.0));
        let Some((w, h, px, jpg)) = self.anh_doc(i) else { self.bao("Trang PDF không cắt được, chỉ cắt được ảnh", b); return Ok(()) }; let Some((cw, ch, q)) = anh::cat(w, h, &px, t) else { self.bao("Phần giữ lại quá nhỏ", b); return Ok(()) }; let Some(id) = self.anh_moi(cw, ch, q, jpg) else { self.bao("Không cắt được ảnh này", b); return Ok(()) };
        let n = Rect { x0: r.x0 + rw * t[0], y0: r.y0 + rh * t[1], x1: r.x0 + rw * t[2], y1: r.y0 + rh * t[3] }; let mut v = vec![self.b.hide(i)]; let j = self.b.put(self.b.strokes[i as usize].color, k, &[], Some((id, n))); v.push(self.b.strokes[j as usize].bbox); self.b.push_op(Op { on: vec![j], off: vec![i], ..Default::default() }); self.redraw(&v); self.sel = vec![j]; self.ch.kieu = KHUNG; self.open_strip()
    }
    /// Những ảnh nằm trong nhóm vừa xoay: điểm ảnh đã xoay và khung mới của chúng.
    pub(super) unsafe fn anh_xoay(&mut self, ids: &[u32], c: P, a: f32) -> Vec<(u32, u32, Rect)> {
        let m = bangphan::dong::Cung { c, a, d: [0.0; 2] }; let mut o = vec![]; for &i in ids { let q = &self.b.strokes[i as usize]; if q.img == NONE || q.kind != IMAGE { continue; } let r = q.bbox; let Some((w, h, px, jpg)) = self.anh_doc(i) else { continue }; let (rw, rh) = (r.x1 - r.x0, r.y1 - r.y0);
            // ảnh kéo méo thì đưa điểm ảnh về đúng tỉ lệ trước khi xoay: coi mỗi điểm ảnh là ô vuông của bảng
            let vuong = (a / std::f32::consts::FRAC_PI_2).rem_euclid(1.0); let vuong = vuong < 1e-3 || vuong > 1.0 - 1e-3; let (nw, nh, p) = anh::xoay(w, h, &px, a, 3000); let t = if vuong { [0.0, 0.0, 1.0, 1.0] } else { anh::gon(nw, nh, &p) }; let Some((cw, ch, p)) = anh::cat(nw, nh, &p, t) else { continue }; let Some(id) = self.anh_moi(cw, ch, p, jpg && vuong) else { continue };
            let (kw, kh) = anh::khung(rw, rh, a); let o0 = m.at([(r.x0 + r.x1) / 2.0, (r.y0 + r.y1) / 2.0]); let (x, y) = (o0[0] - kw / 2.0, o0[1] - kh / 2.0); o.push((i, id, Rect { x0: x + kw * t[0], y0: y + kh * t[1], x1: x + kw * t[2], y1: y + kh * t[3] })); }
        o
    }
}
