//! Chế độ Oxyz: hàng nút, chọn vật trên hình rồi tính, viết lời giải cạnh hình, bảng bài mẫu.
//! Mô-đun con của `app`. Phần vẽ ở `oxyz.rs`, phần tính và đọc lệnh ở `oxyz_lenh.rs`.
use super::*;
use bangphan::{oxyz::{self, Vat}, oxyz_lenh::{self, Lam, Loi, Phep, BAI}};

/// `moi`: lần nhập tới sẽ vẽ trên hệ trục mới.
pub struct Xyz { pub cong: u8, pub got: Vec<Vat>, giai: bool, moi: bool, /// hệ trục vừa làm việc
    ax: u32, pub pop: bool, pub dong: bool }
impl Default for Xyz { fn default() -> Self { Xyz { cong: XOAY, got: vec![], giai: true, moi: false, ax: NONE, pop: false, dong: false } } }

const TRUC: u8 = 0; const NHAP: u8 = 1; const MAU: u8 = 2; const XOAY: u8 = 3; const DOI: u8 = 4; const NHO: u8 = 5; const TO: u8 = 6; const DIEM: u8 = 7; const VECTO: u8 = 8; const DOAN: u8 = 9; const DUONG: u8 = 10; const MAT: u8 = 11; const CAU: u8 = 12;
const CONG: u8 = 13; const TRU: u8 = 14; const VOHUONG: u8 = 15; const COHUONG: u8 = 16; const PHUONG2: u8 = 17; const PHUONG: u8 = 18; const PT: u8 = 19; const KC: u8 = 20; const GOC: u8 = 21; const GIAO: u8 = 22; const CHIEU: u8 = 23; const DX: u8 = 24; const VITRI: u8 = 25; const TOADO: u8 = 26; pub const TEN: u8 = 27; const GIAI: u8 = 28;
/// Phép tính trong `oxyz_lenh` ứng với từng nút.
const PHEP: [Phep; 29] = { use Phep::*; [Khong, Khong, Khong, Khong, Khong, Khong, Khong, Khong, Vecto, Doan, Duong, Mat, Cau, Cong, Tru, VoHuong, CoHuong, CungPhuong, Phuong, PhuongTrinh, KhoangCach, Goc, Giao, Chieu, DoiXung, ViTri, ToaDo, Khong, Khong] };
const NUT: [(u8, &str, f32); 29] = [(TRUC, "Hệ trục", 60.0), (NHAP, "Nhập", 52.0), (MAU, "Bài mẫu", 60.0), (XOAY, "Xoay", -52.0), (DOI, "Di chuyển", 64.0), (NHO, "Thu nhỏ", 60.0), (TO, "Phóng to", 60.0), (TEN, "Đặt tên", 60.0), (GIAI, "Lời giải", 60.0),
    (DIEM, "Điểm", -52.0), (VECTO, "Vectơ", 52.0), (DOAN, "Đoạn", 52.0), (DUONG, "Đường thẳng", 82.0), (MAT, "Mặt phẳng", 72.0), (CAU, "Mặt cầu", 60.0), (TOADO, "Tọa độ", 56.0),
    (CONG, "Cộng", -52.0), (TRU, "Trừ", 52.0), (VOHUONG, "Vô hướng", 66.0), (COHUONG, "Có hướng", 66.0), (PHUONG2, "Cùng phương", 84.0), (PHUONG, "VTCP, VTPT", -84.0), (PT, "Phương trình", 82.0), (KC, "Khoảng cách", -80.0), (GOC, "Góc", 52.0), (VITRI, "Vị trí", 52.0), (GIAO, "Giao", 52.0), (CHIEU, "Hình chiếu", 70.0), (DX, "Đối xứng", 62.0)];

