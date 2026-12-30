//! Nút Hóa và nút Lý, dùng chung một bộ: bảng chọn hình, đặt hình lên bảng, gõ phương trình và tên chất.
//! Là mô-đun con của `app` nên dùng thẳng trạng thái của App. Phần dựng nét nằm ở `hinhmau`, `mau`, `hoa`, `huuco`.
use super::{ly_ui::KEO, *};
use bangphan::{dongphan::{self, Loai}, ly, lewis, nguyento, oxihoa, hinhmau::{self, Dat}, hoa, hopchat::{self, Cach, LOP}, huuco::Kieu, lienket, mau::{MAU, NHOM}, phanung, phuc};

#[derive(Clone, PartialEq)]
pub enum Pick { Trong, Mau(usize), /// tên chất, SMILES hoặc công thức phức chất, kèm tên để ghi dưới hình
    Chat(String, String), /// số hiệu nguyên tử, 0 là cả bảng tuần hoàn
    Nt(usize), /// hình Lý kéo được
    Ly(usize) }
/// Ô trong bảng chọn: hình thu nhỏ đã dựng sẵn, theo gốc của bảng.
pub struct Lab { pub tab: u8, khac: u8, pub pick: Pick, kieu: Kieu, vong: bool, long: bool, giu: bool, pub pop: bool, pub dong: bool, nho: Vec<Seg>, mut_: Vec<(u32, u32, P)>, /// đang nhập gì ở ô phương trình, và lấy gì từ bảng tuần hoàn
    go: u8, lay: u8, /// hình Lý đang làm việc (trang, nút) và các cờ cho hình mới
    pub ly: Option<(u32, u32)>, pub co: u32, /// thẻ chất đang mở, viết cả phương trình, ghi tên dưới hình
    lop: usize, ct_the: usize, pt: bool, ten: bool, /// công thức đang tìm đồng phân, kết quả, loại chất đang mở
    ct: String, dp: Vec<(String, Vec<(String, String)>)>, cau: Vec<usize>, dl: usize, ghi_chu: String, /// bài Năng lượng, điện hóa đang nhập, và chữ nhập lần trước của từng bài
    bai: usize, bai_cu: std::collections::HashMap<usize, String> }
impl Lab { pub fn la_lewis(&self) -> bool { self.go == 4 } }
impl Default for Lab { fn default() -> Self { Lab { tab: 0, khac: 2, pick: Pick::Trong, kieu: Kieu::Gon, vong: true, long: true, giu: false, pop: false, dong: false, nho: vec![], mut_: vec![], go: 0, lay: 0, ly: None, co: ly::SO_LIEU, lop: 0, ct_the: 0, pt: false, ten: false, ct: String::new(), dp: vec![], cau: vec![], dl: 0, ghi_chu: String::new(), bai: 0, bai_cu: Default::default() } } }

/// Trang các chất nằm sau các nhóm hình; polymer và phức chất là hai thẻ cuối của trang này. `DPHAN`: tìm đồng phân.
const VONG: u8 = NHOM.len() as u8; const DPHAN: u8 = 30; const POLI: usize = LOP.len(); const PHUC: usize = POLI + 1;
/// Trang gồm các chất, không phải hình mẫu trong `MAU`.
fn la_chat(tab: u8) -> bool { matches!(tab, VONG | DPHAN) }
/// Bảng tuần hoàn: bảng chọn là 118 ô nguyên tố.
const BTH: u8 = 20;
/// Nhóm Năng lượng, điện hóa: chọn hình thì mở ô nhập số liệu.
const PU: u8 = 21;
/// Nhóm Nguyên tử, liên kết: hai thẻ là bài nhập số liệu (`lienket`), thẻ cuối là phân tử và tinh thể xoay được (`phantu`).
pub const CT: u8 = 22; const CT_THE: [&str; 3] = ["Nguyên tử, bán kính", "Liên kết, lai hóa", "Phân tử, tinh thể xoay được"]; const CT_CAT: usize = 9;
/// Các nhóm ở hàng nút của Hóa và của Lý: số nhóm, tên ngắn, bề rộng (số âm: có vạch ngăn phía trước).
/// Thêm nhóm mới thì thêm một dòng vào đúng môn, không thêm nút lên hàng trên cùng.
const HOA: &[(u8, &str, f32)] = &[(0, "Dụng cụ Hóa", 76.0), (1, "Thí nghiệm", 66.0), (BTH, "Bảng tuần hoàn", 66.0), (CT, "Nguyên tử, liên kết", 78.0), (VONG, "Hữu cơ, phức chất", -78.0), (DPHAN, "Đồng phân", 66.0), (PU, "Năng lượng, điện hóa", -78.0)];
const LY: &[(u8, &str, f32)] = &[(2, "Cơ học", 60.0), (3, "Mạch điện", 66.0), (4, "Điện từ", 60.0), (5, "Quang, sóng", 76.0), (6, "Nhiệt, hạt nhân", 94.0), (KEO, "Hình kéo được", -86.0)];
/// Các nút riêng của phần hữu cơ; số nhỏ hơn là thẻ trong bảng chọn.
const PT: u8 = 100; const TEN: u8 = 101; const HET: u8 = 102; const TIM: u8 = 103;
fn trong(tab: u8) -> Vec<u16> { if tab == PU { (0..phanung::BAI.len() as u16).collect() } else if tab == KEO { ly::THU_TU.to_vec() } else { (0..MAU.len()).filter(|&i| MAU[i].nhom == tab).map(|i| i as u16).collect() } }
fn doi(v: &mut [Seg], d: P) { for g in v { g.a = plus(g.a, d); g.b = plus(g.b, d); } }
fn lon(r: &Rect) -> P { [r.x1 - r.x0, r.y1 - r.y0] }

