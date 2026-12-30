//! Nút Hóa và nút Lý, dùng chung một bộ: bảng chọn hình, đặt hình lên bảng, gõ phương trình và tên chất.
//! Là mô-đun con của `app` nên dùng thẳng trạng thái của App. Phần dựng nét nằm ở `hinhmau`, `mau`, `hoa`, `huuco`.
use super::{ly_ui::KEO, *};
use bangphan::{ly, lewis, nguyento, oxihoa, hinhmau::{self, Dat}, hoa, huuco::{self, Kieu, CHAT}, mau::{MAU, NHOM}, phanung};

#[derive(Clone, PartialEq)]
pub enum Pick { Trong, Mau(usize), Chat(String), /// số hiệu nguyên tử, 0 là cả bảng tuần hoàn
    Nt(usize), /// hình Lý kéo được
    Ly(usize) }
/// Ô trong bảng chọn: hình thu nhỏ đã dựng sẵn, theo gốc của bảng.
pub struct Lab { pub tab: u8, khac: u8, pub pick: Pick, kieu: Kieu, vong: bool, long: bool, giu: bool, pub pop: bool, pub dong: bool, nho: Vec<Seg>, mut_: Vec<(u32, u32, P)>, /// đang nhập gì ở ô phương trình, và lấy gì từ bảng tuần hoàn
    go: u8, lay: u8, /// hình Lý đang làm việc (trang, nút) và các cờ cho hình mới
    pub ly: Option<(u32, u32)>, pub co: u32, /// bài Năng lượng, điện hóa đang nhập, và chữ nhập lần trước của từng bài
    bai: usize, bai_cu: std::collections::HashMap<usize, String> }
impl Default for Lab { fn default() -> Self { Lab { tab: 0, khac: 2, pick: Pick::Trong, kieu: Kieu::Gon, vong: true, long: true, giu: false, pop: false, dong: false, nho: vec![], mut_: vec![], go: 0, lay: 0, ly: None, co: ly::SO_LIEU, bai: 0, bai_cu: Default::default() } } }