pub unsafe fn icon(a: Act, l: &dyn Fn(&[P]), o: &dyn Fn(f32, f32, f32), d: &dyn Fn(f32, f32)) {
    let mui = |a: P, b: P| { l(&[a, b]); let t = (a[1] - b[1]).atan2(a[0] - b[0]); for s in [0.45f32, -0.45] { l(&[b, [b[0] + 4.6 * (t + s).cos(), b[1] + 4.6 * (t + s).sin()]]); } }; let mat = || l(&[[1., 15.], [6., 8.], [19., 8.], [14., 15.], [1., 15.]]);
    let k = match a { Act::Tool(Tool::Oxyz) => TRUC, Act::Xyz(k) => k, _ => return };
    match k {
        TRUC => { mui([8., 11.], [8., 1.5]); mui([8., 11.], [18.5, 13.5]); mui([8., 11.], [1.5, 17.5]); }
        NHAP => { l(&[[2., 4.], [18., 4.], [18., 16.], [2., 16.], [2., 4.]]); l(&[[5., 12.5], [7., 7.5], [9., 12.5]]); l(&[[12., 7.], [12., 13.]]); }
        MAU => { l(&[[4., 2.], [16., 2.], [16., 18.], [4., 18.], [4., 2.]]); for y in [6., 9.5, 13.] { l(&[[7., y], [13., y]]); } }
        XOAY => { l(&[[16.5, 6.], [13., 3.5], [8., 3.4], [4., 6.6], [3., 11.], [5., 15.], [9., 17.2], [13.5, 16.4], [16.6, 13.]]); l(&[[17., 1.8], [16.5, 6.], [12.3, 6.4]]); }
        DOI => { mui([10., 10.], [10., 1.5]); mui([10., 10.], [18.5, 10.]); mui([10., 10.], [10., 18.5]); mui([10., 10.], [1.5, 10.]); }
        NHO | TO => { o(8.5, 8.5, 6.); l(&[[13., 13.], [18., 18.]]); l(&[[5.7, 8.5], [11.3, 8.5]]); if k == TO { l(&[[8.5, 5.7], [8.5, 11.3]]); } }
        DIEM => { d(13., 5.); for i in 0..4 { let y = 7. + i as f32 * 2.6; l(&[[13., y], [13., y + 1.3]]); } l(&[[2., 12.], [13., 17.], [18.5, 13.]]); }
        VECTO => mui([3., 17.], [17., 3.]), DOAN => { l(&[[3., 16.], [17., 4.]]); d(3., 16.); d(17., 4.); } DUONG => { l(&[[1., 18.], [19., 2.]]); d(6.5, 13.1); d(13.5, 6.9); }
        MAT => { mat(); mui([10., 11.5], [10., 2.]); } CAU => { o(10., 10., 7.8); let v: Vec<P> = (0..=16).map(|i| { let t = i as f32 / 16.0 * std::f32::consts::PI; [10. + 7.8 * t.cos(), 10. + 2.6 * t.sin()] }).collect(); l(&v); }
        CONG => { mui([3., 17.], [5., 5.]); mui([3., 17.], [14., 15.]); mui([3., 17.], [16., 3.]); } TRU => { mui([3., 17.], [6., 4.]); l(&[[3., 17.], [17., 14.]]); mui([17., 14.], [6., 4.]); }
        VOHUONG => { mui([3., 16.], [9., 3.]); mui([3., 16.], [18., 16.]); d(12., 9.); } COHUONG => { mui([8., 12.], [8., 1.5]); mui([8., 12.], [18., 15.]); mui([8., 12.], [2., 18.]); l(&[[8., 9.], [11., 10.], [11., 13.]]); }
        PHUONG2 => { mui([2., 13.], [11., 3.]); mui([7., 18.], [18., 6.]); } PHUONG => { l(&[[1., 17.], [19., 9.]]); mui([6., 14.8], [14., 11.2]); mui([10., 13.], [7., 3.]); }
        PT => { l(&[[7., 2.5], [4.6, 4.], [4.6, 8.], [3., 10.], [4.6, 12.], [4.6, 16.], [7., 17.5]]); for y in [5., 10., 15.] { l(&[[9., y], [17., y]]); } }
        KC => { mat(); d(10., 2.5); l(&[[10., 2.5], [10., 11.5]]); l(&[[10., 9.], [12.5, 9.], [12.5, 11.5]]); } GOC => { l(&[[16., 3.], [3., 16.], [18., 16.]]); l(&[[8.5, 10.5], [10.4, 13.], [10.8, 16.]]); }
        GIAO => { mat(); l(&[[14., 1.], [10., 11.5]]); l(&[[8.6, 15.4], [7.6, 18.5]]); d(10., 11.5); } CHIEU => { mat(); d(10., 2.); for i in 0..3 { let y = 3.6 + i as f32 * 2.8; l(&[[10., y], [10., y + 1.5]]); } d(10., 12.); }
        DX => { l(&[[1., 10.], [19., 10.]]); d(10., 2.5); d(10., 17.5); for y in [5., 8., 12., 15.] { l(&[[10., y - 0.7], [10., y + 0.7]]); } } VITRI => { l(&[[2., 5.], [18., 8.]]); l(&[[3., 17.], [8.5, 9.2]]); l(&[[10.5, 5.], [12.5, 2.]]); }
        TOADO => { l(&[[6., 5.], [3.5, 10.], [6., 15.]]); l(&[[14., 5.], [16.5, 10.], [14., 15.]]); for x in [7., 10., 13.] { d(x, 12.); } } TEN => { l(&[[3., 17.], [9., 3.], [15., 17.]]); l(&[[5.2, 12.], [12.8, 12.]]); d(17., 4.); }
        _ => { l(&[[2., 5.], [18., 5.]]); l(&[[2., 10.], [14., 10.]]); l(&[[2., 15.], [9., 15.]]); l(&[[12., 14.5], [14., 17.], [18.5, 11.5]]); }
    }
}
fn doi(v: &mut [Seg], d: P) { for g in v { g.a = plus(g.a, d); g.b = plus(g.b, d); } }