pub unsafe fn icon(a: Act, l: &dyn Fn(&[P]), o: &dyn Fn(f32, f32, f32)) {
    let binh = || { l(&[[7.5, 2.5], [12.5, 2.5]]); l(&[[8.5, 2.5], [8.5, 8.], [3.5, 17.], [16.5, 17.], [11.5, 8.], [11.5, 2.5]]); };
    match a {
        Act::Tool(Tool::Lab) => { binh(); l(&[[6., 12.7], [14., 12.7]]); }
        Act::Tool(Tool::Ly) => { l(&[[3., 3.], [17., 3.]]); l(&[[10., 3.], [5., 13.]]); o(4.2, 14.8, 2.4); for k in 0..3 { let y = 6.0 + 3.5 * k as f32; l(&[[10., y], [10., y + 1.8]]); } }
        Act::Lab(0) => { l(&[[3., 3.], [4.5, 4.5], [4.5, 17.], [15.5, 17.], [15.5, 4.5], [17., 3.]]); l(&[[4.5, 9.], [15.5, 9.]]); }
        Act::Lab(1) => { binh(); l(&[[11.5, 4.5], [18., 4.5], [18., 10.]]); }
        Act::Lab(2) => { l(&[[2., 17.], [18., 17.], [18., 7.], [2., 17.]]); l(&[[8., 13.2], [6., 10.], [10.2, 7.4], [12.2, 10.6]]); }
        Act::Lab(3) => { l(&[[1., 10.], [4., 10.]]); l(&[[16., 10.], [19., 10.]]); l(&[[4., 6.5], [16., 6.5], [16., 13.5], [4., 13.5], [4., 6.5]]); }
        Act::Lab(4) => { l(&[[4., 17.], [4., 8.], [6., 4.], [10., 2.5], [14., 4.], [16., 8.], [16., 17.], [12., 17.], [12., 8.], [10., 6.5], [8., 8.], [8., 17.], [4., 17.]]); l(&[[4., 13.], [8., 13.]]); l(&[[12., 13.], [16., 13.]]); }
        Act::Lab(5) => { l(&[[10., 2.], [12.2, 6.], [12.8, 10.], [12.2, 14.], [10., 18.], [7.8, 14.], [7.2, 10.], [7.8, 6.], [10., 2.]]); l(&[[1., 6.], [10., 6.], [19., 12.]]); }
        Act::Lab(6) => { o(10., 10., 2.); for k in 0..3 { let t = k as f32 * std::f32::consts::PI / 3.0; let v: Vec<P> = (0..=20).map(|i| { let q = i as f32 / 20.0 * std::f32::consts::TAU; plus([10.0; 2], turn([8.5 * q.cos(), 3.2 * q.sin()], t)) }).collect(); l(&v); } }
        Act::Lab(VONG) => { l(&[[10., 2.], [17., 6.], [17., 14.], [10., 18.], [3., 14.], [3., 6.], [10., 2.]]); o(10., 10., 4.3); }
        Act::Lab(DPHAN) => { l(&[[1., 6.], [5., 3.], [9., 6.], [13., 3.], [17., 6.]]); l(&[[3., 17.], [8., 14.], [13., 17.]]); l(&[[8., 14.], [8., 9.5]]); }
        Act::LabHuu(PT) => { l(&[[1., 7.], [6., 7.]]); l(&[[8., 7.], [19., 7.]]); l(&[[15.5, 4.], [19., 7.], [15.5, 10.]]); l(&[[3., 15.5], [17., 15.5]]); }
        Act::LabHuu(TEN) => { l(&[[10., 2.], [15., 5.], [15., 10.], [10., 13.], [5., 10.], [5., 5.], [10., 2.]]); l(&[[3., 17.5], [17., 17.5]]); }
        Act::Lab(PU) => { l(&[[2., 2.], [2., 18.], [18.5, 18.]]); l(&[[4., 11.], [6.5, 11.], [8., 8.], [9.5, 4.5], [10.8, 4.5], [12.3, 8.], [13.8, 13.], [15., 15.], [18., 15.]]); }
        Act::Lab(CT) => { o(6., 10., 3.4); o(14., 10., 3.4); let bau = |x: f32| (0..=20).map(|i| { let q = i as f32 / 20.0 * std::f32::consts::TAU; [x + 2.2 * q.sin(), 10.0 - 7.5 * q.cos()] }).collect::<Vec<P>>(); l(&bau(10.0)); }
        Act::Lab(KEO) => { l(&[[1., 10.], [19., 10.]]); l(&[[7., 2.], [7., 18.]]); l(&[[5., 4.], [7., 2.], [9., 4.]]); l(&[[5., 16.], [7., 18.], [9., 16.]]); l(&[[1., 5.], [7., 5.], [13., 14.]]); o(15., 15.5, 2.6); }
        Act::LyLam(0) => { l(&[[2., 4.], [18., 4.]]); l(&[[2., 9.], [13., 9.]]); l(&[[2., 14.], [16., 14.]]); }
        Act::LyLam(1) => { l(&[[2., 5.], [18., 5.], [18., 15.], [2., 15.], [2., 5.]]); l(&[[6., 8.], [6., 12.]]); l(&[[10., 8.7], [15., 8.7]]); l(&[[10., 11.3], [15., 11.3]]); }
        Act::LyLam(2) => l(&[[6., 3.], [16., 10.], [6., 17.], [6., 3.]]),
        Act::LyLam(_) => { l(&[[3., 16.], [16., 4.]]); l(&[[10.5, 4.5], [16., 4.], [15.2, 9.5]]); }
        Act::Lab(BTH) => { l(&[[2., 3.], [2., 17.], [18., 17.], [18., 3.], [13., 3.], [13., 8.], [6., 8.], [6., 3.], [2., 3.]]); l(&[[2., 12.5], [18., 12.5]]); l(&[[6., 8.], [6., 17.]]); l(&[[13., 8.], [13., 17.]]); }
        Act::LabKieu(0) => l(&[[2., 13.], [7., 7.], [13., 13.], [18., 7.]]),
        Act::LabKieu(1) => { l(&[[7., 6.5], [5.5, 5.], [3., 5.5], [2., 8.], [2., 12.], [3., 14.5], [5.5, 15.], [7., 13.5]]); l(&[[11., 5.], [11., 15.]]); l(&[[17., 5.], [17., 15.]]); l(&[[11., 10.], [17., 10.]]); }
        Act::LabKieu(_) => { l(&[[12.5, 8.], [10., 7.], [7.8, 8.6], [7.8, 11.4], [10., 13.], [12.5, 12.]]); l(&[[10., 1.], [10., 4.5]]); l(&[[10., 15.5], [10., 19.]]); l(&[[1., 10.], [5., 10.]]); l(&[[15., 10.], [19., 10.]]); }
        Act::LabVong => { l(&[[10., 2.], [17., 6.], [17., 14.], [10., 18.], [3., 14.], [3., 6.], [10., 2.]]); l(&[[10., 5.], [14.4, 7.5]]); l(&[[14.4, 12.5], [10., 15.]]); l(&[[5.6, 7.5], [5.6, 12.5]]); }
        Act::LabLong => { l(&[[4., 3.], [4., 17.], [16., 17.], [16., 3.]]); for t in [8., 11., 14.] { l(&[[6., t], [14., t]]); } }
        Act::LabGiu => { l(&[[3., 3.], [9., 3.], [9., 9.], [3., 9.], [3., 3.]]); l(&[[11., 11.], [17., 11.], [17., 17.], [11., 17.], [11., 11.]]); l(&[[14., 3.], [14., 8.]]); l(&[[11.5, 5.5], [16.5, 5.5]]); l(&[[6., 11.5], [6., 16.5]]); l(&[[3.5, 14.], [8.5, 14.]]); }
        Act::LabGo(0) => { l(&[[1., 7.], [5., 7.]]); l(&[[3., 5.], [3., 9.]]); l(&[[8., 7.], [19., 7.]]); l(&[[15.5, 4.], [19., 7.], [15.5, 10.]]); l(&[[2., 15.5], [18., 15.5]]); }
        Act::LabGo(2) => { l(&[[2., 13.], [18., 13.]]); l(&[[14.5, 10.], [18., 13.], [14.5, 16.]]); l(&[[3., 5.5], [8., 5.5]]); l(&[[5.5, 3.], [5.5, 8.]]); l(&[[12., 5.5], [17., 5.5]]); }
        Act::LabGo(3) => { l(&[[1., 15.], [7., 15.], [4., 12.]]); o(12., 12., 5.0); l(&[[9.8, 12.], [14.2, 12.]]); l(&[[12., 9.8], [12., 14.2]]); l(&[[3., 5.], [8., 5.]]); }
        Act::LabGo(4) => { o(10., 11., 3.4); for (x, y) in [(8., 4.), (12., 4.), (8., 18.), (12., 18.)] { o(x, y, 0.7); } l(&[[1., 11.], [5., 11.]]); l(&[[15., 11.], [19., 11.]]); }
        Act::LabNt(0) => { l(&[[3., 3.], [17., 3.], [17., 17.], [3., 17.], [3., 3.]]); l(&[[7.5, 14.], [7.5, 7.], [12.5, 14.], [12.5, 7.]]); }
        Act::LabNt(1) => { l(&[[3., 8.], [5., 6.], [5., 16.]]); l(&[[13., 9.], [10.5, 8.], [9., 10.], [13., 13.], [11.5, 16.], [8.5, 15.]]); l(&[[15., 4.], [17., 3.], [17., 5.], [15., 7.5], [18., 7.5]]); }
        Act::LabNt(2) => { l(&[[1., 5.], [19., 5.], [19., 15.], [1., 15.], [1., 5.]]); l(&[[10., 5.], [10., 15.]]); l(&[[4., 13.], [4., 7.5]]); l(&[[7., 7.], [7., 12.5]]); l(&[[14.5, 13.], [14.5, 7.5]]); }
        Act::LabNt(_) => { o(10., 10., 2.2); o(10., 10., 5.2); o(10., 10., 8.4); }
        Act::LabGo(_) => { l(&[[5., 3.], [15., 3.]]); l(&[[10., 3.], [10., 13.]]); l(&[[3., 17.], [17., 17.]]); }
        _ => {}
    }
}

