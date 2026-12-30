//! Nút, ô nhập và cách kéo của biểu đồ, sơ đồ cây, Ven, đường tròn lượng giác, diện tích và khối tròn xoay. Phần tính nằm ở `bieudo`, `lg`, `tichphan`.
use super::*;
use bangphan::{bieudo as bd, lg, tichphan as tp};

#[derive(Default)]
pub struct Thpt { /// biểu đồ, đường tròn vừa dùng
    nay: Option<u32>, vong: Option<u32>, goc: Option<u32>, /// đang mở hàng nút lượng giác
    pub lg: bool, /// biểu đồ đang sửa số liệu
    sua: Option<u32> }
pub const SUA: u8 = 5; pub const KQ: u8 = 6; pub const LUONG: u8 = 10; pub const DTICH: u8 = 11; pub const TXOAY: u8 = 12; pub const MCAT: u8 = 13;
const XONG: u8 = 19; const VONG: u8 = 20; const NHAP: u8 = 21; const DOI: u8 = 22; const CO: u8 = 26;
const ASK: [Ask; 5] = [Ask::Cot, Ask::NhomSo, Ask::Hop, Ask::Cay, Ask::Ven];

pub unsafe fn icon(k: u8, l: &dyn Fn(&[P]), o: &dyn Fn(f32, f32, f32), d: &dyn Fn(f32, f32)) {
    let cung = |cx: f32, cy: f32, a: f32, b: f32, t0: f32, t1: f32| { let v: Vec<P> = (0..=24).map(|i| { let t = (t0 + (t1 - t0) * i as f32 / 24.0).to_radians(); [cx + a * t.cos(), cy + b * t.sin()] }).collect(); l(&v); }; let hop = |r: [f32; 4]| l(&[[r[0], r[1]], [r[2], r[1]], [r[2], r[3]], [r[0], r[3]], [r[0], r[1]]]);
    let vong = |g: &[f32]| { o(10., 10., 7.5); l(&[[0.5, 10.], [19.5, 10.]]); l(&[[10., 0.5], [10., 19.5]]); for a in g { let a = a.to_radians(); l(&[[10., 10.], [10. + 7.5 * a.cos(), 10. - 7.5 * a.sin()]]); } };
    match k {
        0 | 255 => { l(&[[2., 2.], [2., 17.], [19., 17.]]); for (x, h) in [(4.5, 7.), (9.5, 13.), (14.5, 4.)] { hop([x, 17. - h, x + 3., 17.]); } }
        1 => { l(&[[1., 17.], [19., 17.]]); for (x, h) in [(2., 5.), (6., 10.), (10., 14.), (14., 7.)] { hop([x, 17. - h, x + 4., 17.]); } }
        2 => { hop([6., 5., 14., 15.]); l(&[[9., 5.], [9., 15.]]); l(&[[1.5, 10.], [6., 10.]]); l(&[[14., 10.], [18.5, 10.]]); l(&[[1.5, 7.], [1.5, 13.]]); l(&[[18.5, 7.], [18.5, 13.]]); }
        3 => { l(&[[11., 5.], [2., 10.], [11., 15.]]); l(&[[19., 2.5], [11., 5.], [19., 7.5]]); l(&[[19., 12.5], [11., 15.], [19., 17.5]]); }
        4 => { o(7., 10., 5.8); o(13., 10., 5.8); }
        SUA => { l(&[[3., 17.], [4., 13.], [14., 3.], [17., 6.], [7., 16.], [3., 17.]]); l(&[[12., 5.], [15., 8.]]); }
        KQ => { for (t, e) in [(4., 18.), (8., 14.), (12., 16.)] { l(&[[2., t], [e, t]]); } l(&[[2., 17.], [9., 17.]]); }
        LUONG | VONG => vong(&[40.]), NHAP => { o(7., 7., 1.); l(&[[2., 17.], [18., 17.]]); l(&[[2., 17.], [15., 4.]]); cung(2., 17., 8., 8., -45., 0.); }
        DOI => vong(&[40., -40.]), 23 => vong(&[40., 140.]), 24 => vong(&[25., 65.]), 25 => vong(&[40., 220.]),
        CO => { vong(&[45.]); l(&[[15.3, 4.7], [15.3, 10.]]); l(&[[15.3, 4.7], [10., 4.7]]); }
        27 => { o(8., 10., 6.); l(&[[14., 1.], [14., 19.]]); l(&[[8., 10.], [14., 4.5]]); d(14., 4.5); } 28 => { o(10., 12., 6.); l(&[[1., 6.], [19., 6.]]); l(&[[10., 12.], [15.5, 6.]]); d(15.5, 6.); }
        29 => { l(&[[2., 5.], [9., 5.]]); l(&[[2., 10.], [9., 10.]]); l(&[[2., 15.], [9., 15.]]); for t in [5., 10., 15.] { l(&[[12., t - 1.], [18., t - 1.]]); l(&[[12., t + 1.], [18., t + 1.]]); } }
        30 => { o(10., 10., 7.); for a in 0..8 { let a = (a as f32 * 45.).to_radians(); l(&[[10. + 5.5 * a.cos(), 10. + 5.5 * a.sin()], [10. + 8.8 * a.cos(), 10. + 8.8 * a.sin()]]); } }
        DTICH => { l(&[[1., 17.], [19., 17.]]); let v: Vec<P> = (0..=16).map(|i| { let t = i as f32 / 8.0 - 1.0; [10. + 8. * t, 4. + 9. * t * t] }).collect(); l(&v); l(&[[4., 9.], [4., 17.]]); l(&[[16., 9.], [16., 17.]]); for x in [4., 7.5, 11.] { l(&[[x, 17.], [x + 5., 8.5]]); } }
        TXOAY => { cung(4., 10., 1.8, 3.5, 0., 360.); cung(16., 10., 2.6, 8., 0., 360.); l(&[[4., 6.5], [10., 5.], [16., 2.]]); l(&[[4., 13.5], [10., 15.], [16., 18.]]); }
        MCAT => { l(&[[1., 10.], [19., 10.]]); cung(10., 10., 3.5, 8., 0., 360.); l(&[[10., 10.], [10., 2.]]); }
        XONG => l(&[[3., 10.], [8., 15.], [17., 5.]]), _ => {}
    }
}
fn ten(k: usize) -> (&'static str, &'static str) {
    match k {
        0 => ("Biểu đồ cột (mỗi dòng một cột)", "Ví dụ Tốt: 12. Hai cột mỗi nhóm: 10A: 12; 15. Tên trục viết ở dòng riêng. Ctrl+Enter: vẽ"),
        1 => ("Mẫu số liệu ghép nhóm (mỗi dòng một nhóm)", "Ví dụ [0; 10): 5. Các nhóm liền nhau, độ dài bằng nhau. Ctrl+Enter: vẽ"),
        2 => ("Biểu đồ hộp (mỗi dòng một mẫu số liệu)", "Ví dụ 5 6 6 7 8 9 10, hoặc có tên 10A: 5 6 7 8. Ctrl+Enter: vẽ"),
        3 => ("Sơ đồ hình cây", "P(A) = 0,3 rồi P(B|A) = 0,6. Hoặc mỗi dòng một tầng: S; N. Biến cố đối: A'. Ctrl+Enter: vẽ"),
        _ => ("Biểu đồ Ven (mỗi dòng một ý)", "Ví dụ A: 20, A giao B: 7, A hợp B: ?, A = {1; 2}, A ⊂ B. Dòng A \\ B: gạch phần đó. Ctrl+Enter: vẽ"),
    }
}