impl App {
    pub(super) fn xyz_strip(&self, add: &mut dyn FnMut(Act, &str, f32)) { for (k, t, w) in NUT { add(Act::Xyz(k), t, w); } }
    pub(super) fn xyz_on(&self, k: u8) -> bool { match k { GIAI => self.xyz.giai, NHAP => self.entry.as_ref().is_some_and(|e| e.kind == Ask::Xyz), MAU => self.xyz.pop, _ => self.xyz.cong == k } }
    pub(super) fn xyz_hint(&self) -> String {
        if let Drag::Xyz(ax, a, b) = self.drag { let v = oxyz::toa_do_cham(&self.b.geo, ax, a, b); return format!("({}; {}; {})", v[0], v[1], v[2]); }
        self.xyz_nhac(self.xyz.got.len())
    }
    pub(super) fn xyz_nut(&self) -> &'static str { NUT.iter().find(|n| n.0 == self.xyz.cong).map_or("Oxyz", |n| n.1) }
    pub(super) fn xyz_nhac(&self, n: usize) -> String {
        let hai = |a: &str, b: &str| if n == 0 { a.to_string() } else { b.to_string() };
        match self.xyz.cong {
            TRUC => "Bấm vào chỗ đặt gốc O".into(), XOAY => "Kéo ngang hoặc dọc để xoay hình".into(), DOI => "Kéo điểm: đổi tọa độ. Kéo chỗ khác: dời cả hình".into(), DIEM => "Bấm trên mặt phẳng Oxy, giữ và kéo lên để lấy cao độ z".into(),
            VECTO => hai("Chọn điểm đầu", "Chọn điểm cuối"), DOAN => hai("Chọn điểm thứ nhất", "Chọn điểm thứ hai"), DUONG => hai("Chọn một điểm", "Chọn điểm thứ hai, đường hoặc vectơ song song, mặt phẳng vuông góc"),
            MAT => match n { 0 => "Chọn một điểm".into(), 1 => "Chọn điểm thứ hai, vectơ pháp tuyến, mặt phẳng song song hoặc đường nằm trong mặt phẳng".into(), _ => "Chọn điểm thứ ba".into() }, CAU => hai("Chọn tâm", "Chọn điểm thuộc mặt cầu, hoặc mặt phẳng tiếp xúc"),
            CONG | TRU | VOHUONG | COHUONG | PHUONG2 => hai("Chọn vectơ thứ nhất", "Chọn vectơ thứ hai"), PHUONG => "Chọn đường thẳng hoặc mặt phẳng".into(), PT => "Chọn đường thẳng, mặt phẳng hoặc mặt cầu".into(), TOADO => "Chọn điểm hoặc vectơ".into(), TEN => "Chọn chữ, rồi bấm vào điểm, đường, mặt phẳng".into(),
            CHIEU => hai("Chọn điểm hoặc đường thẳng", "Chọn mặt phẳng hoặc đường thẳng"), DX => hai("Chọn điểm", "Chọn tâm, trục hoặc mặt phẳng đối xứng"), KC => hai("Chọn điểm, đường thẳng hoặc mặt phẳng", "Chọn đối tượng thứ hai"), GOC => hai("Chọn vectơ, đường thẳng hoặc mặt phẳng", "Chọn đối tượng thứ hai"), _ => hai("Chọn đường thẳng, mặt phẳng hoặc mặt cầu", "Chọn đối tượng thứ hai"),
        }
    }
    /// Hệ trục đang thấy trên màn hình.
    fn xyz_truc(&self) -> Option<u32> { let g = &self.b.geo; let (a, b) = (self.world(self.left(), self.top()), self.world(self.g.w as f32, self.g.h as f32)); std::iter::once(self.xyz.ax).chain((0..g.n.len() as u32).rev()).find(|&i| g.n.get(i as usize).is_some_and(|n| n.k == K::Ax3 && n.vis) && { let f = oxyz::khung(g, i); f[2] > a[0] && f[0] < b[0] && f[3] > a[1] && f[1] < b[1] }) }
    /// Hệ trục ứng với chỗ bấm: khung chứa điểm ấy, không có thì hệ gần nhất đang thấy.
    fn xyz_gan(&self, p: P) -> Option<u32> { let g = &self.b.geo; let m = self.px(30.0); let mut o: Option<(f32, u32)> = None; for i in 0..g.n.len() as u32 { if g.n[i as usize].k != K::Ax3 || !g.n[i as usize].vis { continue; } let f = oxyz::khung(g, i); if p[0] > f[0] - m && p[0] < f[2] + m && p[1] > f[1] - m && p[1] < f[3] + m { let c = dist(p, [(f[0] + f[2]) / 2.0, (f[1] + f[3]) / 2.0]); if o.is_none_or(|q| c < q.0) { o = Some((c, i)); } } } o.map(|q| q.1).or_else(|| self.xyz_truc()) }

