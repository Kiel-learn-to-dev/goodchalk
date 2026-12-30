//! Nhóm "Hình kéo được" của nút Lý: chọn hình, đặt, kéo tay kéo, nhập số, cho chạy. Công thức và nét vẽ ở `ly.rs`, `ly_ve.rs`.
use super::lab_ui::{Pick, CT};
use super::*;
use bangphan::ly;

/// Số của nhóm trong hàng nút Lý.
pub const KEO: u8 = 40;

impl App {
    pub(super) fn ly_dang(&self) -> bool { self.tool == Tool::Ly && self.lab.tab == KEO || self.tool == Tool::Lab && self.lab.tab == CT }
    /// Hình đang làm việc: hình vừa đặt hay vừa bấm vào, không có thì hình đặt sau cùng của trang.
    fn ly_id(&self) -> Option<u32> {
        let (g, u) = (&self.b.geo, self.l.pages[self.p].0); let la = |i: u32| g.n.get(i as usize).is_some_and(|n| n.k == K::Ly && n.vis);
        self.lab.ly.filter(|q| q.0 == u && la(q.1)).map(|q| q.1).or_else(|| (0..g.n.len() as u32).rev().find(|&i| la(i) && (ly::loai(&g.n[i as usize]) >= ly::PHAN_TU) == (self.tool == Tool::Lab)))
    }
    pub(super) fn ly_co_hinh(&self) -> bool { self.ly_id().is_some() }
    fn ly_co(&self) -> u32 { self.ly_id().map_or(self.lab.co, |i| self.b.geo.n[i as usize].i[3] & 0xffff) }
    fn ly_loai(&self) -> Option<&'static ly::Hinh> { self.ly_id().map(|i| &ly::HINH[ly::loai(&self.b.geo.n[i as usize])]) }
    unsafe fn ly_chon(&mut self, id: u32) { self.lab.ly = Some((self.l.pages[self.p].0, id)); let _ = self.open_strip(); }