impl App {
    pub(super) fn bd_strip(&self, add: &mut dyn FnMut(Act, &str, f32)) {
        for (k, t, w) in [(0, "Biểu đồ cột", 80.0), (1, "Ghép nhóm", 76.0), (2, "Biểu đồ hộp", 82.0), (3, "Sơ đồ cây", 74.0), (4, "Biểu đồ Ven", 84.0), (SUA, "Sửa số liệu", -78.0), (KQ, "Kết quả", 62.0)] { add(Act::Bd(k), t, w); }
    }
    pub(super) fn lg_strip(&self, add: &mut dyn FnMut(Act, &str, f32)) {
        for (k, t, w) in [(XONG, "Xong", 56.0), (VONG, "Vẽ đường tròn", -96.0), (NHAP, "Nhập góc", 68.0), (DOI, "Góc đối", -60.0), (23, "Góc bù", 60.0), (24, "Góc phụ", 62.0), (25, "Hơn kém π", 78.0), (CO, "Hình chiếu", -72.0), (27, "Trục tang", 70.0), (28, "Trục côtang", 80.0), (29, "Giá trị", 58.0), (30, "Góc đặc biệt", 86.0)] { add(Act::Bd(k), t, w); }
    }
    pub(super) fn bd_hint(&self) -> String { if self.tool == Tool::Plot { if self.vong_nay().is_some() { "Kéo điểm trên đường tròn để đổi góc. Kéo bên trong: dời hình" } else { "Bấm Vẽ đường tròn" } } else if self.bd_nay().is_some() { "Kéo để dời hình. Bấm vào một phần của biểu đồ Ven: gạch hoặc bỏ gạch" } else { "Chọn loại biểu đồ rồi nhập số liệu" }.into() }
    fn thay(&self, i: u32, pos: &[P]) -> bool { let f = bd::khung(&self.b.geo, i, pos); let (a, b) = (self.world(self.left(), self.top()), self.world(self.g.w as f32, self.g.h as f32)); f[2] > a[0] && f[0] < b[0] && f[3] > a[1] && f[1] < b[1] }
    /// Hình vừa dùng, không thì hình vẽ sau cùng đang thấy trên màn.
    fn tim_bd(&self, nho: Option<u32>, dung: impl Fn(&bangphan::geo::Node) -> bool) -> Option<u32> { let g = &self.b.geo; let pos = g.eval(); let ok = |i: u32| g.n.get(i as usize).is_some_and(|n| n.k == K::Bd && n.vis && dung(n)) && self.thay(i, &pos); nho.filter(|&i| ok(i)).or_else(|| (0..g.n.len() as u32).rev().find(|&i| ok(i))) }
    fn bd_nay(&self) -> Option<u32> { self.tim_bd(self.thpt.nay, |n| n.i[2] < bd::LG) }
    fn vong_nay(&self) -> Option<u32> { self.tim_bd(self.thpt.vong, |n| n.i[2] == bd::LG) }
    fn goc_nay(&self) -> Option<u32> { let g = &self.b.geo; let v = self.vong_nay()?; let ok = |i: u32| g.n.get(i as usize).is_some_and(|n| n.k == K::Lg && n.vis && n.i[0] == v && n.i[2] == lg::GOC); self.thpt.goc.filter(|&i| ok(i)).or_else(|| (0..g.n.len() as u32).rev().find(|&i| ok(i))) }
    fn cat_nay(&self) -> Option<u32> { let g = &self.b.geo; let a = self.axes_seen(); let f = |i: &u32| { let n = &g.n[*i as usize]; n.k == K::Tp && n.vis && n.i[2] == tp::XOAY }; (0..g.n.len() as u32).rev().find(|i| f(i) && Some(g.n[*i as usize].i[0]) == a).or_else(|| (0..g.n.len() as u32).rev().find(f)) }
    pub(super) fn bd_on(&self, k: u8) -> bool {
        let g = &self.b.geo; let e = self.entry.as_ref().map(|e| e.kind); match k { 0..=4 => e == Some(ASK[k as usize]) && self.thpt.sua.is_none(), SUA => self.thpt.sua.is_some() && e.is_some(), KQ => self.bd_nay().and_then(|i| bd::phan_loi(g, i)).is_some_and(|i| g.n[i as usize].vis), DTICH => e == Some(Ask::DienTich), TXOAY => e == Some(Ask::TronXoay), MCAT => self.cat_nay().is_some_and(|i| g.n[i as usize].f[1] > 0.0), NHAP => e == Some(Ask::Goc),
            DOI..=25 => self.goc_nay().is_some_and(|a| g.n.iter().any(|n| n.k == K::Lg && n.vis && n.i[1] == a && n.i[2] == (k - DOI) as u32 + lg::DOI)), CO..=30 => self.vong_nay().is_some_and(|v| g.n[v as usize].i[3] >> (k - CO) & 1 == 1), _ => false }
    }
    pub(super) unsafe fn bd_act(&mut self, k: u8) -> Result<()> {
        self.note.clear(); let pen = self.pen();
        match k {
            0..=4 => { if self.thpt.sua.take().is_some() { self.typed.remove(&ASK[k as usize]); } let (t, h) = ten(k as usize); return self.ask(ASK[k as usize], t, h, ""); }
            SUA => { let Some(i) = self.bd_nay() else { self.note = "Chưa có biểu đồ nào".into(); return Ok(()) }; let n = &self.b.geo.n[i as usize]; let l = n.i[2] as usize; let t = self.b.geo.tx[n.i[1] as usize].clone(); self.thpt.sua = Some(i); let (a, h) = ten(l); return self.ask(ASK[l], a, h, &t); }
            KQ => { let Some(i) = self.bd_nay() else { self.note = "Chưa có biểu đồ nào".into(); return Ok(()) }; let mut g = (*self.b.geo).clone(); if bd::bat_loi(&mut g, i) { self.geo_commit(g); } else { self.note = "Hình này không có phần kết quả".into(); } }
            LUONG => { self.thpt.lg = true; self.d.chinh = false; self.got.clear(); if self.vong_nay().is_none() { self.vong_moi(); } self.cursor(); return self.open_strip(); }
            XONG => { self.thpt.lg = false; self.cursor(); return self.open_strip(); }
            VONG => self.vong_moi(),
            NHAP => return self.ask(Ask::Goc, "Góc lượng giác hoặc phương trình (mỗi dòng một ý)", "Ví dụ 30°, -3π/4, sin x = 1/2, tan x = 1. Ctrl+Enter: vẽ", ""),
            DOI..=25 => { let Some(a) = self.goc_nay() else { self.note = "Chưa có góc nào. Bấm Nhập góc".into(); return Ok(()) }; let v = self.b.geo.n[a as usize].i[0]; let l = (k - DOI) as u32 + lg::DOI; let mut g = (*self.b.geo).clone(); match g.n.iter().position(|n| n.k == K::Lg && n.vis && n.i[1] == a && n.i[2] == l) { Some(i) => { g.n[i].vis = false; g.orphan(); } None => { lg::them(&mut g, v, a, l, 0.0, None, pen); } } self.geo_commit(g); }
            CO..=30 => { let Some(v) = self.vong_nay() else { self.note = "Chưa có đường tròn lượng giác".into(); return Ok(()) }; let mut g = (*self.b.geo).clone(); g.n[v as usize].i[3] ^= 1 << (k - CO); let d = g.affected(&[v]); let r = self.b.set_geo(g, &d, Op::default()); self.redraw(&r); }
            DTICH | TXOAY => {
                // đồ thị đang có trên hệ trục được điền sẵn
                let kind = if k == DTICH { Ask::DienTich } else { Ask::TronXoay }; let g = &self.b.geo; let mut t = String::new(); if self.typed.get(&kind).is_none_or(|t| t.is_empty()) { if let Some(a) = self.axes_seen() { let mut v: Vec<&str> = g.n.iter().filter(|n| n.k == K::Func && n.vis && n.i[0] == a && n.f[0] == 0.0).filter_map(|n| g.tx.get(n.i[1] as usize)).map(|t| &t[..]).collect(); v.dedup(); if v.len() <= 2 { t = v.join("
"); } } }
                let (a, h) = if k == DTICH { ("Hình phẳng giới hạn bởi (mỗi dòng một đường)", "Ví dụ y = x^2 và y = x + 2. Cận: x = 0, x = 2 hoặc viết sin x [0; 2π]. Ctrl+Enter: vẽ") } else { ("Hình phẳng quay quanh trục Ox (mỗi dòng một đường)", "Ví dụ y = √x, x = 0, x = 4. Ctrl+Enter: vẽ") }; return self.ask(kind, a, h, &t);
            }
            MCAT => { let Some(i) = self.cat_nay() else { self.note = "Chưa có khối tròn xoay. Bấm Tròn xoay".into(); return Ok(()) }; let mut g = (*self.b.geo).clone(); let f = &mut g.n[i as usize].f[1]; *f = 1.0 - *f; let bat = *f > 0.0; self.geo_commit(g); self.shape = T::Move; self.note = if bat { "Kéo mặt cắt dọc theo trục Ox" } else { "" }.into(); }
            _ => {}
        }
        Ok(())
    }
    fn vong_moi(&mut self) {
        let c = self.cho_trong([1130.0, 760.0]); let o = [((c[0] - 187.0) / 55.0).round() * 55.0, (c[1] / 55.0).round() * 55.0]; let pen = self.pen(); let mut g = (*self.b.geo).clone(); let v = lg::vong(&mut g, o, 275.0, pen); let a = lg::them(&mut g, v, v, lg::GOC, 30.0, None, pen); self.thpt.vong = Some(v); self.thpt.goc = Some(a); self.geo_commit(g);
    }
    pub(super) unsafe fn bd_answer(&mut self, k: Ask, t: &str) -> Result<Option<String>> {
        let pen = self.pen();
        if let Some(l) = ASK.iter().position(|a| *a == k) {
            if let Err(e) = bd::thu(l as u32, t) { return Ok(Some(e)); } let mut g = (*self.b.geo).clone();
            if let Some(i) = self.thpt.sua.filter(|&i| g.n.get(i as usize).is_some_and(|n| n.vis && n.k == K::Bd)) { bd::sua(&mut g, i, t); self.thpt.nay = Some(i); } else {
                let z = bd::kho_ca(l as u32, t, pen); if z[0] > PAGE_W - 60.0 { return Ok(Some("Hình quá rộng, bớt số liệu hoặc rút ngắn tên".into())); } let c = self.cho_trong(z); self.thpt.nay = Some(bd::dat(&mut g, l as u32, t, [(c[0] - z[0] / 2.0).max(25.0), c[1] - z[1] / 2.0], pen)); }
            self.thpt.sua = None; self.geo_commit(g);
        } else if k == Ask::Goc {
            let v = match lg::doc(t) { Ok(v) => v, Err(e) => return Ok(Some(e)) }; let c = match self.vong_nay() { Some(c) => c, None => { self.vong_moi(); let Some(c) = self.thpt.vong else { return Ok(None) }; c } }; let mut g = (*self.b.geo).clone();
            // góc mẫu lúc mới vẽ nhường chỗ cho góc vừa nhập
            for i in 0..g.n.len() { if g.n[i].k == K::Lg && g.n[i].i[0] == c && g.n[i].vis { g.n[i].vis = false; } } for (l, x, t) in &v { let i = lg::them(&mut g, c, c, *l, *x, Some(t), pen); if *l == lg::GOC { self.thpt.goc = Some(i); } } self.thpt.vong = Some(c); self.geo_commit(g);
        } else {
            let l = if k == Ask::DienTich { tp::DT } else { tp::XOAY }; let q = match tp::doc(t) { Ok(q) => q, Err(e) => return Ok(Some(e)) }; if l == tp::XOAY && q.v.is_none() { return Ok(Some("Hình phẳng phải nằm về một phía của trục Ox".into())); } let line = self.geo_line(); let mut g = (*self.b.geo).clone();
            // hệ trục đang thấy mà chưa có hình nào kiểu này và chứa đủ miền thì vẽ vào đó
            let pos = g.eval(); let ax = self.axes_seen().filter(|&a| !g.n.iter().any(|n| n.k == K::Tp && n.vis && n.i[0] == a) && { let f = g.frame(a, &pos); let r = q.vung(l); let (p, s) = (g.at_value(a, [r[0], r[3]], &pos), g.at_value(a, [r[1], r[2]], &pos)); p[0] > f[0] && s[0] < f[2] && p[1] > f[1] && s[1] < f[3] });
            let ax = match ax { Some(a) => a, None => { let (f, s, u) = tp::truc(&q, l); let c = self.cho_trong([f[1] - f[0] + 460.0, f[3] - f[2]]); let luoi = |x: f32| (x / 55.0).round() * 55.0; let o = [luoi(c[0] - 230.0 - (f[0] + f[1]) / 2.0), luoi(c[1] + (f[2] + f[3]) / 2.0)]; axes_at(&mut g, Snap::New(K::Free, [0; 4], o), [f[0], -f[3]], [f[1], -f[2]], u, s, pen) } };
            if let Err(e) = tp::dat(&mut g, ax, t, l, line, pen) { return Ok(Some(e)); } self.d.truc = Some(ax); self.geo_commit(g); if l == tp::XOAY { self.shape = T::Move; self.note = "Mặt cắt: hiện thiết diện vuông góc với trục Ox".into(); }
        }
        self.typed.remove(&k); self.flush(); self.thumb_dirty = true; self.last_edit = qpc(); self.entry = None; self.bar_dirty = true; self.hud_dirty = true; self.cursor(); Ok(None)
    }
    /// Bút chạm xuống khi đang ở nhóm Thống kê hoặc Lượng giác.
    pub(super) fn bd_down(&mut self, w: P) {
        let g = self.b.geo.clone(); let pos = g.eval(); let hit = if self.tool == Tool::Plot { lg::cam(&g, &pos, w, self.px(18.0)) } else { bd::tai(&g, &pos, w).map(|i| (i, true)) };
        let Some((id, whole)) = hit else { self.note = self.bd_hint(); self.hud_dirty = true; return }; if self.tool == Tool::Plot { if whole { self.thpt.vong = Some(id); } else { let n = &g.n[id as usize]; self.thpt.vong = Some(n.i[0]); if n.i[2] == lg::GOC { self.thpt.goc = Some(id); } } } else { self.thpt.nay = Some(id); } self.keo_hinh(id, whole, w); self.bar_dirty = true;
    }
    /// Nhấc hình khỏi bảng để kéo.
    pub(super) fn keo_hinh(&mut self, id: u32, whole: bool, w: P) {
        let g = self.b.geo.clone(); let d = if whole { g.affected(&g.roots(id)) } else { let mut t = (*g).clone(); let r = t.drag(id, w, [0.0; 2]); t.affected(&r) }; let g0 = (*g).clone(); for (k, n) in g0.n.iter().enumerate() { if d[k] && n.item != NONE { let r = self.b.hide(n.item); self.g.invalidate(&r, self.v.zoom); } } self.drag = Drag::Geo { trail: self.trails(&g0), run: None, g: g0.clone(), g0, id, whole, from: w, dirty: d, moved: false };
    }
    /// Nhấc bút mà chưa kéo: bấm vào một vùng của biểu đồ Ven.
    pub(super) fn bd_cham(&mut self, id: u32, w: P) { let mut g = (*self.b.geo).clone(); let pos = g.eval(); if bd::cham_ven(&mut g, id, &pos, w) { self.geo_commit(g); } }
    /// Vòng tròn mờ quanh những điểm kéo được trên đường tròn lượng giác.
    pub(super) unsafe fn bd_tay(&self, p: &Paint) { if self.tool != Tool::Plot || !self.thpt.lg || !matches!(self.drag, Drag::None) { return; } let g = &self.b.geo; for (_, q) in lg::tay_cam(g, &g.eval()) { let q = self.screen(q); p.ring(q[0], q[1], 8.0 * self.s, 1.6 * self.s, [0.45, 0.75, 1.0, 0.9]); } }
}