    pub(super) unsafe fn xyz_vao(&mut self) -> Result<()> { self.xyz.got.clear(); if self.xyz_truc().is_none() { self.xyz.cong = TRUC; } else if self.xyz.cong == TRUC { self.xyz.cong = XOAY; } self.open_strip() }
    pub(super) unsafe fn xyz_act(&mut self, k: u8) -> Result<()> {
        let dong = std::mem::take(&mut self.xyz.dong); self.xyz.got.clear(); self.hud_dirty = true; self.bar_dirty = true;
        match k {
            NHAP => { self.xyz.moi = false; return self.xyz_nhap(""); } MAU => if !dong { self.xyz_pop()?; }, GIAI => self.xyz.giai = !self.xyz.giai,
            NHO | TO => match self.xyz_truc() { Some(ax) => { let mut g = (*self.b.geo).clone(); let cu = oxyz::khung(&g, ax); let mut op = Op::default(); let g0 = g.clone(); let d = g.affected(&g.roots(g.n[ax as usize].i[0])); let ten = bangphan::ten::tim(&self.b, &g, &d, &[]); for &i in ten.iter().flat_map(|t| &t.ids) { let r = self.b.hide(i); self.redraw(&[r]); } if k == NHO { oxyz::doi_co(&mut g, ax, 1.0 / 1.15); } else { if ![1.15, 1.08, 1.04].into_iter().any(|z| { g = g0.clone(); oxyz::doi_co(&mut g, ax, z); self.xyz_ne(&mut g, ax, cu, &mut op) }) { self.note = "Hết chỗ phóng to. Dời hình hoặc lời giải ra xa hơn".into(); self.ten_ha(&ten, None, &mut op); return Ok(()); } } self.ten_ha(&ten, Some((&g0, &g, &d)), &mut op); if g.n[ax as usize].f[0] != self.b.geo.n[ax as usize].f[0] { self.geo_commit_op(g, op); self.xyz_luu(); } } None => self.note = "Chưa có hệ trục".into() },
            _ => { let ten = self.xyz.cong == TEN || k == TEN; self.xyz.cong = k; if ten { self.open_strip()?; } self.cursor(); }
        }
        Ok(())
    }
    unsafe fn xyz_nhap(&mut self, t: &str) -> Result<()> { self.ask(Ask::Xyz, if t.is_empty() { "Nhập tọa độ, phương trình" } else { "Bài mẫu: sửa số rồi bấm Xong" }, "A(1; 2; 3)   u = (1; 0; 2)   d: A, u   (P): x + y − 2 = 0   (P): ABC   d(A, (P))   Ctrl+Enter: vẽ", t) }
    unsafe fn xyz_luu(&mut self) { self.flush(); self.thumb_dirty = true; self.last_edit = qpc(); }

