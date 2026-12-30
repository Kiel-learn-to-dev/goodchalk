//! Nút Hóa và nút Lý, dùng chung một bộ: bảng chọn hình, đặt hình lên bảng, gõ phương trình và tên chất.
//! Là mô-đun con của `app` nên dùng thẳng trạng thái của App. Phần dựng nét nằm ở `hinhmau`, `mau`, `hoa`, `huuco`.
use super::*;
use bangphan::{dongphan::{self, Loai}, hinhmau::{self, Dat}, hoa, hopchat::{self, Cach}, huuco::Kieu, mau::{MAU, NHOM}, phuc};

#[derive(Clone, PartialEq)]
pub enum Pick { Trong, Mau(usize), /// tên chất, SMILES hoặc công thức phức chất, kèm tên để ghi dưới hình
    Chat(String, String) }
/// Ô trong bảng chọn: hình thu nhỏ đã dựng sẵn, theo gốc của bảng.
pub struct Lab { pub tab: u8, khac: u8, pub pick: Pick, kieu: Kieu, vong: bool, long: bool, giu: bool, pub pop: bool, pub dong: bool, nho: Vec<Seg>, mut_: Vec<(u32, u32, P)>, /// nhóm chất đang mở, viết cả phương trình, ghi tên dưới hình
    lop: usize, pt: bool, ten: bool, /// công thức đang tìm đồng phân, kết quả, loại chất đang mở
    ct: String, dp: Vec<(String, Vec<(String, String)>)>, cau: Vec<usize>, dl: usize, ghi_chu: String }
impl Default for Lab { fn default() -> Self { Lab { tab: 0, khac: 2, pick: Pick::Trong, kieu: Kieu::Gon, vong: true, long: true, giu: false, pop: false, dong: false, nho: vec![], mut_: vec![], lop: 0, pt: false, ten: false, ct: String::new(), dp: vec![], cau: vec![], dl: 0, ghi_chu: String::new() } } }

