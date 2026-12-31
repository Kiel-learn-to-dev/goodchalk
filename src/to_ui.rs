//! Nút Tô màu: tô góc, tô vùng, chỉnh cỡ, đổi màu, bỏ tô. Phần tìm góc và tìm vùng ở `tomau.rs`.
use super::*;
use bangphan::tomau::{self, Them};

/// Tô theo các điểm chọn lần lượt, và nút Xong của nó.
pub const DIEM: u8 = 5; const XONG: u8 = 6;
/// Kiểu tô (0 góc, 1 vùng, DIEM), cỡ quạt khi bấm mà không kéo, các điểm đã chọn khi chưa đủ ba, phần tô đang chọn thêm điểm.
pub struct To { pub kieu: u8, co: usize, cho: Vec<(Snap, P)>, nut: Option<u32> }
impl Default for To { fn default() -> To { To { kieu: 0, co: 1, cho: vec![], nut: None } } }

pub(super) unsafe fn icon(p: &Paint, a: Act, x: f32, y: f32, k: f32, c: [f32; 4]) {
    let q = |v: &[P]| -> Vec<P> { v.iter().map(|q| [x + q[0] * k, y + q[1] * k]).collect() }; let l = |v: &[P]| p.poly(&q(v), 1.4 * k, c); let mo = [c[0], c[1], c[2], c[3] * 0.4];
    if let Act::To(1) = a { let v = [[3., 15.5], [7., 4.], [16.5, 7.], [15., 16.5]]; p.fan(&q(&v), mo); l(&v); l(&[v[3], v[0]]); return; }
    if let Act::To(DIEM) = a { let v = [[3., 14.], [9., 3.5], [17., 11.]]; p.fan(&q(&v), mo); for w in v { p.dot(x + w[0] * k, y + w[1] * k, 2.3 * k, c); } return; } if let Act::To(XONG) = a { l(&[[3.5, 10.5], [8., 15.], [16.5, 5.]]); return; }
    // góc 50 độ, đỉnh ở dưới bên trái
    let r = match a { Act::To(2) => 6.0, Act::To(4) => 14.0, Act::To(3) => 10.0, _ => 11.0 }; let mut v = vec![[2.5, 16.5]]; v.extend((0..=10).map(|i| { let t = 0.873 * i as f32 / 10.0; [2.5 + r * t.cos(), 16.5 - r * t.sin()] })); p.fan(&q(&v), mo); l(&[[13., 4.], [2.5, 16.5], [18.5, 16.5]]);
}

impl App {
    pub(super) fn to_strip(&self, add: &mut dyn FnMut(Act, &str, f32)) { add(Act::To(0), "Tô góc", 60.0); add(Act::To(1), "Tô vùng", 60.0); add(Act::To(DIEM), "Tô theo điểm", 80.0); if self.to.kieu == DIEM { add(Act::To(XONG), "Xong", -56.0); } if self.to.kieu == 0 { for (i, l) in ["Nhỏ", "Vừa", "Lớn"].iter().enumerate() { add(Act::To(2 + i as u8), l, if i == 0 { -56.0 } else { 56.0 }); } } }
    pub(super) fn to_on(&self, k: u8) -> bool { match k { 0 | 1 | DIEM => self.to.kieu == k, XONG => false, k => self.to.co == k as usize - 2 } }
    pub(super) fn to_hint(&self) -> String { if self.to.kieu == DIEM { match self.to_dem() { 0 => "Chọn ít nhất 3 điểm của mặt phẳng cần tô", 1 => "Chọn điểm thứ hai", 2 => "Chọn điểm thứ ba", _ => "Chọn thêm điểm, hoặc bấm lại một điểm đã chọn để kết thúc" } } else if self.to.kieu == 1 { "Bấm vào trong hình để tô. Bấm lại: bỏ tô" } else { "Bấm vào giữa hai cạnh của góc. Kéo: chỉnh cỡ. Bấm lại: bỏ tô" }.into() }
    pub(super) unsafe fn to_act(&mut self, k: u8) -> Result<()> { match k { 0 | 1 | DIEM => { self.to.kieu = k; self.to_thoi(false); self.open_strip() } XONG => { self.to_thoi(false); self.cd_xong(); Ok(()) } _ => { self.to.co = (k as usize - 2).min(2); Ok(()) } } }