    // ---- bấm trên bảng ----
    fn xyz_vat(&self, ax: u32, w: P, diem: Option<bool>) -> Option<Vat> { oxyz::cham_vao(&self.b.geo, ax, w, self.px(20.0), diem) }
    pub(super) unsafe fn xyz_down(&mut self, w: P) -> Result<()> {
        self.hud_dirty = true; let k = self.xyz.cong;
        if k == TRUC { let mut g = (*self.b.geo).clone(); oxyz::he_truc(&mut g, w, 60.0, self.pen()); self.geo_commit(g); self.xyz_luu(); self.xyz.cong = DIEM; self.bar_dirty = true; return Ok(()); }
        let Some(ax) = self.xyz_gan(w) else { self.note = "Chưa có hệ trục. Bấm Hệ trục trước".into(); return Ok(()) }; self.xyz.ax = ax;
        if k == DIEM { self.drag = Drag::Xyz(ax, w, w); return Ok(()); }
        if k == XOAY || k == DOI {
            let g = &self.b.geo; let b = g.n[ax as usize].i[0]; let p = if k == DOI { match self.xyz_vat(ax, w, Some(true)) { Some(Vat::Diem(i)) if g.n[i as usize].k == K::P3 => Some(i), _ => None } } else { None }; let (id, whole) = match p { Some(i) => (i, false), None => (b, k == DOI) };
            let d = if whole { g.affected(&g.roots(id)) } else { let mut t = (**g).clone(); let r = t.drag(id, w, [0.0; 2]); t.affected(&r) }; let g0 = (**g).clone(); for (k, n) in g0.n.iter().enumerate() { if d[k] && n.item != NONE { let r = self.b.hide(n.item); self.g.invalidate(&r, self.v.zoom); } }
            self.drag = Drag::Geo { trail: vec![], run: None, g: g0.clone(), g0, id, whole, from: w, dirty: d, moved: false }; return Ok(());
        }
        if k == TEN { return self.xyz_ten(ax, w); }
        // đổi sang hệ trục khác giữa chừng thì chọn lại từ đầu
        let g = self.b.geo.clone(); let s = g.space(); let cung = |v: &Vat| { let i = v.nut() as usize; g.n.get(i).is_some_and(|n| if n.k == K::Seg { bangphan::khong_gian::owner(n, &s.base) } else { s.base[i] } == g.n[ax as usize].i[0]) }; if !self.xyz.got.iter().all(cung) { self.xyz.got.clear(); }
        let dau = self.xyz.got.is_empty(); let chi_diem = matches!(k, VECTO | DOAN) || dau && matches!(k, DUONG | MAT | CAU | DX) || k == MAT && self.xyz.got.len() == 2; let can_diem = matches!(k, VECTO | DOAN | DUONG | MAT | CAU);
        // bấm vào gốc O hoặc chỗ trống khi đang cần điểm thì lấy luôn điểm ở đó
        let goc = g.eval()[g.n[ax as usize].i[0] as usize]; // phép tính không dùng tới điểm thì bấm trúng đầu mút vẫn lấy vectơ, đường thẳng
        let bo_diem = matches!(k, CONG | TRU | VOHUONG | COHUONG | PHUONG2 | GOC | GIAO | PHUONG | PT); let mut hit = self.xyz_vat(ax, w, if chi_diem { Some(true) } else if bo_diem { Some(false) } else { None }); if (chi_diem || can_diem || k == KC) && dist(goc, w) < self.px(16.0) && !matches!(hit, Some(Vat::Diem(_))) { let mut t = (*g).clone(); let i = Lam { g: &mut t, ax, pen: self.pen() }.goc(); if t.n.len() > g.n.len() { self.geo_commit(t); } hit = Some(Vat::Diem(i)); }
        if hit.is_none() && can_diem { let mut t = (*g).clone(); let i = oxyz::diem(&mut t, ax, oxyz::toa_do_cham(&g, ax, w, w), self.pen()); self.geo_commit(t); hit = Some(Vat::Diem(i)); }
        let Some(v) = hit else { self.note = format!("Chưa trúng. {}", self.xyz_hint()); return Ok(()) };
        let vt = matches!(k, CONG | TRU | VOHUONG | COHUONG | PHUONG2); if vt && !matches!(v, Vat::Vt(_)) { self.note = "Cần chọn vectơ".into(); return Ok(()); } if self.xyz.got.contains(&v) { self.note = "Chọn đối tượng khác".into(); return Ok(()); } self.xyz.got.push(v);
        let du = match k { PHUONG | PT | TOADO => 1, MAT => if self.xyz.got.iter().all(|v| matches!(v, Vat::Diem(_))) { 3 } else { 2 }, _ => 2 }; if self.xyz.got.len() < du { return Ok(()); }
        let q = std::mem::take(&mut self.xyz.got); let mut t = (*g).clone(); if self.b.geo.n.len() > t.n.len() { t = (*self.b.geo).clone(); }
        match (Lam { g: &mut t, ax, pen: self.pen() }).bam(PHEP[k as usize], &q) { Ok(l) => { let chua = self.xyz.giai && !l.is_empty() && q.iter().any(|v| { let n = &g.n[v.nut().min(g.n.len() as u32 - 1) as usize]; let ro = matches!(v, Vat::Dt(..) | Vat::Vt(_)) && n.i[..2].iter().all(|i| g.n.get(*i as usize).is_some_and(|m| m.name != 0)); n.name == 0 && !ro || n.k == K::Pl3p && n.i[..3].iter().any(|i| g.n[*i as usize].name == 0) }); self.xyz_viet(t, ax, l)?; if chua { self.note = "Hình chưa đặt tên, lời giải dùng tên thường gặp".into(); } } Err(e) => { self.note = e; } } Ok(())
    }
    /// Đặt tên cho vật vừa bấm: điểm, mặt dùng chữ in; đường, vectơ dùng chữ thường.
    unsafe fn xyz_ten(&mut self, ax: u32, w: P) -> Result<()> {
        let Some(v) = self.xyz_vat(ax, w, None) else { self.note = "Chưa trúng. Bấm vào điểm, đường, mặt phẳng".into(); return Ok(()) }; let mut t = (*self.b.geo).clone(); let c = self.letter; let c = if matches!(v, Vat::Vt(_) | Vat::Dt(..)) { c & 0x80 | (c & 0x7f).to_ascii_lowercase() } else { c }; t.n[v.nut() as usize].name = c; self.geo_commit(t); self.xyz_luu();
        let c = self.letter & 0x7f; if c != 0 { self.letter = self.letter & 0x80 | if c == b'Z' { b'A' } else { c + 1 }; } self.bar_dirty = true; Ok(())
    }
    pub(super) unsafe fn xyz_up(&mut self, ax: u32, a: P, b: P) -> Result<()> { let mut g = (*self.b.geo).clone(); let v = oxyz::toa_do_cham(&g, ax, a, b); let cu = oxyz::khung(&g, ax); oxyz::diem(&mut g, ax, v, self.pen()); let mut op = Op::default(); self.xyz_ne(&mut g, ax, cu, &mut op); self.geo_commit_op(g, op); self.note = format!("Điểm ({}; {}; {})", v[0], v[1], v[2]); Ok(()) }
    /// Hình tạm khi đang đặt điểm, và vật đã chọn tô vàng.
    pub(super) fn xyz_ve(&self, v: View, out: &mut Vec<Over>) {
        if let Drag::Xyz(ax, a, b) = self.drag { let mut g = (*self.b.geo).clone(); let n = g.n.len(); let p = oxyz::toa_do_cham(&g, ax, a, b); let i = oxyz::diem(&mut g, ax, p, self.pen()); g.push(K::Cbox, [i, ax, 0, 0], [0.0; 2], self.pen()); Self::nodes(&g, |i| i >= n, v, out); }
        if self.tool == Tool::Oxyz && !self.xyz.got.is_empty() { let g = &self.b.geo; let pos = g.eval(); for q in &self.xyz.got { let i = q.nut(); let mut s = vec![]; if (i as usize) < g.n.len() { g.build(i, &pos, &mut s); if let Vat::Diem(_) = q { for g in &mut s { g.r = g.r.map(|r| r * 1.8); } } out.push((s, YELLOW, 0, v)); } } }
    }