impl App {
    pub(super) fn lab_strip(&self, add: &mut dyn FnMut(Act, &str, f32)) {
        for &(t, ten, w) in if self.tool == Tool::Ly { LY } else { HOA } { add(Act::Lab(t), ten, w); }
        if self.ly_dang() { self.ly_strip(add); if self.tool == Tool::Ly { return; } }
        else { add(Act::LabGiu, "Đặt nhiều lần", -78.0); } if self.tool == Tool::Ly { return; }
        add(Act::LabGo(0), "Nhập PTHH", -72.0); add(Act::LabGo(2), "Thăng bằng e", 80.0); add(Act::LabGo(3), "Ion rút gọn", 72.0); add(Act::LabGo(4), "Lewis", 54.0); add(Act::LabGo(1), "Nhập tên chất", 78.0);
        if self.lab.tab == BTH { for (i, (t, w)) in [("Ô nguyên tố", -74.0), ("Cấu hình e", 68.0), ("Ô orbital", 62.0), ("Mô hình nguyên tử", 104.0)].into_iter().enumerate() { add(Act::LabNt(i as u8), t, w); } }
        else if la_chat(self.lab.tab) {
            if self.co_kieu() { add(Act::LabKieu(0), "Khung", -52.0); add(Act::LabKieu(1), "Thu gọn", 56.0); add(Act::LabKieu(2), "Đầy đủ", 56.0); add(Act::LabVong, "Nối đôi", 56.0); }
            if self.the(POLI) { add(Act::LabHuu(PT), "Phương trình", -84.0); } if !self.the(PHUC) { add(Act::LabHuu(TEN), "Ghi tên", 56.0); }
        }
        else if self.lab.tab < 2 { add(Act::LabLong, "Chất lỏng", -64.0); }
    }
    /// Vào Hóa hoặc Lý: mở lại nhóm dùng lần trước của môn đó.
    pub(super) unsafe fn lab_vao(&mut self, t: Tool) -> Result<()> {
        let nhom = if t == Tool::Ly { LY } else { HOA }; if !nhom.iter().any(|n| n.0 == self.lab.tab) { std::mem::swap(&mut self.lab.tab, &mut self.lab.khac); if !nhom.iter().any(|n| n.0 == self.lab.tab) { self.lab.tab = nhom[0].0; } self.lab.pick = Pick::Trong; }
        self.open_strip()?; if self.ly_dang() && self.ly_co_hinh() { return Ok(()); } self.lab_pop()
    }
    /// Đang mở thẻ `k` (polymer, phức chất) của trang các chất.
    fn the(&self, k: usize) -> bool { self.lab.tab == VONG && self.lab.lop == k }
    /// Trang có ba kiểu vẽ khung, thu gọn, đầy đủ.
    fn co_kieu(&self) -> bool { la_chat(self.lab.tab) && !self.the(POLI) && !self.the(PHUC) }
    pub(super) fn lab_on(&self, a: Act) -> bool { match a { Act::Lab(t) => self.lab.tab == t, Act::LabKieu(k) => self.lab.kieu as u8 == k, Act::LabVong => !self.lab.vong, Act::LabLong => self.lab.long, Act::LabGiu => self.lab.giu, Act::LabNt(k) => self.lab.lay == k, Act::LyLam(k) => self.ly_on(k), Act::LabHuu(PT) => self.lab.pt, Act::LabHuu(TEN) => self.lab.ten, Act::LabHuu(TIM) => self.entry.as_ref().is_some_and(|e| e.kind == Ask::DongPhan), Act::LabGo(k) => self.entry.as_ref().is_some_and(|e| if k == 1 { e.kind == Ask::HuuCo } else { e.kind == Ask::HoaPt && self.lab.go == k }), _ => false } }
    fn lab_ten(&self) -> String { match &self.lab.pick { Pick::Mau(i) => MAU[*i].ten.into(), Pick::Chat(s, t) => if s.contains(']') { phuc::dep(s) } else if t.is_empty() { s.clone() } else { t.clone() }, Pick::Nt(0) => "Bảng tuần hoàn".into(), Pick::Nt(z) => nguyento::tom_tat(*z), _ => String::new() } }
    pub(super) fn lab_hint(&self) -> String {
        if self.ly_dang() { return self.ly_hint(); }
        match &self.lab.pick { Pick::Trong if self.lab.tab == BTH => "Chọn nguyên tố".into(), Pick::Trong if self.lab.tab == DPHAN => if self.lab.ghi_chu.is_empty() { "Nhập công thức phân tử để tìm đồng phân".into() } else { self.lab.ghi_chu.clone() }, Pick::Trong => "Chọn nhóm, rồi chọn hình".into(), Pick::Nt(_) => format!("{}. Bấm để đặt", self.lab_ten()), Pick::Mau(i) if !matches!(MAU[*i].dat, Dat::Khung) => format!("{}: kéo từ đầu này sang đầu kia", self.lab_ten()), _ => format!("{}: bấm để đặt, hoặc kéo khung", self.lab_ten()) }
    }
    unsafe fn lab_again(&mut self) -> Result<()> { if self.pop.is_some() && self.lab.pop { self.lab_pop()?; } Ok(()) }
    pub(super) unsafe fn lab_act(&mut self, a: Act) -> Result<()> {
        let dong = std::mem::take(&mut self.lab.dong);
        match a {
            Act::Lab(t) => { let same = self.lab.tab == t; if matches!(self.lab.tab, KEO | CT) != matches!(t, KEO | CT) { self.lab.pick = Pick::Trong; } self.lab.tab = t; self.open_strip()?; if t == DPHAN && self.lab.dp.is_empty() { return self.lab_hoi(); } if !(same && dong) { self.lab_pop()?; } }
            Act::LabNt(k) => { self.lab.lay = k; if dong { self.lab_pop()?; } }
            Act::LabPick(i) if self.lab.tab == PU => return self.pu_hoi(i as usize),
            Act::LabPick(i) if self.lab.tab == CT => { let i = i as usize; let Some(b) = lienket::BAI.get(i) else { self.lab.pick = Pick::Ly(ly::PHAN_TU + i - lienket::BAI.len()); self.pop = None; return self.lab_again() }; let k = phanung::LIEN_KET + i;
                if !b.mau.is_empty() { return self.pu_hoi(k); } self.pop = None; self.lab.bai = k; if let Some(e) = self.pu_ve("")? { self.note = e; self.hud_dirty = true; } return Ok(()); }
            Act::LabPick(i) => { self.lab.pick = if self.lab.tab == BTH { Pick::Nt(i as usize) } else if self.lab.tab == KEO { Pick::Ly(i as usize) } else if la_chat(self.lab.tab) { let Some((t, s)) = self.lab_ds().into_iter().nth(i as usize) else { return Ok(()) }; Pick::Chat(s, t) } else { Pick::Mau(i as usize) }; self.pop = None; }
            Act::LabHuu(PT) => { self.lab.pt = !self.lab.pt; if dong { self.lab_pop()?; } }
            Act::LabHuu(TEN) => { self.lab.ten = !self.lab.ten; if dong { self.lab_pop()?; } }
            Act::LabHuu(HET) => return self.lab_het(),
            Act::LabHuu(TIM) => return self.lab_hoi(),
            Act::LabHuu(k) => { if self.lab.tab == DPHAN { self.lab.dl = k as usize; self.lab.pick = Pick::Trong; self.lab_dem(); } else if self.lab.tab == CT { self.lab.ct_the = k as usize; } else { self.lab.lop = k as usize; self.open_strip()?; } self.lab_pop()?; self.hud_dirty = true; return Ok(()); }
            Act::LabKieu(k) => { self.lab.kieu = [Kieu::Khung, Kieu::Gon, Kieu::Du][k as usize % 3]; if dong { self.lab_pop()?; } }
            Act::LabVong => { self.lab.vong = !self.lab.vong; if dong { self.lab_pop()?; } }
            Act::LabLong => { self.lab.long = !self.lab.long; if dong { self.lab_pop()?; } }
            Act::LabGiu => { self.lab.giu = !self.lab.giu; if dong { self.lab_pop()?; } }
            Act::LabGo(k @ 2..=4) => { if k != self.lab.go { self.typed.remove(&Ask::HoaPt); } self.lab.go = k; let (t, v) = [("Lập phương trình theo thăng bằng electron", "Ví dụ: Cu + HNO3 -> Cu(NO3)2 + NO + H2O. Nhập một chất: chỉ ghi số oxi hóa"), ("Phương trình ion rút gọn", "Nhập phương trình phân tử, ví dụ: BaCl2 + Na2SO4 -> BaSO4 + NaCl"), ("Công thức electron và công thức Lewis", "Nhập phân tử hoặc ion, ví dụ: H2O, SO2, NH4+, SO42-")][k as usize - 2]; return self.ask(Ask::HoaPt, t, v, ""); }
            Act::LabGo(0) => { if self.lab.go != 0 { self.typed.remove(&Ask::HoaPt); } self.lab.go = 0; return self.ask(Ask::HoaPt, "Phương trình hóa học", "Ví dụ: Fe + HCl ->[t°] FeCl2 + H2^ | 0,1 (số mol). Khí: ^, kết tủa: v. Ba dòng mol: | bd 0,1 0,3", ""); }
            Act::LabGo(_) => return self.ask(Ask::HuuCo, "Tên chất, công thức hoặc mã SMILES", "Ví dụ: toluene, axit axetic, nylon-6,6, Gly-Ala-Val, [Cu(NH3)4]2+", ""),
            _ => {}
        }
        self.lab_again()
    }
    /// Mở bảng chọn của nhóm đang chọn, chia cột vừa màn hình.
    pub(super) unsafe fn lab_pop(&mut self) -> Result<()> {
        if !self.ui { return Ok(()); } if self.lab.tab == BTH { return self.lab_bang(); }
        let s = self.s; let chat = la_chat(self.lab.tab); let q = Pen { base: 1.25 * s, feel: Feel { kind: 0, direction: false, contrast: 0.0 }, ..self.pen() }; let maxw = (self.g.w as f32 - self.left()) / s - 28.0;
        // thẻ nhóm ở đầu bảng: nhóm chất hữu cơ, hoặc các loại đồng phân
        let mut the: Vec<(u8, String)> = match self.lab.tab { VONG => LOP.iter().copied().chain(["Polymer", "Phức chất"]).enumerate().map(|(k, t)| (k as u8, t.into())).collect(), CT => CT_THE.iter().enumerate().map(|(k, t)| (k as u8, t.to_string())).collect(), DPHAN => self.lab.dp.iter().enumerate().map(|(k, l)| (k as u8, format!("{} ({})", l.0, l.1.len()))).collect(), _ => vec![] };
        if self.lab.tab == DPHAN { the.push((HET, "Đặt tất cả".into())); the.push((TIM, "Nhập công thức khác".into())); } let mut ot = vec![]; let (mut x, mut y0) = (8.0, 8.0); for (k, t) in the { let w = t.chars().count() as f32 * 6.6 + 20.0; if x + w > maxw.max(300.0) { x = 8.0; y0 += 30.0; } ot.push(Btn { r: [x * s, y0 * s, (x + w) * s, (y0 + 26.0) * s], a: Act::LabHuu(k), label: t }); x += w + 4.0; } let hdau = if ot.is_empty() { 0.0 } else { y0 + 26.0 }; let rdau = ot.iter().map(|b| b.r[2] / s).fold(0.0, f32::max);
        let c = Cach { pt: false, ..self.lab_cach() }; let ds: Vec<(u16, String, Option<Vec<Seg>>)> = if chat { self.lab_ds().into_iter().enumerate().map(|(i, (t, k))| (i as u16, if self.the(PHUC) { let d = phuc::dep(&k); if t.is_empty() { d } else { format!("{t}-{d}") } } else { t }, Some(hopchat::ve(&k, c, Pen { base: 3.0, ..q }).unwrap_or_default()))).collect() } else { let q3 = Pen { base: 3.0, ..q }; let n = lienket::BAI.len(); let o = if self.lab.tab == CT { match self.lab.ct_the { 0 => 0..CT_CAT, 1 => CT_CAT..n, _ => n..n + ly::HINH.len() - ly::PHAN_TU }.map(|i| i as u16).collect() } else { trong(self.lab.tab) };
            o.into_iter().map(|i| { let l = i as usize; if self.lab.tab == CT && l >= n { let l = l - n + ly::PHAN_TU; (i, ly::HINH[l].ten.to_string(), Some(bangphan::ly_ve::ve(l, &ly::mac_dinh(l), 0, q3))) } else if matches!(self.lab.tab, PU | CT) { let l = if self.lab.tab == CT { l + phanung::LIEN_KET } else { l }; let Some(b) = phanung::bai(l) else { return (i, String::new(), None) }; (i, b.ten.to_string(), Some(phanung::dung(l, b.mau, Pen { base: 3.0, ..q }).ok().and_then(|r| r.vat.into_iter().next()).unwrap_or_default())) } else if self.lab.tab == KEO { (i, ly::HINH[l].ten.to_string(), Some(bangphan::ly_ve::ve(l, &ly::mac_dinh(l), 0, Pen { base: 3.0, ..q }))) } else { (i, MAU[l].ten.to_string(), None) } }).collect() };
        let maxh = (self.g.h as f32 - self.top() - self.hud.h) / s - 24.0 - hdau; let (mut w, mut h, n0) = if ds.len() < 30 { (134.0f32, 108.0, 6) } else { (100.0, 82.0, 8) };
        // tên dài thì ô rộng hơn
        if chat { let dai = ds.iter().map(|d| d.1.chars().count()).max().unwrap_or(0) as f32; w = w.max((dai * 6.2 + 8.0).min(190.0)); } let hep = if chat { (w * 0.8).max(70.0) } else { 70.0 };
        let most = ((maxw / w) as usize).max(3); let mut n = n0.min(most); while n < most && ds.len().div_ceil(n) as f32 * h > maxh { n += 1; } let row = ds.len().div_ceil(n) as f32; if row * h > maxh { h = (maxh / row).max(44.0); }
        // màn nhỏ: ô hẹp hơn nhưng vẫn đủ hết hình
        if row * h > maxh { n = ((maxw / hep) as usize).max(1); w = hep; h = (maxh / ds.len().div_ceil(n) as f32).max(38.0); }
        self.pbtns.clear(); self.lab.nho.clear(); let row = ds.len().div_ceil(n) as f32; let cot = n.min(ds.len()) as f32; self.pbtns.extend(ot);
        for (k, (i, ten, g)) in ds.into_iter().enumerate() {
            let (x, y) = (8.0 + (k % n) as f32 * w, hdau + 8.0 + (k / n) as f32 * h); let r = [(x + 2.0) * s, (y + 2.0) * s, (x + w - 2.0) * s, (y + h - 2.0) * s];
            let (tw, th) = (r[2] - r[0] - 12.0 * s, r[3] - r[1] - 24.0 * s); let mut g = match g { None => hinhmau::thu_nho(&MAU[i as usize], tw, th, q), Some(g) => hinhmau::vua(&g, tw, th, q.base) };
            doi(&mut g, [r[0] + 6.0 * s, r[1] + 4.0 * s]); self.lab.nho.extend(g); self.pbtns.push(Btn { r, a: Act::LabPick(i), label: ten });
        }
        self.pop = Some(self.g.panel(((cot * w).max(rdau - 8.0) + 16.0) * s, (row * h + 16.0 + hdau) * s)?); self.lab.pop = true; self.xyz.pop = false; self.pop_dirty = true; self.dirty = true; Ok(())
    }
    fn lab_cach(&self) -> Cach { Cach { kieu: self.lab.kieu, vong: self.lab.vong, pt: self.lab.pt } }
    /// Các chất của trang đang mở: tên, chuỗi để vẽ.
    fn lab_ds(&self) -> Vec<(String, String)> {
        match self.lab.tab { VONG if self.lab.lop < POLI => hopchat::cua_lop(self.lab.lop).into_iter().map(|t| (t.into(), t.into())).collect(), VONG if self.lab.lop == POLI => hopchat::POLYMER.iter().map(|p| (p.0.into(), p.0.into())).collect(), VONG => phuc::PHUC.iter().map(|p| (p.1.into(), p.0.into())).collect(), _ => self.lab.dp.get(self.lab.dl).map(|l| l.1.clone()).unwrap_or_default() }
    }
    unsafe fn lab_hoi(&mut self) -> Result<()> { self.pop = None; self.ask(Ask::DongPhan, "Tìm đồng phân", "Công thức phân tử: C4H10O, C5H10. Phức chất: [CoCl2(NH3)4]+", "") }
    /// Tìm đồng phân của công thức vừa nhập rồi mở bảng chọn.
    unsafe fn lab_tim(&mut self, k: Ask, t: &str) -> Result<Option<String>> {
        let (dp, note): (Vec<(String, Vec<(String, String)>)>, Vec<usize>) = if let Some(r) = phuc::dong_phan(t) { match r { Err(e) => return Ok(Some(e)), Ok(v) => { let dang = v[0].1.dang.ten(); let goc = t.split('#').next().unwrap_or(t); let n = v.len(); (vec![(format!("Phức {dang}"), v.into_iter().enumerate().map(|(i, q)| (q.0, format!("{goc}#{i}"))).collect())], vec![n]) } } } else { match dongphan::tim(t) { Err(e) => return Ok(Some(e)), Ok(v) => { let n = v.iter().map(|l| l.cau_tao).collect(); (v.into_iter().map(|l: Loai| (l.ten.to_string(), l.ds.into_iter().map(|d| (d.ten, d.smiles)).collect())).collect(), n) } } };
        self.lab.dp = dp; self.lab.cau = note; self.lab.dl = 0; self.lab.ct = t.into(); self.lab.pick = Pick::Trong; self.lab.tab = DPHAN; self.lab_dem(); self.typed.remove(&k); self.entry = None; if self.tool == Tool::Lab { self.open_strip()?; } else { self.set_tool(Tool::Lab)?; } self.lab_pop()?; self.hud_dirty = true; Ok(None)
    }
    /// Dòng nhắc số đồng phân của loại chất đang mở.
    fn lab_dem(&mut self) {
        let Some(l) = self.lab.dp.get(self.lab.dl) else { return }; let (n, m) = (self.lab.cau.get(self.lab.dl).copied().unwrap_or(0), l.1.len());
        self.lab.ghi_chu = if self.lab.ct.contains('[') { format!("{}: {m} dạng", l.0) } else if n == m { format!("{}, {}: {n} đồng phân cấu tạo", self.lab.ct, l.0) } else { format!("{}, {}: {n} đồng phân cấu tạo, tính cả đồng phân hình học là {m}", self.lab.ct, l.0) };
    }
    /// Đặt mọi đồng phân của loại đang mở thành các hàng dưới chữ đã viết.
    unsafe fn lab_het(&mut self) -> Result<()> {
        if self.lab.tab != DPHAN || self.lab.dp.is_empty() { return self.lab_hoi(); } self.pop = None; let ds = self.lab_ds(); if ds.len() > 40 { self.note = "Nhiều đồng phân quá, hãy chọn từng chất".into(); self.hud_dirty = true; return Ok(()); }
        let (q, c) = (self.pen(), self.lab_cach()); let rong = PAGE_W - 320.0; let mut hang: Vec<(Vec<Vec<Seg>>, f32, f32)> = vec![(vec![], 0.0, 0.0)];
        for (t, k) in ds { let Ok(v) = hopchat::ve(&k, c, q) else { continue }; let v = if self.lab.ten { hopchat::kem_ten(v, &t, q) } else { v }; let [w, h] = lon(&hinhmau::khung(&v)); if hang.last().is_some_and(|l| l.1 > 0.0 && l.1 + w > rong) { hang.push((vec![], 0.0, 0.0)); } let l = hang.last_mut().unwrap(); let mut v = v; doi(&mut v, [l.1, 0.0]); l.0.push(v); l.1 += w + 90.0; l.2 = l.2.max(h); }
        let w = hang.iter().map(|l| l.1 - 90.0).fold(0.0, f32::max); let h = hang.iter().map(|l| l.2 + 60.0).sum::<f32>() - 60.0; let mut at = self.lab_cho(w, h); at[0] = at[0].min(PAGE_W - 60.0 - w).max(60.0); let mut vat = vec![];
        for (l, _, cao) in hang { for mut v in l { let r = hinhmau::khung(&v); let d = if self.lab.ten { cao - (r.y1 - r.y0) } else { (cao - (r.y1 - r.y0)) / 2.0 }; doi(&mut v, [at[0], at[1] + d]); vat.push(v); } at[1] += cao + 60.0; }
        self.lab_put(vat); if !self.lab.giu { self.set_tool(Tool::Pen)?; } self.flush(); self.thumb_dirty = true; self.last_edit = qpc(); self.hud_dirty = true; Ok(())
    }
    /// Bảng tuần hoàn để chọn nguyên tố.
    unsafe fn lab_bang(&mut self) -> Result<()> {
        let s = self.s; let maxw = (self.g.w as f32 - self.left()) / s - 28.0; let maxh = (self.g.h as f32 - self.top() - self.hud.h) / s - 24.0; let w = ((maxw - 40.0) / 18.0).min(56.0); let h = ((maxh - 46.0) / 9.0).min(50.0); self.pbtns.clear(); self.lab.nho.clear();
        for z in 1..=118usize { let (c, r) = nguyento::cho(z); let (x, y) = (26.0 + c as f32 * w, 26.0 + r as f32 * h + if r > 6 { 10.0 } else { 0.0 }); self.pbtns.push(Btn { r: [x * s, y * s, (x + w) * s, (y + h) * s], a: Act::LabPick(z as u16), label: nguyento::NT[z - 1].0.into() }); }
        let (x, y) = (26.0 + 9.0 * w, 26.0 + h * 0.25); self.pbtns.push(Btn { r: [x * s, y * s, (x + 2.6 * w) * s, (y + h * 0.75) * s], a: Act::LabPick(0), label: "Vẽ cả bảng".into() });
        self.pop = Some(self.g.panel((18.0 * w + 34.0) * s, (9.0 * h + 44.0) * s)?); self.lab.pop = true; self.xyz.pop = false; self.pop_dirty = true; self.dirty = true; Ok(())
    }
    unsafe fn lab_ve_bang(&mut self) -> Result<()> {
        let Some(pan) = &self.pop else { return Ok(()) }; let s = self.s; let (lon, nho) = (self.g.font(16.0 * s, true)?, self.g.font(10.0 * s, true)?); let (b0, w, h) = { let r = self.pbtns[0].r; ([r[0], r[1]], r[2] - r[0], r[3] - r[1]) };
        // màu theo khối nguyên tố
        let mau = |k: char| match k { 's' => [1.0, 0.90, 0.80, 1.0], 'p' => [0.84, 0.92, 1.0, 1.0], 'd' => [1.0, 0.96, 0.76, 1.0], _ => [0.86, 0.95, 0.84, 1.0] };
        self.g.draw(pan, |p| {
            p.round([0.0, 0.0, pan.w, pan.h], 4.0 * s, [0.72, 0.74, 0.77, 1.0]); p.round([1.0, 1.0, pan.w - 1.0, pan.h - 1.0], 3.5 * s, BAR);
            for c in 0..18 { let r = match c { 0 | 17 => 0.0, 1 | 12..=16 => 1.0, _ => 3.0 }; let (x, y) = (b0[0] + c as f32 * w, b0[1] + r * h); if c != 7 && c != 9 { p.text(nguyento::nhom(c), &nho, [x - 4.0, y - 16.0 * s, x + w + 4.0, y - s], SUB); } }
            for r in 0..7 { let y = b0[1] + r as f32 * h; p.text(&(r + 1).to_string(), &nho, [2.0 * s, y, b0[0] - 2.0 * s, y + h], SUB); }
            for (r, t) in [(5, "57-71"), (6, "89-103")] { let (x, y) = (b0[0] + 2.0 * w, b0[1] + r as f32 * h); p.text(t, &nho, [x, y, x + w, y + h], SUB); }
            for (i, k) in ['s', 'p', 'd', 'f'].into_iter().enumerate() { let (x, y) = (b0[0] + (2.4 + 1.5 * i as f32) * w, b0[1] + 0.42 * h); p.round([x, y, x + 14.0 * s, y + 14.0 * s], 2.0 * s, mau(k)); p.text(&format!("khối {k}"), &nho, [x + 16.0 * s, y - 2.0 * s, x + 1.45 * w, y + 16.0 * s], TXT); }
            for b in &self.pbtns { let r = b.r; let Act::LabPick(z) = b.a else { continue }; let on = self.lab.pick == Pick::Nt(z as usize); p.round([r[0] + 1.0, r[1] + 1.0, r[2] - 1.0, r[3] - 1.0], 2.0 * s, if on { SEL } else if z == 0 { [1.0, 1.0, 1.0, 1.0] } else { mau(nguyento::khoi(z as usize)) });
                if z == 0 { p.text(&b.label, &nho, r, ACC); continue; } p.text(&z.to_string(), &nho, [r[0], r[1] + s, r[0] + (r[2] - r[0]) * 0.55, r[1] + 13.0 * s], SUB); p.text(&b.label, &lon, [r[0], r[1] + 9.0 * s, r[2], r[3]], if on { ACC } else { TXT }); }
        })?;
        self.pop_dirty = false; Ok(())
    }
    pub(super) fn lab_pop_pos(&self) -> (f32, f32) {
        let w = self.pop.as_ref().map_or(0.0, |p| p.w); let x = self.left() + self.sbtns.iter().find(|b| b.a == Act::Lab(self.lab.tab)).map_or(0.0, |b| b.r[0]);
        (x.min(self.g.w as f32 - w - 6.0).max(self.left() + 6.0).floor(), (self.top() + 4.0 * self.s).floor())
    }
    pub(super) unsafe fn lab_draw(&mut self) -> Result<()> {
        if self.lab.tab == BTH { return self.lab_ve_bang(); }
        let Some(pan) = &self.pop else { return Ok(()) }; let s = self.s; let small = self.g.font(11.0 * s, true)?; let ds = if la_chat(self.lab.tab) { self.lab_ds() } else { vec![] };
        self.g.draw(pan, |p| {
            p.round([0.0, 0.0, pan.w, pan.h], 4.0 * s, [0.72, 0.74, 0.77, 1.0]); p.round([1.0, 1.0, pan.w - 1.0, pan.h - 1.0], 3.5 * s, BAR);
            for b in &self.pbtns { let r = b.r; let on = match (&self.lab.pick, b.a) { (Pick::Mau(k), Act::LabPick(i)) => !la_chat(self.lab.tab) && *k == i as usize, (Pick::Chat(k, _), Act::LabPick(i)) => la_chat(self.lab.tab) && ds.get(i as usize).is_some_and(|d| d.1 == *k), _ => false };
                if let Act::LabHuu(k) = b.a { let on = k as usize == if self.lab.tab == DPHAN { self.lab.dl } else if self.lab.tab == CT { self.lab.ct_the } else { self.lab.lop }; p.round(r, 4.0 * s, if on { SEL } else { LINE }); if !on { p.round([r[0] + 1.0, r[1] + 1.0, r[2] - 1.0, r[3] - 1.0], 3.5 * s, BAR); } p.text(&b.label, &small, [r[0], r[1] + 5.0 * s, r[2], r[3]], if on || k >= HET { ACC } else { TXT }); continue; }
                if on { p.round([r[0] - 1.0 * s, r[1] - 1.0 * s, r[2] + 1.0 * s, r[3] + 1.0 * s], 3.0 * s, SEL); } p.round([r[0] + s, r[1] + s, r[2] - s, r[3] - 16.0 * s], 2.0 * s, unit(face().board));
                p.text(&b.label, &small, [r[0] - 12.0 * s, r[3] - 16.0 * s, r[2] + 12.0 * s, r[3]], if on { ACC } else { TXT }); }
        })?;
        self.pop_dirty = false; Ok(())
    }
    pub(super) fn lab_sample(&self, x: f32, y: f32) -> (Vec<Seg>, u8, u8) { let mut v = self.lab.nho.clone(); doi(&mut v, [x, y]); (v, mau_so(self.slots[self.cur].color), 0) }