    /// Phần bảng đang thấy, thêm một dải quanh mép.
    fn to_khung(&self) -> Rect { let (a, b) = (self.world(self.left(), self.top()), self.world(self.g.w as f32, self.g.h as f32)); let m = 200.0; Rect { x0: a[0] - m, y0: (a[1] - m).max(-m), x1: b[0] + m, y1: (b[1] + m).min(self.v.page_h + m) } }
    /// Bỏ các điểm đang chọn dở. `giu`: vừa hoàn tác nên phần tô còn đó thì chọn tiếp được.
    pub(super) fn to_thoi(&mut self, giu: bool) { self.to.cho.clear(); if !giu { self.to.nut = None; } self.hud_dirty = true; }
    fn to_cac(&self) -> Vec<P> { if let Some(v) = self.to.nut.and_then(|k| tomau::cac_diem(&self.b.geo, k)) { let p = self.b.geo.eval(); return v.iter().map(|i| p[*i as usize]).collect(); } self.to.cho.iter().map(|q| q.1).collect() }
    pub(super) fn to_dem(&self) -> usize { if self.tool != Tool::To || self.to.kieu != DIEM { return 0; } self.to_cac().len() }
    pub(super) fn to_do_dang(&self) -> bool { self.to_dem() > 0 }
    pub(super) unsafe fn to_diem_ve(&self, p: &Paint) { if self.to_dem() == 0 { return; } let c = [0.45, 0.75, 1.0, 1.0]; let s = self.s; let mut v: Vec<P> = self.to_cac().iter().map(|q| self.screen(*q)).collect(); for q in &v { p.ring(q[0], q[1], 9.0 * s, 2.0 * s, c); } if v.len() > 2 { v.push(v[0]); } p.poly(&v, 1.4 * s, c); }
    /// Chọn thêm một điểm của mặt phẳng cần tô. Đủ ba điểm thì tô, chọn tiếp thì phần tô nới ra.
    unsafe fn to_cham(&mut self, w: P) {
        self.hud_dirty = true; let g = self.b.geo.clone(); let pos = g.eval(); if self.to.nut.is_some_and(|k| tomau::cac_diem(&g, k).is_none()) { self.to.nut = None; }
        let s = match g.snap(&pos, w, self.px(18.0)) { Snap::New(K::Free, ..) => Snap::New(K::Free, [0; 4], bangphan::dung::near(&self.b, w, self.px(16.0)).unwrap_or(w)), s => s }; let q = g.snap_pos(&pos, s);
        let cu = self.to_cac(); if cu.iter().any(|a| dist(*a, q) < self.px(6.0)) { if cu.len() > 2 { self.to_thoi(false); self.cd_xong(); } return; }
        let pen = self.pen(); if let Some(k) = self.to.nut { if let Some((g, _)) = tomau::to_diem(&g, &[s], Some(k), pen) { self.geo_commit(g); } } else {
            self.to.cho.push((s, q)); if self.to.cho.len() < 3 { return; } let v: Vec<Snap> = self.to.cho.iter().map(|q| q.0).collect();
            match tomau::to_diem(&g, &v, None, pen) { Some((g, k)) => { self.to.cho.clear(); self.geo_commit(g); self.to.nut = Some(k); } None => { self.to.cho.pop(); self.bao("Ba điểm thẳng hàng. Chọn lại điểm thứ ba", w); } } }
        self.flush(); self.thumb_dirty = true; self.last_edit = qpc();
    }
    pub(super) unsafe fn to_down(&mut self, w: P) {
        if self.to.kieu == DIEM { return self.to_cham(w); } let d = tomau::duoi(&self.b, w); let goc = |n: &Option<u32>| n.is_some_and(|n| tomau::la_goc(&self.b.geo.n[n as usize])); let pen = self.pen(); let khung = self.to_khung();
        if self.to.kieu == 1 {
            if let Some(&(i, n)) = d.iter().find(|q| !goc(&q.1)) { self.to_doi(i, n); } else { match tomau::to_vung(&self.b, w, khung, pen) {
                Some(Them::Hinh(g)) => self.geo_commit(g),
                Some(Them::Net(v)) => { let i = self.b.add(pen.color, TO, &v); let r = self.b.strokes[i as usize].bbox; self.redraw(&[r]); if let Some(s) = &self.snd { s.send(Cmd::Auto(pen.feel.kind, 400.0)); } }
                None => self.bao("Vùng này chưa kín", w),
            } }
            self.flush(); self.thumb_dirty = true; self.last_edit = qpc(); return;
        }
        if let Some(&(i, Some(id))) = d.iter().find(|q| goc(&q.1)) { self.drag = Drag::To { g: (*self.b.geo).clone(), id, item: i, trong: true, from: w, moved: false }; return; }
        if let Some((g, id)) = tomau::to_goc(&self.b, w, khung, tomau::CO[self.to.co], pen) {
            // góc này đã tô rồi thì sửa phần tô cũ, không tô chồng lên
            self.drag = match tomau::trung(&g, id) { Some(k) => Drag::To { id: k, item: g.n[k as usize].item, g: (*self.b.geo).clone(), trong: false, from: w, moved: false }, None => Drag::To { g, id, item: NONE, trong: false, from: w, moved: false } }; return;
        }
        if let Some(&(i, n)) = d.first() { self.to_doi(i, n); self.flush(); self.thumb_dirty = true; self.last_edit = qpc(); } else { self.bao("Chưa trúng góc nào. Bấm vào giữa hai cạnh, gần đỉnh", w); }
    }
    pub(super) fn to_keo(&mut self, w: P) {
        let xa = self.px(6.0); if let Drag::To { g, id, item, from, moved, .. } = &mut self.drag { if !*moved && dist(*from, w) < xa { return; } let r = tomau::ban_kinh(g, *id, w); g.n[*id as usize].f[0] = r; if !*moved { *moved = true; if *item != NONE { let q = self.b.hide(*item); self.g.invalidate(&q, self.v.zoom); } } }
    }
    pub(super) fn to_up(&mut self, mut g: Geo, id: u32, item: u32, trong: bool, moved: bool) {
        if item != NONE && moved { self.unlift(&[item]); }
        if item == NONE || moved { self.geo_commit(g); return; }
        // bấm trong góc đã tô nhưng ngoài phần tô: lấy cỡ đang chọn
        let co = tomau::CO[self.to.co]; let n = &mut g.n[id as usize]; if !trong && (n.f[0] - co).abs() > 1.0 { n.f[0] = co; n.pen = self.pen(); self.geo_commit(g); } else { self.to_doi(item, Some(id)); }
    }
    /// Bấm lại phần đã tô: khác màu thì đổi màu, cùng màu thì bỏ.
    fn to_doi(&mut self, item: u32, nut: Option<u32>) {
        let pen = self.pen(); if self.b.strokes[item as usize].color == pen.color { self.to_bo(item); return; }
        if let Some(k) = nut { let mut g = (*self.b.geo).clone(); g.n[k as usize].pen = pen; self.geo_commit(g); return; }
        let mut r = vec![self.b.hide(item)]; let i = self.b.put_moved(item, Xf { k: 1.0, d: [0.0; 2] }, Some(pen.color)); r.extend(self.b.commit_erase(vec![item], vec![i])); self.redraw(&r);
    }
    fn to_bo(&mut self, item: u32) { let mut r = vec![self.b.hide(item)]; r.extend(self.b.commit_erase(vec![item], vec![])); self.redraw(&r); }
    /// Tẩy lướt qua phần tô không làm rách nó. Lượt tẩy không trúng nét nào mà dừng trên phần tô thì bỏ cả phần tô.
    pub(super) fn to_tay(&mut self, w: P) { if let Some(q) = tomau::duoi(&self.b, w).first() { self.to_bo(q.0); } }
}