    // ---- chừa chỗ cho chữ đã viết ----
    /// Hình vừa đổi cỡ hay thêm vật mà đè lên chữ bên cạnh thì dời ra chỗ gần nhất, mang theo ghi chú có quá nửa nằm trong khung cũ `cu`. Trả về false nếu không còn chỗ.
    unsafe fn xyz_ne(&mut self, g: &mut Geo, ax: u32, cu: [f32; 4], op: &mut Op) -> bool {
        let cua = oxyz::net_cua(&self.b.geo, ax); let r = oxyz::khung(g, ax); let l = (r[2] - r[0]).max(r[3] - r[1]); let q = Rect { x0: r[0].min(cu[0]) - l, y0: r[1].min(cu[1]) - l, x1: r[2].max(cu[2]) + l, y1: r[3].max(cu[3]) + l }; let mut o = vec![]; self.b.query(&q, &mut o); o.sort_unstable(); o.dedup();
        let (mut can, mut theo) = (vec![], vec![]); for i in o { let s = &self.b.strokes[i as usize]; if !s.alive || s.kind == NEN || cua.contains(&i) || op.on.contains(&i) { continue; } let b = [s.bbox.x0, s.bbox.y0, s.bbox.x1, s.bbox.y1]; let chung = (b[2].min(cu[2]) - b[0].max(cu[0])).max(0.0) * (b[3].min(cu[3]) - b[1].max(cu[1])).max(0.0); if chung > 0.5 * (b[2] - b[0]) * (b[3] - b[1]) { theo.push(i); } else { can.push(b); } }
        // dòng thẳng lề với chữ bên ngoài là cùng một lời giải, không phải ghi chú của hình
        let le: Vec<f32> = can.iter().map(|b| b[0]).collect(); theo.retain(|&i| { let b = self.b.strokes[i as usize].bbox; let cung = le.iter().any(|x| (x - b.x0).abs() < 6.0); if cung { can.push([b.x0, b.y0, b.x1, b.y1]); } !cung });
        let Some(d) = oxyz::tranh(r, &can, PAGE_W) else { return false }; if d == [0.0; 2] { return true; }
        // chữ của hình khác nằm gọn trong khung thì vẫn thuộc hình đó, chỉ mang theo nét viết tay và chữ
        let hinh: std::collections::HashSet<u32> = self.b.geo.n.iter().filter(|n| n.item != NONE).map(|n| n.item).collect(); if theo.iter().any(|i| hinh.contains(i)) { return false; }
        for i in g.roots(g.n[ax as usize].i[0]) { let f = &mut g.n[i as usize].f; *f = plus(*f, d); }
        for i in theo { let a = self.b.hide(i); let n = self.b.put_moved(i, Xf { k: 1.0, d }, None); let b = self.b.strokes[n as usize].bbox; self.redraw(&[a, b]); op.off.push(i); op.on.push(n); } true
    }
    /// Thả tay sau khi xoay hình hay kéo điểm.
    pub(super) unsafe fn xyz_tha(&mut self, g0: &Geo, g: &mut Geo, id: u32, dirty: &mut Vec<bool>, op: &mut Op) { let b = g.n.get(id as usize).map_or(NONE, |n| if n.k == K::Base { id } else { n.i[0] }); let Some(ax) = (0..g.n.len()).find(|&i| g.n[i].k == K::Ax3 && g.n[i].vis && g.n[i].i[0] == b) else { return }; let cu = oxyz::khung(g0, ax as u32); let o = g.eval()[b as usize]; if self.xyz_ne(g, ax as u32, cu, op) && g.eval()[b as usize] != o { *dirty = g.affected(&g.roots(b)); } }