    // ---- đặt lên bảng ----
    fn lab_truc(&self) -> bool { matches!(&self.lab.pick, Pick::Mau(i) if !matches!(MAU[*i].dat, Dat::Khung)) }
    /// Đầu dây bắt vào đầu linh kiện vừa đặt, rồi mới tới các mút nét khác.
    fn lab_bat(&self, p: P) -> Option<P> {
        if !self.lab_truc() { return None; } let u = self.l.pages[self.p].0; let r = self.px(20.0);
        self.lab.mut_.iter().filter(|m| m.0 == u && self.b.strokes.get(m.1 as usize).is_some_and(|s| s.alive) && dist(m.2, p) < r).min_by(|a, b| dist(a.2, p).total_cmp(&dist(b.2, p))).map(|m| m.2).or_else(|| dung::near(&self.b, p, r * 0.7))
    }
    pub(super) unsafe fn lab_down(&mut self, w: P) -> Drag { if self.ly_dang() { return self.ly_down(w); } let a = self.lab_bat(w).unwrap_or(w); Drag::Lab(a, a) }
    /// Đầu kia khi đang kéo: bắt điểm trước, không thì hút về phương ngang, dọc.
    pub(super) fn lab_dau(&self, a: P, w: P) -> P {
        if !self.lab_truc() { return w; } if let Some(k) = self.lab_bat(w).filter(|k| dist(*k, a) > 12.0) { return k; } let d = minus(w, a); let t = 0.1;
        if d[1].abs() < d[0].abs() * t { [w[0], a[1]] } else if d[0].abs() < d[1].abs() * t { [a[0], w[1]] } else { w }
    }
    pub(super) fn lab_segs(&self, a: P, b: P) -> Vec<Seg> {
        let q = self.pen(); let mut v = match &self.lab.pick {
            Pick::Trong => vec![], Pick::Ly(l) => return self.ly_segs(*l, a, b), Pick::Mau(i) => hinhmau::dung(&MAU[*i], a, b, q, self.lab.long),
            Pick::Chat(..) | Pick::Nt(_) => { let mut v = match &self.lab.pick { Pick::Chat(s, t) => { let v = hopchat::ve(s, self.lab_cach(), q).unwrap_or_default(); if self.lab.ten && !s.contains(']') { hopchat::kem_ten(v, t, q) } else { v } }, Pick::Nt(0) => nguyento::ca_bang(q), Pick::Nt(z) => match self.lab.lay { 0 => nguyento::o_nguyen_to(*z, q), 1 => nguyento::cau_hinh(*z, 0, [0.0; 2], q).unwrap_or_default(), 2 => nguyento::orbital(*z, 0, [0.0; 2], q).unwrap_or_default(), _ => nguyento::mo_hinh(*z, q) }, _ => vec![] }; if v.is_empty() { return v; } let k = hinhmau::khung(&v); doi(&mut v, [-k.x0, -k.y0]); let [w, h] = lon(&hinhmau::khung(&v)); let d = minus(b, a);
                if d[0].hypot(d[1]) < 30.0 { doi(&mut v, [a[0] - w / 2.0, a[1] - h / 2.0]); } else { let (kx, ky) = (d[0].abs() / w.max(1.0), d[1].abs() / h.max(1.0)); let k = if (w >= h && d[0].abs() >= 30.0) || d[1].abs() < 30.0 { kx } else { ky }.clamp(0.35, 4.0); let o = [if d[0] < 0.0 { a[0] - w * k } else { a[0] }, if d[1] < 0.0 { a[1] - h * k } else { a[1] }]; let m = if k < 1.0 { k.max(0.5) } else { 1.0 }; for g in &mut v { g.a = plus(o, [g.a[0] * k, g.a[1] * k]); g.b = plus(o, [g.b[0] * k, g.b[1] * k]); g.r = g.r.map(|r| r * m); } } v }
        };
        // chạm sát mép thì dời vào trong trang
        if dist(a, b) < 30.0 && !v.is_empty() { let r = hinhmau::khung(&v); let d = [(20.0 - r.x0).max(0.0) + (PAGE_W - 20.0 - r.x1).min(0.0), (12.0 - r.y0).max(0.0)]; if d != [0.0; 2] && !self.lab_truc() { doi(&mut v, d); } } v
    }
    /// Đưa một nhóm vật lên bảng thành một bước hoàn tác.
    unsafe fn lab_put(&mut self, vat: Vec<Vec<Seg>>) -> Vec<u32> {
        let q = self.pen(); let mut on = vec![]; let mut mm = 0.0; let mut r = vec![]; for v in vat.iter().filter(|v| !v.is_empty()) { let i = self.b.put(q.color, q.feel.kind, v, None); mm += v.iter().map(|g| dist(g.a, g.b)).sum::<f32>() * bangphan::sound::MM; r.push(self.b.strokes[i as usize].bbox); on.push(i); }
        if on.is_empty() { return on; } self.b.push_op(Op { on: on.clone(), ..Default::default() }); self.redraw(&r); if let Some(s) = &self.snd { if mm > 1.0 { s.send(Cmd::Auto(q.feel.kind, mm)); } } on
    }
    pub(super) unsafe fn lab_up(&mut self, a: P, now: P) -> Result<()> {
        if self.lab.pick == Pick::Trong { return self.lab_pop(); } if let Pick::Ly(l) = self.lab.pick { return self.ly_up(l, a, now); } let v = self.lab_segs(a, now); let on = self.lab_put(vec![v]);
        if let (true, Some(&i)) = (self.lab_truc(), on.first()) { let b = if dist(a, now) < 30.0 { [a[0] + 165.0, a[1]] } else { now }; let u = self.l.pages[self.p].0; if self.lab.mut_.len() > 200 { self.lab.mut_.drain(..100); } self.lab.mut_.extend([(u, i, a), (u, i, b)]); }
        if !self.lab.giu { self.set_tool(Tool::Pen)?; } Ok(())
    }
    /// Chỗ trống cho một khối cao `h`, rộng `w`: ngay dưới chữ đang thấy, không đủ chỗ thì dưới cùng trang rồi cuộn tới.
    fn lab_cho(&mut self, w: f32, h: f32) -> P {
        let (t, e) = (self.world(self.left(), self.top())[1].max(0.0), self.world(0.0, self.g.h as f32 - self.hud.h)[1]); let see = |s: &&Stroke| s.alive && s.kind != NEN;
        let bai = self.b.strokes.iter().filter(see).filter(|s| s.bbox.y1 > t && s.bbox.y0 < e); let (mut y, mut x) = (t + 40.0, 160.0f32); for s in bai { y = y.max(s.bbox.y1 + 34.0); x = x.min(s.bbox.x0.max(60.0)); }
        let free = |y: f32| { let r = Rect { x0: x, y0: y, x1: x + w, y1: y + h }; let mut o = vec![]; self.b.query(&r, &mut o); o.iter().all(|&i| !see(&&self.b.strokes[i as usize])) };
        if y + h > e - 10.0 || !free(y) { y = self.b.strokes.iter().filter(see).map(|s| s.bbox.y1).fold(0.0, f32::max) + 34.0; if y + h > e - 10.0 { self.glide_y = (y - 160.0) * self.v.zoom - self.v.oy - self.top(); } } [x, y]
    }
    /// Mở ô nhập của một bài, giữ lại số liệu đã nhập lần trước.
    unsafe fn pu_hoi(&mut self, i: usize) -> Result<()> { let Some(b) = phanung::bai(i) else { return Ok(()) }; self.pop = None; self.lab.bai = i; let t = self.lab.bai_cu.get(&i).cloned().unwrap_or_else(|| if lewis::noi_doi() { b.mau.replace("cho - nhận", "nối đôi") } else { b.mau.into() }); self.ask(Ask::PhanUng, b.ten, b.nhac, &t) }
    /// Dựng bài vào chỗ trống trên bảng: hình, chữ và từng dòng lời giải là các vật riêng, hoàn tác một lần.
    unsafe fn pu_ve(&mut self, t: &str) -> Result<Option<String>> {
        let i = self.lab.bai; let mut ra = match phanung::dung(i, t, self.pen()) { Ok(r) => r, Err(e) => return Ok(Some(e)) }; self.lab.bai_cu.insert(i, t.into());
        let r = ra.vat.iter().filter(|v| !v.is_empty()).map(|v| hinhmau::khung(v)).reduce(|mut a, b| { a.join(&b); a }).unwrap_or(Rect::EMPTY); let [w, h] = lon(&r); let mut at = self.lab_cho(w, h); at[0] = at[0].min(PAGE_W - 60.0 - w).max(40.0); for v in &mut ra.vat { doi(v, at); }
        self.lab_put(ra.vat); self.typed.remove(&Ask::PhanUng); self.set_tool(Tool::Pen)?; self.flush(); if self.note.is_empty() { self.note = ra.nhac; } self.thumb_dirty = true; self.last_edit = qpc(); self.hud_dirty = true; self.entry = None; Ok(None)
    }
    pub(super) unsafe fn lab_answer(&mut self, k: Ask, t: &str) -> Result<Option<String>> {
        let t = t.trim(); if t.is_empty() { return Ok(Some("Chưa nhập".into())); }
        if k == Ask::PhanUng { return self.pu_ve(t); }
        if k == Ask::HuuCo {
            if dongphan::cong_thuc(t).is_some() { return self.lab_tim(k, t); } let bo = hopchat::bo_phim(t); let t = match hopchat::ve(t, self.lab_cach(), self.pen()) { Ok(_) => t, Err(e) => if hopchat::ten(&bo).is_some() { &bo } else { return Ok(Some(e)) } };
            self.lab.tab = VONG; self.lab.lop = if phuc::doc(t).is_some() { PHUC } else if hopchat::la_polymer(t) { POLI } else { hopchat::lop_cua(t) };
            self.lab.pick = Pick::Chat(t.into(), hopchat::ten(t).unwrap_or("").into()); self.typed.remove(&k); if self.tool == Tool::Lab { self.open_strip()?; } else { self.set_tool(Tool::Lab)?; } self.entry = None; return Ok(None);
        }
        if k == Ask::DongPhan { return self.lab_tim(k, t); }
        // ô gõ đổi <= thành ≤ nên mũi tên hai chiều tới đây là ≤>
        let t = t.replace("≤>", "<=>").replace("≤", "<=").replace('⇌', "<=>").replace('→', "->"); let q = self.pen(); let go = self.lab.go;
        let ve = |at: P| match go { 2 => oxihoa::viet_oxh(&t, at, q), 3 => oxihoa::viet_ion(&t, at, q), 4 => lewis::ve(&t, at, q).map(|v| (v, String::new())), _ => hoa::viet_dong(&t, at, q).map(|r| (r.vat, r.nhac)) };
        let thu = match ve([0.0; 2]) { Ok(r) => r.0, Err(e) => return Ok(Some(e)) }; let r = thu.iter().map(|v| hinhmau::khung(v)).reduce(|mut a, b| { a.join(&b); a }).unwrap_or(Rect::EMPTY); let [w, h] = lon(&r);
        let at = self.lab_cho(w, h); let (vat, nhac) = match ve([at[0], at[1] - r.y0]) { Ok(r) => r, Err(e) => return Ok(Some(e)) }; self.lab_put(vat);
        self.typed.remove(&k); if !self.lab.giu { self.set_tool(Tool::Pen)?; } self.flush(); self.note = nhac; self.thumb_dirty = true; self.last_edit = qpc(); self.hud_dirty = true; self.entry = None; Ok(None)
    }
}