/// Trang chất hữu cơ nằm sau các nhóm hình, rồi tới đồng phân, polymer, phức chất.
const VONG: u8 = NHOM.len() as u8; const DPHAN: u8 = 30; const POLI: u8 = 31; const PHUC: u8 = 32;
/// Trang gồm các chất, không phải hình mẫu trong `MAU`.
fn la_chat(tab: u8) -> bool { matches!(tab, VONG | DPHAN | POLI | PHUC) }
/// Các nhóm ở hàng nút của Hóa và của Lý: số nhóm, tên ngắn, bề rộng (số âm: có vạch ngăn phía trước).
/// Thêm nhóm mới thì thêm một dòng vào đúng môn, không thêm nút lên hàng trên cùng.
const HOA: &[(u8, &str, f32)] = &[(0, "Dụng cụ Hóa", 76.0), (1, "Thí nghiệm", 66.0), (VONG, "Hữu cơ", -58.0), (DPHAN, "Đồng phân", 66.0), (POLI, "Polymer", 60.0), (PHUC, "Phức chất", 64.0)];
const LY: &[(u8, &str, f32)] = &[(2, "Cơ học", 60.0), (3, "Mạch điện", 66.0), (4, "Điện từ", 60.0), (5, "Quang, sóng", 76.0), (6, "Nhiệt, hạt nhân", 94.0)];
/// Các nút riêng của phần hữu cơ; số nhỏ hơn là thẻ nhóm trong bảng chọn.
const PT: u8 = 100; const TEN: u8 = 101; const HET: u8 = 102; const TIM: u8 = 103;
fn trong(tab: u8) -> Vec<usize> { (0..MAU.len()).filter(|&i| MAU[i].nhom == tab).collect() }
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
        Act::Lab(POLI) => { l(&[[5., 3.], [3., 6.], [3., 14.], [5., 17.]]); l(&[[14., 3.], [16., 6.], [16., 14.], [14., 17.]]); l(&[[1., 10.], [6., 10.], [9.5, 7.], [13., 10.], [18., 10.]]); }
        Act::Lab(PHUC) => { o(10., 10., 2.); l(&[[10., 1.5], [10., 8.]]); l(&[[10., 12.], [10., 18.5]]); l(&[[2.5, 6.], [8.3, 9.]]); l(&[[11.7, 11.], [17.5, 14.]]); l(&[[17.5, 6.], [11.7, 9.]]); l(&[[8.3, 11.], [2.5, 14.]]); }
        Act::LabHuu(PT) => { l(&[[1., 7.], [6., 7.]]); l(&[[8., 7.], [19., 7.]]); l(&[[15.5, 4.], [19., 7.], [15.5, 10.]]); l(&[[3., 15.5], [17., 15.5]]); }
        Act::LabHuu(TEN) => { l(&[[10., 2.], [15., 5.], [15., 10.], [10., 13.], [5., 10.], [5., 5.], [10., 2.]]); l(&[[3., 17.5], [17., 17.5]]); }
        Act::LabHuu(HET) => { for (x, y) in [(3., 3.), (11.5, 3.), (3., 11.5), (11.5, 11.5)] { l(&[[x, y], [x + 5.5, y], [x + 5.5, y + 5.5], [x, y + 5.5], [x, y]]); } }
        Act::LabHuu(_) => { l(&[[8., 5.], [6., 3.5], [3.5, 4.5], [2.5, 8.], [3.5, 11.5], [6., 12.5], [8., 11.]]); l(&[[11., 13.], [11., 17.], [14., 17.]]); l(&[[17., 11.], [17., 17.]]); }
        Act::LabKieu(0) => l(&[[2., 13.], [7., 7.], [13., 13.], [18., 7.]]),
        Act::LabKieu(1) => { l(&[[7., 6.5], [5.5, 5.], [3., 5.5], [2., 8.], [2., 12.], [3., 14.5], [5.5, 15.], [7., 13.5]]); l(&[[11., 5.], [11., 15.]]); l(&[[17., 5.], [17., 15.]]); l(&[[11., 10.], [17., 10.]]); }
        Act::LabKieu(_) => { l(&[[12.5, 8.], [10., 7.], [7.8, 8.6], [7.8, 11.4], [10., 13.], [12.5, 12.]]); l(&[[10., 1.], [10., 4.5]]); l(&[[10., 15.5], [10., 19.]]); l(&[[1., 10.], [5., 10.]]); l(&[[15., 10.], [19., 10.]]); }
        Act::LabVong => { l(&[[10., 2.], [17., 6.], [17., 14.], [10., 18.], [3., 14.], [3., 6.], [10., 2.]]); l(&[[10., 5.], [14.4, 7.5]]); l(&[[14.4, 12.5], [10., 15.]]); l(&[[5.6, 7.5], [5.6, 12.5]]); }
        Act::LabLong => { l(&[[4., 3.], [4., 17.], [16., 17.], [16., 3.]]); for t in [8., 11., 14.] { l(&[[6., t], [14., t]]); } }
        Act::LabGiu => { l(&[[3., 3.], [9., 3.], [9., 9.], [3., 9.], [3., 3.]]); l(&[[11., 11.], [17., 11.], [17., 17.], [11., 17.], [11., 11.]]); l(&[[14., 3.], [14., 8.]]); l(&[[11.5, 5.5], [16.5, 5.5]]); l(&[[6., 11.5], [6., 16.5]]); l(&[[3.5, 14.], [8.5, 14.]]); }
        Act::LabGo(0) => { l(&[[1., 7.], [5., 7.]]); l(&[[3., 5.], [3., 9.]]); l(&[[8., 7.], [19., 7.]]); l(&[[15.5, 4.], [19., 7.], [15.5, 10.]]); l(&[[2., 15.5], [18., 15.5]]); }
        Act::LabGo(_) => { l(&[[5., 3.], [15., 3.]]); l(&[[10., 3.], [10., 13.]]); l(&[[3., 17.], [17., 17.]]); }
        _ => {}
    }
}