    // ---- lời giải ----
    /// Chỗ trống để viết lời giải: bên phải hình, bên trái, rồi bên dưới.
    fn xyz_cho(&self, r: [f32; 4], z: P) -> Option<P> {
        let (t, e) = (self.world(self.left(), self.top())[1].max(0.0), self.world(0.0, self.g.h as f32 - self.hud.h)[1]); let free = |p: P| { let q = Rect { x0: p[0] - 12.0, y0: p[1] - 8.0, x1: p[0] + z[0] + 12.0, y1: p[1] + z[1] }; let mut o = vec![]; self.b.query(&q, &mut o); p[0] > 20.0 && p[0] + z[0] < PAGE_W - 20.0 && o.iter().all(|&i| { let s = &self.b.strokes[i as usize]; !s.alive || s.kind == NEN }) };
        for x in [r[2] + 45.0, r[0] - 45.0 - z[0]] { let mut y = r[1].max(t + 14.0); while y + z[1] < e.max(r[3]) { if free([x, y]) { return Some([x, y]); } y += 14.0; } } let mut y = r[3] + 35.0; for _ in 0..200 { for x in [r[0].max(60.0), 60.0] { if free([x, y]) { return Some([x, y]); } } y += 20.0; } None
    }
    /// Nhận hình mới, viết lời giải bên cạnh, tất cả là một bước hoàn tác.
    unsafe fn xyz_viet(&mut self, mut g: Geo, ax: u32, l: Loi) -> Result<()> {
        let mut op = Op::default(); if (ax as usize) < self.b.geo.n.len() { let cu = oxyz::khung(&self.b.geo, ax); let g0 = g.clone(); for k in 0..8 { g = g0.clone(); if k > 0 { oxyz::doi_co(&mut g, ax, 0.92f32.powi(k)); } if self.xyz_ne(&mut g, ax, cu, &mut op) { break; } if k == 7 { g = g0.clone(); } } }
        let r = oxyz::khung(&g, ax); let q = self.pen(); let mut day = r[3];
        if self.xyz.giai && !l.is_empty() { let mut z = 42.0; let (mut v, mut k) = oxyz_lenh::viet(&l, z, q); let most = (PAGE_W - r[2] - 70.0).max(r[0] - 70.0).max(420.0); if k[0] > most { z = (z * most / k[0]).max(32.0); (v, k) = oxyz_lenh::viet(&l, z, q); }
            if let Some(p) = self.xyz_cho(r, k) { for mut s in v { doi(&mut s, p); let i = self.b.put(q.color, q.feel.kind, &s, None); let b = self.b.strokes[i as usize].bbox; self.redraw(&[b]); op.on.push(i); } day = day.max(p[1] + k[1]); } }
        // hình hay lời giải nằm khuất phía dưới thì cuộn tới, nhưng không đẩy đỉnh hình ra khỏi màn
        self.xyz.ax = ax; let (t, e) = (self.world(0.0, self.top())[1], self.world(0.0, self.g.h as f32 - self.hud.h)[1]); let k = (day + 30.0 - e).min(r[1] - 25.0 - t); if k > 0.0 { self.glide_y = k * self.v.zoom; }
        self.geo_commit_op(g, op); self.xyz_luu(); Ok(())
    }
    pub(super) unsafe fn xyz_answer(&mut self, t: &str) -> Result<Option<String>> {
        let q = self.pen(); let cu = if self.xyz.moi { None } else { self.xyz_truc() }; let mut g = (*self.b.geo).clone(); let (ax, l) = match oxyz_lenh::chay(&mut g, cu, [0.0; 2], t, q) { Ok(r) => r, Err(e) => return Ok(Some(e)) };
        if cu.is_some() { oxyz_lenh::vua(&mut g, ax, [1050.0, 920.0], false); } else {
            // hệ mới: chừa chỗ cho lời giải bên phải rồi đặt cả khối vào chỗ trống
            let h = (self.g.h as f32 - self.hud.h - self.top()) / self.v.zoom - 70.0; oxyz_lenh::vua(&mut g, ax, [820.0, h.clamp(420.0, 820.0)], true); let r = oxyz::khung(&g, ax); let w = if self.xyz.giai && !l.is_empty() { oxyz_lenh::viet(&l, 42.0, q).1 } else { [0.0; 2] }; let k = [(r[2] - r[0] + if w[0] > 0.0 { 45.0 + w[0] } else { 0.0 }).min(PAGE_W - 70.0), (r[3] - r[1]).max(w[1])];
            let c = self.cho_trong(k); let c = [c[0].clamp(k[0] / 2.0 + 25.0, (PAGE_W - 25.0 - k[0] / 2.0).max(k[0] / 2.0 + 25.0)), c[1]]; let b = g.n[ax as usize].i[0]; let o = g.n[b as usize].i[0] as usize; let d = [c[0] - k[0] / 2.0 - r[0], c[1] - k[1] / 2.0 - r[1]]; g.n[o].f = plus(g.n[o].f, d);
        }
        self.xyz_viet(g, ax, l)?; self.xyz.moi = false; self.typed.remove(&Ask::Xyz); self.xyz.cong = XOAY; self.open_strip()?; self.entry = None; self.bar_dirty = true; self.hud_dirty = true; Ok(None)
    }