/// Hai trang chất hữu cơ nằm sau các nhóm hình.
const VONG: u8 = NHOM.len() as u8; const HO: u8 = VONG + 1;
/// Bảng tuần hoàn: bảng chọn là 118 ô nguyên tố.
const BTH: u8 = 20;
/// Nhóm Năng lượng, điện hóa: chọn hình thì mở ô nhập số liệu.
const PU: u8 = 21;
/// Các nhóm ở hàng nút của Hóa và của Lý: số nhóm, tên ngắn, bề rộng (số âm: có vạch ngăn phía trước).
/// Thêm nhóm mới thì thêm một dòng vào đúng môn, không thêm nút lên hàng trên cùng.
const HOA: &[(u8, &str, f32)] = &[(0, "Dụng cụ Hóa", 76.0), (1, "Thí nghiệm", 66.0), (BTH, "Bảng tuần hoàn", 98.0), (VONG, "Benzen, vòng", -84.0), (HO, "Mạch hở", 66.0), (PU, "Năng lượng, điện hóa", -78.0)];
const LY: &[(u8, &str, f32)] = &[(2, "Cơ học", 60.0), (3, "Mạch điện", 66.0), (4, "Điện từ", 60.0), (5, "Quang, sóng", 76.0), (6, "Nhiệt, hạt nhân", 94.0), (KEO, "Hình kéo được", -86.0)];
fn trong(tab: u8) -> Vec<u16> {
    if tab == PU { return (0..phanung::BAI.len() as u16).collect(); }
    if tab == BTH { vec![] } else if tab == KEO { ly::THU_TU.to_vec() } else if tab < VONG { (0..MAU.len()).filter(|&i| MAU[i].nhom == tab).map(|i| i as u16).collect() } else { (0..CHAT.len()).filter(|&i| CHAT[i].2.bytes().any(|c| c.is_ascii_digit()) == (tab == VONG)).map(|i| i as u16).collect() }
}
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
        Act::Lab(PU) => { l(&[[2., 2.], [2., 18.], [18.5, 18.]]); l(&[[4., 11.], [6.5, 11.], [8., 8.], [9.5, 4.5], [10.8, 4.5], [12.3, 8.], [13.8, 13.], [15., 15.], [18., 15.]]); }
        Act::Lab(KEO) => { l(&[[1., 10.], [19., 10.]]); l(&[[7., 2.], [7., 18.]]); l(&[[5., 4.], [7., 2.], [9., 4.]]); l(&[[5., 16.], [7., 18.], [9., 16.]]); l(&[[1., 5.], [7., 5.], [13., 14.]]); o(15., 15.5, 2.6); }
        Act::LyLam(0) => { l(&[[2., 4.], [18., 4.]]); l(&[[2., 9.], [13., 9.]]); l(&[[2., 14.], [16., 14.]]); }
        Act::LyLam(1) => { l(&[[2., 5.], [18., 5.], [18., 15.], [2., 15.], [2., 5.]]); l(&[[6., 8.], [6., 12.]]); l(&[[10., 8.7], [15., 8.7]]); l(&[[10., 11.3], [15., 11.3]]); }
        Act::LyLam(2) => l(&[[6., 3.], [16., 10.], [6., 17.], [6., 3.]]),
        Act::LyLam(_) => { l(&[[3., 16.], [16., 4.]]); l(&[[10.5, 4.5], [16., 4.], [15.2, 9.5]]); }
        Act::Lab(BTH) => { l(&[[2., 3.], [2., 17.], [18., 17.], [18., 3.], [13., 3.], [13., 8.], [6., 8.], [6., 3.], [2., 3.]]); l(&[[2., 12.5], [18., 12.5]]); l(&[[6., 8.], [6., 17.]]); l(&[[13., 8.], [13., 17.]]); }
        Act::Lab(_) => l(&[[1., 13.], [5.5, 7.], [10., 13.], [14.5, 7.], [19., 13.]]),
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
        if self.ly_dang() { return self.ly_strip(add); }
        add(Act::LabGiu, "Đặt nhiều lần", -78.0); if self.tool == Tool::Ly { return; }
        add(Act::LabGo(0), "Nhập PTHH", -72.0); add(Act::LabGo(2), "Thăng bằng e", 80.0); add(Act::LabGo(3), "Ion rút gọn", 72.0); add(Act::LabGo(4), "Lewis", 54.0); add(Act::LabGo(1), "Nhập tên chất", 78.0);
        if self.lab.tab == BTH { for (i, (t, w)) in [("Ô nguyên tố", -74.0), ("Cấu hình e", 68.0), ("Ô orbital", 62.0), ("Mô hình nguyên tử", 104.0)].into_iter().enumerate() { add(Act::LabNt(i as u8), t, w); } }
        else if matches!(self.lab.tab, VONG | HO) { add(Act::LabKieu(0), "Khung", -52.0); add(Act::LabKieu(1), "Thu gọn", 56.0); add(Act::LabKieu(2), "Đầy đủ", 56.0); if self.lab.tab == VONG { add(Act::LabVong, "Nối đôi", 56.0); } }
        else if self.lab.tab < 2 { add(Act::LabLong, "Chất lỏng", -64.0); }
    }
    /// Vào Hóa hoặc Lý: mở lại nhóm dùng lần trước của môn đó.
    pub(super) unsafe fn lab_vao(&mut self, t: Tool) -> Result<()> {
        let nhom = if t == Tool::Ly { LY } else { HOA }; if !nhom.iter().any(|n| n.0 == self.lab.tab) { std::mem::swap(&mut self.lab.tab, &mut self.lab.khac); if !nhom.iter().any(|n| n.0 == self.lab.tab) { self.lab.tab = nhom[0].0; } self.lab.pick = Pick::Trong; }
        self.open_strip()?; if self.ly_dang() && self.ly_co_hinh() { return Ok(()); } self.lab_pop()
    }
    pub(super) fn lab_on(&self, a: Act) -> bool { match a { Act::Lab(t) => self.lab.tab == t, Act::LabKieu(k) => self.lab.kieu as u8 == k, Act::LabVong => !self.lab.vong, Act::LabLong => self.lab.long, Act::LabGiu => self.lab.giu, Act::LabNt(k) => self.lab.lay == k, Act::LyLam(k) => self.ly_on(k), Act::LabGo(k) => self.entry.as_ref().is_some_and(|e| if k == 1 { e.kind == Ask::HuuCo } else { e.kind == Ask::HoaPt && self.lab.go == k }), _ => false } }
    fn lab_ten(&self) -> String { match &self.lab.pick { Pick::Mau(i) => MAU[*i].ten.into(), Pick::Chat(s) => s.clone(), Pick::Nt(0) => "Bảng tuần hoàn".into(), Pick::Nt(z) => nguyento::tom_tat(*z), _ => String::new() } }
    pub(super) fn lab_hint(&self) -> String {
        if self.ly_dang() { return self.ly_hint(); }
        match &self.lab.pick { Pick::Trong if self.lab.tab == BTH => "Chọn nguyên tố".into(), Pick::Trong => "Chọn nhóm, rồi chọn hình".into(), Pick::Nt(_) => format!("{}. Bấm để đặt", self.lab_ten()), Pick::Mau(i) if !matches!(MAU[*i].dat, Dat::Khung) => format!("{}: kéo từ đầu này sang đầu kia", self.lab_ten()), _ => format!("{}: bấm để đặt, hoặc kéo khung", self.lab_ten()) }
    }
    unsafe fn lab_again(&mut self) -> Result<()> { if self.pop.is_some() && self.lab.pop { self.lab_pop()?; } Ok(()) }
    pub(super) unsafe fn lab_act(&mut self, a: Act) -> Result<()> {
        let dong = std::mem::take(&mut self.lab.dong);
        match a {
            Act::Lab(t) => { let same = self.lab.tab == t; if (self.lab.tab == KEO) != (t == KEO) { self.lab.pick = Pick::Trong; } self.lab.tab = t; self.open_strip()?; if !(same && dong) { self.lab_pop()?; } }
            Act::LabNt(k) => { self.lab.lay = k; if dong { self.lab_pop()?; } }
            Act::LabPick(i) if self.lab.tab == PU => return self.pu_hoi(i as usize),
            Act::LabPick(i) => { self.lab.pick = if self.lab.tab == BTH { Pick::Nt(i as usize) } else if self.lab.tab == KEO { Pick::Ly(i as usize) } else if self.lab.tab < VONG { Pick::Mau(i as usize) } else { Pick::Chat(CHAT[i as usize].0.into()) }; self.pop = None; }
            Act::LabKieu(k) => { self.lab.kieu = [Kieu::Khung, Kieu::Gon, Kieu::Du][k as usize % 3]; if dong { self.lab_pop()?; } }
            Act::LabVong => { self.lab.vong = !self.lab.vong; if dong { self.lab_pop()?; } }
            Act::LabLong => { self.lab.long = !self.lab.long; if dong { self.lab_pop()?; } }
            Act::LabGiu => { self.lab.giu = !self.lab.giu; if dong { self.lab_pop()?; } }
            Act::LabGo(k @ 2..=4) => { if k != self.lab.go { self.typed.remove(&Ask::HoaPt); } self.lab.go = k; let (t, v) = [("Lập phương trình theo thăng bằng electron", "Ví dụ: Cu + HNO3 -> Cu(NO3)2 + NO + H2O. Nhập một chất: chỉ ghi số oxi hóa"), ("Phương trình ion rút gọn", "Nhập phương trình phân tử, ví dụ: BaCl2 + Na2SO4 -> BaSO4 + NaCl"), ("Công thức electron và công thức Lewis", "Nhập phân tử hoặc ion, ví dụ: H2O, SO2, NH4+, SO42-")][k as usize - 2]; return self.ask(Ask::HoaPt, t, v, ""); }
            Act::LabGo(0) => { if self.lab.go != 0 { self.typed.remove(&Ask::HoaPt); } self.lab.go = 0; return self.ask(Ask::HoaPt, "Phương trình hóa học", "Ví dụ: Fe + HCl ->[t°] FeCl2 + H2^ | 0,1 (số mol). Khí: ^, kết tủa: v. Ba dòng mol: | bd 0,1 0,3", ""); }
            Act::LabGo(_) => return self.ask(Ask::HuuCo, "Tên chất hữu cơ hoặc mã SMILES", "Ví dụ: toluene, axit axetic, CC(C)CO", ""),
            _ => {}
        }
        self.lab_again()
    }
    /// Mở bảng chọn của nhóm đang chọn, chia cột vừa màn hình.
    pub(super) unsafe fn lab_pop(&mut self) -> Result<()> {
        if !self.ui { return Ok(()); } if self.lab.tab == BTH { return self.lab_bang(); }
        let s = self.s; let v = trong(self.lab.tab); let maxw = (self.g.w as f32 - self.left()) / s - 28.0; let maxh = (self.g.h as f32 - self.top() - self.hud.h) / s - 24.0; let (mut w, mut h, n0) = if v.len() < 30 { (134.0, 108.0, 6) } else { (100.0, 82.0, 8) }; let most = ((maxw / w) as usize).max(3); let mut n = n0.min(most); while n < most && v.len().div_ceil(n) as f32 * h > maxh { n += 1; } let row = v.len().div_ceil(n) as f32; if row * h > maxh { h = (maxh / row).max(44.0); }
        // màn nhỏ: ô hẹp hơn nhưng vẫn đủ hết hình
        if row * h > maxh { n = (maxw / 70.0) as usize; w = 70.0; h = (maxh / v.len().div_ceil(n) as f32).max(38.0); }
        let q = Pen { base: 1.25 * s, ..self.pen() }; let q = Pen { feel: Feel { kind: 0, direction: false, contrast: 0.0 }, ..q }; self.pbtns.clear(); self.lab.nho.clear();
        for (k, &i) in v.iter().enumerate() {
            let (x, y) = (8.0 + (k % n) as f32 * w, 8.0 + (k / n) as f32 * h); let r = [(x + 2.0) * s, (y + 2.0) * s, (x + w - 2.0) * s, (y + h - 2.0) * s];
            let (tw, th) = (r[2] - r[0] - 12.0 * s, r[3] - r[1] - 24.0 * s); let (ten, mut g) = if self.lab.tab == PU { let b = &phanung::BAI[i as usize]; (b.ten, phanung::dung(i as usize, b.mau, Pen { base: 3.0, ..q }).map(|r| hinhmau::vua(&r.vat[0], tw, th, q.base)).unwrap_or_default()) } else if self.lab.tab == KEO { let l = i as usize; (ly::HINH[l].ten, hinhmau::vua(&bangphan::ly_ve::ve(l, &ly::mac_dinh(l), 0, Pen { base: 3.0, ..q }), tw, th, q.base)) } else if self.lab.tab < VONG { let m = &MAU[i as usize]; (m.ten, hinhmau::thu_nho(m, tw, th, q)) } else { let c = &CHAT[i as usize]; (c.0, huuco::ve(c.2, self.lab.kieu, self.lab.vong, Pen { base: 3.0, ..q }).map(|g| hinhmau::vua(&g, tw, th, q.base)).unwrap_or_default()) };
            doi(&mut g, [r[0] + 6.0 * s, r[1] + 4.0 * s]); self.lab.nho.extend(g); self.pbtns.push(Btn { r, a: Act::LabPick(i), label: ten.into() });
        }
        let row = v.len().div_ceil(n) as f32; self.pop = Some(self.g.panel((n.min(v.len()) as f32 * w + 16.0) * s, (row * h + 16.0) * s)?); self.lab.pop = true; self.xyz.pop = false; self.pop_dirty = true; self.dirty = true; Ok(())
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
        let Some(pan) = &self.pop else { return Ok(()) }; let s = self.s; let small = self.g.font(11.0 * s, true)?;
        self.g.draw(pan, |p| {
            p.round([0.0, 0.0, pan.w, pan.h], 4.0 * s, [0.72, 0.74, 0.77, 1.0]); p.round([1.0, 1.0, pan.w - 1.0, pan.h - 1.0], 3.5 * s, BAR);
            for b in &self.pbtns { let r = b.r; let on = match (&self.lab.pick, b.a) { (Pick::Mau(k), Act::LabPick(i)) => self.lab.tab < VONG && *k == i as usize, (Pick::Chat(t), _) => *t == b.label, _ => false };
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
            Pick::Chat(_) | Pick::Nt(_) => { let mut v = match &self.lab.pick { Pick::Chat(s) => huuco::ve(s, self.lab.kieu, self.lab.vong, q).unwrap_or_default(), Pick::Nt(0) => nguyento::ca_bang(q), Pick::Nt(z) => match self.lab.lay { 0 => nguyento::o_nguyen_to(*z, q), 1 => nguyento::cau_hinh(*z, 0, [0.0; 2], q).unwrap_or_default(), 2 => nguyento::orbital(*z, 0, [0.0; 2], q).unwrap_or_default(), _ => nguyento::mo_hinh(*z, q) }, _ => vec![] }; if v.is_empty() { return v; } let k = hinhmau::khung(&v); doi(&mut v, [-k.x0, -k.y0]); let [w, h] = lon(&hinhmau::khung(&v)); let d = minus(b, a);
                if d[0].hypot(d[1]) < 30.0 { doi(&mut v, [a[0] - w / 2.0, a[1] - h / 2.0]); } else { let k = (d[0].abs() / w.max(1.0)).max(d[1].abs() / h.max(1.0)).clamp(0.35, 4.0); let o = [if d[0] < 0.0 { a[0] - w * k } else { a[0] }, if d[1] < 0.0 { a[1] - h * k } else { a[1] }]; let m = if k < 1.0 { k.max(0.5) } else { 1.0 }; for g in &mut v { g.a = plus(o, [g.a[0] * k, g.a[1] * k]); g.b = plus(o, [g.b[0] * k, g.b[1] * k]); g.r = g.r.map(|r| r * m); } } v }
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
    unsafe fn pu_hoi(&mut self, i: usize) -> Result<()> { let Some(b) = phanung::BAI.get(i) else { return Ok(()) }; self.pop = None; self.lab.bai = i; let t = self.lab.bai_cu.get(&i).cloned().unwrap_or_else(|| b.mau.into()); self.ask(Ask::PhanUng, b.ten, b.nhac, &t) }
    /// Dựng bài vào chỗ trống trên bảng: hình, chữ và từng dòng lời giải là các vật riêng, hoàn tác một lần.
    unsafe fn pu_ve(&mut self, t: &str) -> Result<Option<String>> {
        let i = self.lab.bai; let mut ra = match phanung::dung(i, t, self.pen()) { Ok(r) => r, Err(e) => return Ok(Some(e)) }; self.lab.bai_cu.insert(i, t.into());
        let r = ra.vat.iter().filter(|v| !v.is_empty()).map(|v| hinhmau::khung(v)).reduce(|mut a, b| { a.join(&b); a }).unwrap_or(Rect::EMPTY); let [w, h] = lon(&r); let mut at = self.lab_cho(w, h); at[0] = at[0].min(PAGE_W - 60.0 - w).max(40.0); for v in &mut ra.vat { doi(v, at); }
        self.lab_put(ra.vat); self.typed.remove(&Ask::PhanUng); self.set_tool(Tool::Pen)?; self.flush(); if self.note.is_empty() { self.note = ra.nhac; } self.thumb_dirty = true; self.last_edit = qpc(); self.hud_dirty = true; self.entry = None; Ok(None)
    }
    pub(super) unsafe fn lab_answer(&mut self, k: Ask, t: &str) -> Result<Option<String>> {
        let t = t.trim(); if t.is_empty() { return Ok(Some("Chưa nhập".into())); }
        if k == Ask::PhanUng { return self.pu_ve(t); }
        if k == Ask::HuuCo { return Ok(match huuco::ve(t, self.lab.kieu, self.lab.vong, self.pen()) { Ok(_) => { let co = huuco::tim(t); if self.lab.tab != VONG && self.lab.tab != HO { self.lab.tab = if co.unwrap_or(t).bytes().any(|c| c.is_ascii_digit()) { VONG } else { HO }; } self.lab.pick = Pick::Chat(t.into()); self.typed.remove(&k); if self.tool == Tool::Lab { self.open_strip()?; } else { self.set_tool(Tool::Lab)?; } self.entry = None; None } Err(e) => Some(e) }); }
        // ô gõ đổi <= thành ≤ nên mũi tên hai chiều tới đây là ≤>
        let t = t.replace("≤>", "<=>").replace("≤", "<=").replace('⇌', "<=>").replace('→', "->"); let q = self.pen(); let go = self.lab.go;
        let ve = |at: P| match go { 2 => oxihoa::viet_oxh(&t, at, q), 3 => oxihoa::viet_ion(&t, at, q), 4 => lewis::ve(&t, at, q).map(|v| (v, String::new())), _ => hoa::viet_dong(&t, at, q).map(|r| (r.vat, r.nhac)) };
        let thu = match ve([0.0; 2]) { Ok(r) => r.0, Err(e) => return Ok(Some(e)) }; let r = thu.iter().map(|v| hinhmau::khung(v)).reduce(|mut a, b| { a.join(&b); a }).unwrap_or(Rect::EMPTY); let [w, h] = lon(&r);
        let at = self.lab_cho(w, h); let (vat, nhac) = match ve([at[0], at[1] - r.y0]) { Ok(r) => r, Err(e) => return Ok(Some(e)) }; self.lab_put(vat);
        self.typed.remove(&k); if !self.lab.giu { self.set_tool(Tool::Pen)?; } self.flush(); self.note = nhac; self.thumb_dirty = true; self.last_edit = qpc(); self.hud_dirty = true; self.entry = None; Ok(None)
    }
}