impl App {
    pub(super) fn lab_strip(&self, add: &mut dyn FnMut(Act, &str, f32)) {
        for &(t, ten, w) in if self.tool == Tool::Ly { LY } else { HOA } { add(Act::Lab(t), ten, w); }
        add(Act::LabGiu, "Đặt nhiều lần", -78.0); if self.tool == Tool::Ly { return; }
        add(Act::LabGo(0), "Nhập PTHH", -72.0); add(Act::LabGo(1), "Nhập tên chất", 78.0);
        if self.lab.tab == DPHAN { add(Act::LabHuu(TIM), "Nhập công thức", -92.0); add(Act::LabHuu(HET), "Đặt tất cả", 66.0); }
        if matches!(self.lab.tab, VONG | DPHAN) { add(Act::LabKieu(0), "Khung", -52.0); add(Act::LabKieu(1), "Thu gọn", 56.0); add(Act::LabKieu(2), "Đầy đủ", 56.0); add(Act::LabVong, "Nối đôi", 56.0); }
        if self.lab.tab == POLI { add(Act::LabHuu(PT), "Phương trình", -84.0); } if matches!(self.lab.tab, VONG | DPHAN | POLI) { add(Act::LabHuu(TEN), "Ghi tên", 56.0); }
        if self.lab.tab < 2 { add(Act::LabLong, "Chất lỏng", -64.0); }
    }
    /// Vào Hóa hoặc Lý: mở lại nhóm dùng lần trước của môn đó.
    pub(super) unsafe fn lab_vao(&mut self, t: Tool) -> Result<()> {
        let nhom = if t == Tool::Ly { LY } else { HOA }; if !nhom.iter().any(|n| n.0 == self.lab.tab) { std::mem::swap(&mut self.lab.tab, &mut self.lab.khac); if !nhom.iter().any(|n| n.0 == self.lab.tab) { self.lab.tab = nhom[0].0; } self.lab.pick = Pick::Trong; }
        self.open_strip()?; self.lab_pop()
    }
    pub(super) fn lab_on(&self, a: Act) -> bool { match a { Act::Lab(t) => self.lab.tab == t, Act::LabKieu(k) => self.lab.kieu as u8 == k, Act::LabVong => !self.lab.vong, Act::LabLong => self.lab.long, Act::LabGiu => self.lab.giu, Act::LabGo(k) => self.entry.as_ref().is_some_and(|e| e.kind == if k == 0 { Ask::HoaPt } else { Ask::HuuCo }), Act::LabHuu(PT) => self.lab.pt, Act::LabHuu(TEN) => self.lab.ten, Act::LabHuu(TIM) => self.entry.as_ref().is_some_and(|e| e.kind == Ask::DongPhan), _ => false } }
    fn lab_ten(&self) -> String { match &self.lab.pick { Pick::Mau(i) => MAU[*i].ten.into(), Pick::Chat(s, t) => if s.contains(']') { phuc::dep(s) } else if t.is_empty() { s.clone() } else { t.clone() }, Pick::Trong => String::new() } }
    pub(super) fn lab_hint(&self) -> String {
        match &self.lab.pick { Pick::Trong if self.lab.tab == DPHAN && !self.lab.ghi_chu.is_empty() => self.lab.ghi_chu.clone(), Pick::Trong if self.lab.tab == DPHAN => "Nhập công thức phân tử để tìm đồng phân".into(), Pick::Trong => "Chọn nhóm, rồi chọn hình".into(), Pick::Mau(i) if !matches!(MAU[*i].dat, Dat::Khung) => format!("{}: kéo từ đầu này sang đầu kia", self.lab_ten()), _ => format!("{}: bấm để đặt, hoặc kéo khung", self.lab_ten()) }
    }
    unsafe fn lab_again(&mut self) -> Result<()> { if self.pop.is_some() && self.lab.pop { self.lab_pop()?; } Ok(()) }
    pub(super) unsafe fn lab_act(&mut self, a: Act) -> Result<()> {
        let dong = std::mem::take(&mut self.lab.dong);
        match a {
            Act::Lab(t) => { let same = self.lab.tab == t; self.lab.tab = t; self.open_strip()?; if t == DPHAN && self.lab.dp.is_empty() { return self.lab_hoi(); } if !(same && dong) { self.lab_pop()?; } }
            Act::LabPick(i) => { self.lab.pick = if la_chat(self.lab.tab) { let Some((t, s)) = self.lab_ds().into_iter().nth(i as usize) else { return Ok(()) }; Pick::Chat(s, t) } else { Pick::Mau(i as usize) }; self.pop = None; }
            Act::LabHuu(PT) => { self.lab.pt = !self.lab.pt; if dong { self.lab_pop()?; } }
            Act::LabHuu(TEN) => { self.lab.ten = !self.lab.ten; if dong { self.lab_pop()?; } }
            Act::LabHuu(HET) => return self.lab_het(),
            Act::LabHuu(TIM) => return self.lab_hoi(),
            Act::LabHuu(k) => { if self.lab.tab == DPHAN { self.lab.dl = k as usize; self.lab.pick = Pick::Trong; self.lab_dem(); } else { self.lab.lop = k as usize; } self.lab_pop()?; self.hud_dirty = true; return Ok(()); }
            Act::LabKieu(k) => { self.lab.kieu = [Kieu::Khung, Kieu::Gon, Kieu::Du][k as usize % 3]; if dong { self.lab_pop()?; } }
            Act::LabVong => { self.lab.vong = !self.lab.vong; if dong { self.lab_pop()?; } }
            Act::LabLong => { self.lab.long = !self.lab.long; if dong { self.lab_pop()?; } }
            Act::LabGiu => { self.lab.giu = !self.lab.giu; if dong { self.lab_pop()?; } }
            Act::LabGo(0) => return self.ask(Ask::HoaPt, "Phương trình hóa học", "Ví dụ: Fe + HCl ->[t°] FeCl2 + H2^ | 0,1 (số mol). Khí: ^, kết tủa: v. Ba dòng mol: | bd 0,1 0,3", ""),
            Act::LabGo(_) => return self.ask(Ask::HuuCo, "Tên chất, công thức hoặc mã SMILES", "Ví dụ: toluene, axit axetic, nylon-6,6, Gly-Ala-Val, [Cu(NH3)4]2+", ""),
            _ => {}
        }
        self.lab_again()
    }
    /// Mở bảng chọn của nhóm đang chọn, chia cột vừa màn hình.
    pub(super) unsafe fn lab_pop(&mut self) -> Result<()> {
        if !self.ui { return Ok(()); }
        let s = self.s; let chat = la_chat(self.lab.tab); let q = Pen { base: 1.25 * s, feel: Feel { kind: 0, direction: false, contrast: 0.0 }, ..self.pen() }; let maxw = (self.g.w as f32 - self.left()) / s - 28.0;
        // thẻ nhóm ở đầu bảng: nhóm chất hữu cơ, hoặc các loại đồng phân
        let the: Vec<String> = match self.lab.tab { VONG => hopchat::LOP.iter().map(|t| t.to_string()).collect(), DPHAN => self.lab.dp.iter().map(|l| format!("{} ({})", l.0, l.1.len())).collect(), _ => vec![] };
        let mut ot = vec![]; let (mut x, mut y0) = (8.0, 8.0); for (k, t) in the.into_iter().enumerate() { let w = t.chars().count() as f32 * 6.6 + 20.0; if x + w > maxw.max(300.0) { x = 8.0; y0 += 30.0; } ot.push(Btn { r: [x * s, y0 * s, (x + w) * s, (y0 + 26.0) * s], a: Act::LabHuu(k as u8), label: t }); x += w + 4.0; } let hdau = if ot.is_empty() { 0.0 } else { y0 + 26.0 }; let rdau = ot.iter().map(|b| b.r[2] / s).fold(0.0, f32::max);
        let c = Cach { pt: false, ..self.lab_cach() }; let ds: Vec<(u16, String, Option<Vec<Seg>>)> = if chat { self.lab_ds().into_iter().enumerate().map(|(i, (t, k))| (i as u16, if self.lab.tab == PHUC { let d = phuc::dep(&k); if t.is_empty() { d } else { format!("{t}-{d}") } } else { t }, Some(hopchat::ve(&k, c, Pen { base: 3.0, ..q }).unwrap_or_default()))).collect() } else { trong(self.lab.tab).into_iter().map(|i| (i as u16, MAU[i].ten.to_string(), None)).collect() };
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
        match self.lab.tab { VONG => hopchat::cua_lop(self.lab.lop).into_iter().map(|t| (t.into(), t.into())).collect(), POLI => hopchat::POLYMER.iter().map(|p| (p.0.into(), p.0.into())).collect(), PHUC => phuc::PHUC.iter().map(|p| (p.1.into(), p.0.into())).collect(), _ => self.lab.dp.get(self.lab.dl).map(|l| l.1.clone()).unwrap_or_default() }
    }
    unsafe fn lab_hoi(&mut self) -> Result<()> { self.ask(Ask::DongPhan, "Tìm đồng phân", "Công thức phân tử: C4H10O, C5H10. Phức chất: [CoCl2(NH3)4]+", "") }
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
        if self.lab.tab != DPHAN || self.lab.dp.is_empty() { return self.lab_hoi(); } let ds = self.lab_ds(); if ds.len() > 40 { self.note = "Nhiều đồng phân quá, hãy chọn từng chất".into(); self.hud_dirty = true; return Ok(()); }
        let (q, c) = (self.pen(), self.lab_cach()); let rong = PAGE_W - 320.0; let mut hang: Vec<(Vec<Vec<Seg>>, f32, f32)> = vec![(vec![], 0.0, 0.0)];
        for (t, k) in ds { let Ok(v) = hopchat::ve(&k, c, q) else { continue }; let v = if self.lab.ten { hopchat::kem_ten(v, &t, q) } else { v }; let [w, h] = lon(&hinhmau::khung(&v)); if hang.last().is_some_and(|l| l.1 > 0.0 && l.1 + w > rong) { hang.push((vec![], 0.0, 0.0)); } let l = hang.last_mut().unwrap(); let mut v = v; doi(&mut v, [l.1, 0.0]); l.0.push(v); l.1 += w + 90.0; l.2 = l.2.max(h); }
        let w = hang.iter().map(|l| l.1 - 90.0).fold(0.0, f32::max); let h = hang.iter().map(|l| l.2 + 60.0).sum::<f32>() - 60.0; let mut at = self.lab_cho(w, h); at[0] = at[0].min(PAGE_W - 60.0 - w).max(60.0); let mut vat = vec![];
        for (l, _, cao) in hang { for mut v in l { let r = hinhmau::khung(&v); let d = if self.lab.ten { cao - (r.y1 - r.y0) } else { (cao - (r.y1 - r.y0)) / 2.0 }; doi(&mut v, [at[0], at[1] + d]); vat.push(v); } at[1] += cao + 60.0; }
        self.lab_put(vat); if !self.lab.giu { self.set_tool(Tool::Pen)?; } self.flush(); self.thumb_dirty = true; self.last_edit = qpc(); self.hud_dirty = true; Ok(())
    }
    pub(super) fn lab_pop_pos(&self) -> (f32, f32) {
        let w = self.pop.as_ref().map_or(0.0, |p| p.w); let x = self.left() + self.sbtns.iter().find(|b| b.a == Act::Lab(self.lab.tab)).map_or(0.0, |b| b.r[0]);
        (x.min(self.g.w as f32 - w - 6.0).max(self.left() + 6.0).floor(), (self.top() + 4.0 * self.s).floor())
    }
    pub(super) unsafe fn lab_draw(&mut self) -> Result<()> {
        let Some(pan) = &self.pop else { return Ok(()) }; let s = self.s; let small = self.g.font(11.0 * s, true)?; let ds = if la_chat(self.lab.tab) { self.lab_ds() } else { vec![] };
        self.g.draw(pan, |p| {
            p.round([0.0, 0.0, pan.w, pan.h], 4.0 * s, [0.72, 0.74, 0.77, 1.0]); p.round([1.0, 1.0, pan.w - 1.0, pan.h - 1.0], 3.5 * s, BAR);
            for b in &self.pbtns { let r = b.r; let on = match (&self.lab.pick, b.a) { (Pick::Mau(k), Act::LabPick(i)) => !la_chat(self.lab.tab) && *k == i as usize, (Pick::Chat(k, _), Act::LabPick(i)) => la_chat(self.lab.tab) && ds.get(i as usize).is_some_and(|d| d.1 == *k), _ => false };
                if let Act::LabHuu(k) = b.a { let on = k as usize == if self.lab.tab == DPHAN { self.lab.dl } else { self.lab.lop }; p.round(r, 4.0 * s, if on { SEL } else { LINE }); if !on { p.round([r[0] + 1.0, r[1] + 1.0, r[2] - 1.0, r[3] - 1.0], 3.5 * s, BAR); } p.text(&b.label, &small, [r[0], r[1] + 5.0 * s, r[2], r[3]], if on { ACC } else { TXT }); continue; }
                if on { p.round([r[0] - 1.0 * s, r[1] - 1.0 * s, r[2] + 1.0 * s, r[3] + 1.0 * s], 3.0 * s, SEL); } p.round([r[0] + s, r[1] + s, r[2] - s, r[3] - 16.0 * s], 2.0 * s, unit(face().board));
                p.text(&b.label, &small, [r[0] - 12.0 * s, r[3] - 16.0 * s, r[2] + 12.0 * s, r[3]], if on { ACC } else { TXT }); }
        })?;
        self.pop_dirty = false; Ok(())
    }
    pub(super) fn lab_sample(&self, x: f32, y: f32) -> (Vec<Seg>, u8, u8) { let mut v = self.lab.nho.clone(); doi(&mut v, [x, y]); (v, self.slots[self.cur].color, 0) }

    // ---- đặt lên bảng ----
    fn lab_truc(&self) -> bool { matches!(&self.lab.pick, Pick::Mau(i) if !matches!(MAU[*i].dat, Dat::Khung)) }
    /// Đầu dây bắt vào đầu linh kiện vừa đặt, rồi mới tới các mút nét khác.
    fn lab_bat(&self, p: P) -> Option<P> {
        if !self.lab_truc() { return None; } let u = self.l.pages[self.p].0; let r = self.px(20.0);
        self.lab.mut_.iter().filter(|m| m.0 == u && self.b.strokes.get(m.1 as usize).is_some_and(|s| s.alive) && dist(m.2, p) < r).min_by(|a, b| dist(a.2, p).total_cmp(&dist(b.2, p))).map(|m| m.2).or_else(|| dung::near(&self.b, p, r * 0.7))
    }
    pub(super) fn lab_down(&self, w: P) -> Drag { let a = self.lab_bat(w).unwrap_or(w); Drag::Lab(a, a) }
    /// Đầu kia khi đang kéo: bắt điểm trước, không thì hút về phương ngang, dọc.
    pub(super) fn lab_dau(&self, a: P, w: P) -> P {
        if !self.lab_truc() { return w; } if let Some(k) = self.lab_bat(w).filter(|k| dist(*k, a) > 12.0) { return k; } let d = minus(w, a); let t = 0.1;
        if d[1].abs() < d[0].abs() * t { [w[0], a[1]] } else if d[0].abs() < d[1].abs() * t { [a[0], w[1]] } else { w }
    }
    pub(super) fn lab_segs(&self, a: P, b: P) -> Vec<Seg> {
        let q = self.pen(); let mut v = match &self.lab.pick {
            Pick::Trong => vec![], Pick::Mau(i) => hinhmau::dung(&MAU[*i], a, b, q, self.lab.long),
            Pick::Chat(s, t) => { let Ok(v) = hopchat::ve(s, self.lab_cach(), q) else { return vec![] }; let mut v = if self.lab.ten && !s.contains(']') { hopchat::kem_ten(v, t, q) } else { v }; let [w, h] = lon(&hinhmau::khung(&v)); let d = minus(b, a);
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
        if self.lab.pick == Pick::Trong { return self.lab_pop(); } let v = self.lab_segs(a, now); let on = self.lab_put(vec![v]);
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
    pub(super) unsafe fn lab_answer(&mut self, k: Ask, t: &str) -> Result<Option<String>> {
        let t = t.trim(); if t.is_empty() { return Ok(Some("Chưa nhập".into())); }
        if k == Ask::HuuCo {
            if dongphan::cong_thuc(t).is_some() { return self.lab_tim(k, t); } if let Err(e) = hopchat::ve(t, self.lab_cach(), self.pen()) { return Ok(Some(e)); }
            if phuc::doc(t).is_some() { self.lab.tab = PHUC; } else if hopchat::la_polymer(t) { self.lab.tab = POLI; } else { self.lab.tab = VONG; self.lab.lop = hopchat::lop_cua(t); }
            self.lab.pick = Pick::Chat(t.into(), hopchat::ten(t).unwrap_or("").into()); self.typed.remove(&k); if self.tool == Tool::Lab { self.open_strip()?; } else { self.set_tool(Tool::Lab)?; } self.entry = None; return Ok(None);
        }
        if k == Ask::DongPhan { return self.lab_tim(k, t); }
        // ô gõ đổi <= thành ≤ nên mũi tên hai chiều tới đây là ≤>
        let t = t.replace("≤>", "<=>").replace("≤", "<=").replace('⇌', "<=>").replace('→', "->"); let q = self.pen();
        let thu = match hoa::viet_dong(&t, [0.0; 2], q) { Ok(r) => r, Err(e) => return Ok(Some(e)) }; let r = thu.vat.iter().map(|v| hinhmau::khung(v)).reduce(|mut a, b| { a.join(&b); a }).unwrap_or(Rect::EMPTY); let [w, h] = lon(&r);
        let at = self.lab_cho(w, h); let ra = match hoa::viet_dong(&t, [at[0], at[1] - r.y0], q) { Ok(r) => r, Err(e) => return Ok(Some(e)) }; self.lab_put(ra.vat);
        self.typed.remove(&k); if !self.lab.giu { self.set_tool(Tool::Pen)?; } self.note = ra.nhac; self.flush(); self.thumb_dirty = true; self.last_edit = qpc(); self.hud_dirty = true; self.entry = None; Ok(None)
    }
}