    // ---- bảng bài mẫu ----
    unsafe fn xyz_pop(&mut self) -> Result<()> {
        let s = self.s; let cot = 3; let hang = BAI.len().div_ceil(cot); let (w, h) = (214.0, 32.0); self.pbtns.clear(); for (i, b) in BAI.iter().enumerate() { let (x, y) = (8.0 + (i / hang) as f32 * w, 8.0 + (i % hang) as f32 * h); self.pbtns.push(Btn { r: [x * s, y * s, (x + w) * s, (y + h) * s], a: Act::XyzBai(i as u8), label: b.0.into() }); }
        self.pop = Some(self.g.panel((cot as f32 * w + 16.0) * s, (hang as f32 * h + 16.0) * s)?); self.lab.pop = false; self.xyz.pop = true; self.pop_dirty = true; self.dirty = true; Ok(())
    }
    pub(super) unsafe fn xyz_bai(&mut self, i: u8) -> Result<()> { self.pop = None; self.xyz.pop = false; self.xyz.dong = false; let Some(b) = BAI.get(i as usize) else { return Ok(()) }; self.xyz.moi = true; self.xyz_nhap(b.1) }
    pub(super) fn xyz_pop_pos(&self) -> (f32, f32) { let w = self.pop.as_ref().map_or(0.0, |p| p.w); let x = self.left() + self.sbtns.iter().find(|b| b.a == Act::Xyz(MAU)).map_or(0.0, |b| b.r[0]); (x.min(self.g.w as f32 - w - 6.0).max(self.left() + 6.0).floor(), (self.top() + 4.0 * self.s).floor()) }
    pub(super) unsafe fn xyz_draw(&mut self) -> Result<()> {
        let Some(pan) = &self.pop else { return Ok(()) }; let s = self.s; let f = self.g.font(13.0 * s, false)?;
        self.g.draw(pan, |p| { p.round([0.0, 0.0, pan.w, pan.h], 4.0 * s, [0.72, 0.74, 0.77, 1.0]); p.round([1.0, 1.0, pan.w - 1.0, pan.h - 1.0], 3.5 * s, BAR); for b in &self.pbtns { let r = b.r; p.text(&b.label, &f, [r[0] + 10.0 * s, r[1] + 7.0 * s, r[2], r[3]], TXT); } })?; self.pop_dirty = false; Ok(())
    }
}