    pub(super) fn ly_strip(&self, add: &mut dyn FnMut(Act, &str, f32)) {
        let Some(h) = self.ly_loai() else { return }; add(Act::LyLam(1), "Nhập số", -62.0); if h.chay.is_some() { add(Act::LyLam(2), "Chạy", 56.0); } add(Act::LyLam(0), "Số liệu", 60.0); if !h.them.is_empty() { add(Act::LyLam(3), h.them, 88.0); }
    }
    pub(super) fn ly_on(&self, k: u8) -> bool { match k { 0 => self.ly_co() & ly::SO_LIEU != 0, 1 => self.entry.as_ref().is_some_and(|e| e.kind == Ask::Ly), 3 => self.ly_co() & ly::VECTO != 0, _ => false } }
    pub(super) fn ly_hint(&self) -> String {
        if let Drag::Geo { g, id, run, .. } = &self.drag { let c = if g.n[*id as usize].k == K::Ly { Some(*id) } else { ly::cua(g, *id).map(|q| q.0) }; if let Some(i) = c { return format!("{}{}", if run.is_some() { "Bấm để dừng.     " } else { "" }, ly::tom_tat(g, i)); } }
        let hoa = self.tool == Tool::Lab;
        match &self.lab.pick { Pick::Ly(i) => format!("{}: bấm để đặt, hoặc kéo khung", ly::HINH[*i].ten), _ if hoa && self.ly_co_hinh() => "Kéo chỗ có vòng tròn để xoay, kéo nét vẽ để dời hình".into(), _ if self.ly_co_hinh() => "Kéo chỗ có vòng tròn để đổi số đo, kéo nét vẽ để dời hình".into(), _ => "Chọn hình rồi đặt lên bảng".into() }
    }
    /// Trả về true khi đã làm xong hẳn: đang mở ô nhập, hoặc hình bắt đầu chạy.
    pub(super) unsafe fn ly_act(&mut self, k: u8) -> Result<bool> {
        let Some(id) = self.ly_id() else { self.note = "Chưa có hình".into(); return Ok(false) }; let n = self.b.geo.n[id as usize].clone(); self.lab.pick = Pick::Trong; self.cursor();
        match k {
            1 => { let t = ly::ghi(&self.b.geo, id); self.lab.ly = Some((self.l.pages[self.p].0, id)); self.typed.remove(&Ask::Ly); self.ask(Ask::Ly, ly::HINH[ly::loai(&n)].ten, "Sửa số rồi bấm Xong. Các số đo cách nhau bởi dấu ;", &t)?; Ok(true) }
            2 => { let Some(t) = ly::tay_chay(&self.b.geo, id) else { return Ok(false) }; self.drag = self.ly_nhac(t, false, [0.0; 2], true); self.ten_nhac(); self.run_id = t; self.run_hold = true; self.note.clear(); self.hud_dirty = true; self.dirty = true; Ok(true) }
            _ => { let q = if k == 0 { ly::SO_LIEU } else { ly::VECTO }; let mut g = (*self.b.geo).clone(); g.n[id as usize].i[3] ^= q; if k == 0 { self.lab.co = self.lab.co & !q | g.n[id as usize].i[3] & q; } self.geo_commit(g); Ok(false) }
        }
    }
    /// Nhấc hình khỏi bảng để kéo hoặc cho chạy.
    fn ly_nhac(&mut self, id: u32, whole: bool, from: P, chay: bool) -> Drag {
        let g0 = (*self.b.geo).clone(); let dirty = if whole { g0.affected(&g0.roots(id)) } else { g0.affected(&[id]) };
        for (n, d) in g0.n.iter().zip(&dirty) { if *d && n.item != NONE { let r = self.b.hide(n.item); self.g.invalidate(&r, self.v.zoom); } }
        Drag::Geo { trail: vec![], run: chay.then(qpc), g: g0.clone(), g0, id, whole, from, dirty, moved: chay }
    }
    /// Đặt bút: trúng tay kéo thì đổi số đo, trúng nét vẽ thì dời cả hình, trúng khoảng trống trong hình thì chọn hình đó.
    pub(super) unsafe fn ly_down(&mut self, w: P) -> Drag {
        if self.lab.pick != Pick::Trong { return Drag::Lab(w, w); } let pos = self.b.geo.eval(); self.hud_dirty = true;
        if let Some(t) = ly::cam(&self.b.geo, &pos, w, self.px(24.0)) { if let Some((id, _)) = ly::cua(&self.b.geo, t) { self.ly_chon(id); } return self.ly_nhac(t, false, w, false); }
        let la = |s: &Self, i: u32| s.b.node_of(i).filter(|&n| s.b.geo.n[n as usize].k == K::Ly);
        if let Some(id) = self.b.hit(w[0], w[1], self.px(12.0)).into_iter().rev().find_map(|i| la(self, i)) { self.ly_chon(id); return self.ly_nhac(id, true, w, false); }
        let mut v = vec![]; self.b.query(&Rect { x0: w[0], y0: w[1], x1: w[0], y1: w[1] }, &mut v);
        if let Some(id) = v.into_iter().rev().find_map(|i| la(self, i)) { self.ly_chon(id); return Drag::None; }
        if !self.ly_co_hinh() { return Drag::Lab(w, w); } self.note = if self.tool == Tool::Lab { "Chưa trúng hình. Bấm Nguyên tử, liên kết để thêm hình" } else { "Chưa trúng chỗ kéo được. Bấm Hình kéo được để thêm hình" }.into(); Drag::None
    }
    pub(super) fn ly_segs(&self, l: usize, a: P, b: P) -> Vec<Seg> { let q = self.pen(); let (at, k) = ly::cho_dat(l, a, b, q, self.lab.co, PAGE_W); let mut g = Geo::default(); let id = ly::them(&mut g, l, at, k, self.lab.co, q); let mut o = vec![]; g.build(id, &g.eval(), &mut o); o }
    pub(super) unsafe fn ly_up(&mut self, l: usize, a: P, b: P) -> Result<()> {
        let q = self.pen(); let (at, k) = ly::cho_dat(l, a, b, q, self.lab.co, PAGE_W); let mut g = (*self.b.geo).clone(); let id = ly::them(&mut g, l, at, k, self.lab.co, q); self.geo_commit(g); self.lab.pick = Pick::Trong; self.ly_chon(id); self.cursor(); Ok(())
    }
    /// Vòng tròn ở các chỗ kéo được.
    pub(super) unsafe fn ly_tay(&self, p: &Paint) {
        if !self.ly_dang() || self.lab.pick != Pick::Trong || !matches!(self.drag, Drag::None) { return; } let g = &self.b.geo; let pos = g.eval(); let s = self.s;
        for i in 0..g.n.len() as u32 { let n = &g.n[i as usize]; if n.k != K::Ly || !n.vis { continue; } for (_, q) in ly::tay(g, i, &pos) { if q[0].is_finite() { let q = self.screen(q); p.ring(q[0], q[1], 8.0 * s, 1.6 * s, [0.45, 0.75, 1.0, 0.9]); } } }
    }
    pub(super) unsafe fn ly_answer(&mut self, t: &str) -> Result<Option<String>> {
        let Some(id) = self.ly_id() else { return Ok(Some("Hình đã bị xóa".into())) }; let mut g = (*self.b.geo).clone(); if let Err(e) = ly::nhap(&mut g, id, t) { return Ok(Some(e)); }
        self.geo_commit(g); self.typed.remove(&Ask::Ly); self.entry = None; self.flush(); self.thumb_dirty = true; self.last_edit = qpc(); self.hud_dirty = true; Ok(None)
    }
}
