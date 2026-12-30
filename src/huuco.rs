//! Công thức cấu tạo chất hữu cơ: đọc chuỗi SMILES hoặc tên chất, tự xếp hình rồi vẽ bằng nét phấn.
//! Ba kiểu: khung phân tử, thu gọn theo nhóm, đầy đủ từng nguyên tử.
use crate::{geo::{Pen, P}, hinhmau::*, Rng, Seg};
use std::f32::consts::{PI, TAU};

/// Tên hiện trên bảng chọn, các tên gọi khác, SMILES. Nhóm chất do `lop` xét từ SMILES.
pub const CHAT: &[(&str, &str, &str)] = &[
    ("Benzene", "benzen", "c1ccccc1"), ("Toluene", "toluen methylbenzene metylbenzen", "Cc1ccccc1"), ("Phenol", "", "Oc1ccccc1"), ("Aniline", "anilin", "Nc1ccccc1"), ("Styrene", "stiren", "C=Cc1ccccc1"), ("Benzoic acid", "axit benzoic", "OC(=O)c1ccccc1"),
    ("Benzaldehyde", "andehit benzoic benzandehit", "O=Cc1ccccc1"), ("Benzyl alcohol", "ancol benzylic", "OCc1ccccc1"), ("Nitrobenzene", "nitrobenzen", "O=N(=O)c1ccccc1"), ("Bromobenzene", "brombenzen", "Brc1ccccc1"), ("Chlorobenzene", "clobenzen", "Clc1ccccc1"), ("o-Xylene", "oxilen o-xilen", "Cc1ccccc1C"), ("m-Xylene", "m-xilen", "Cc1cccc(C)c1"), ("p-Xylene", "p-xilen", "Cc1ccc(C)cc1"),
    ("o-Cresol", "o-crezol", "Oc1ccccc1C"), ("p-Cresol", "p-crezol", "Oc1ccc(C)cc1"), ("Hydroquinone", "hidroquinon", "Oc1ccc(O)cc1"), ("Terephthalic acid", "axit terephtalic", "OC(=O)c1ccc(C(=O)O)cc1"), ("Salicylic acid", "axit salixylic", "OC(=O)c1ccccc1O"), ("Aspirin", "", "CC(=O)Oc1ccccc1C(=O)O"), ("Paracetamol", "", "CC(=O)Nc1ccc(O)cc1"),
    ("2,4,6-Tribromophenol", "tribromphenol", "Oc1c(Br)cc(Br)cc1Br"), ("Picric acid", "axit picric", "Oc1c(N(=O)=O)cc(N(=O)=O)cc1N(=O)=O"), ("TNT", "trinitrotoluen", "Cc1c(N(=O)=O)cc(N(=O)=O)cc1N(=O)=O"), ("Naphthalene", "naphtalen", "c1ccc2ccccc2c1"), ("Anthracene", "anthracen", "c1ccc2cc3ccccc3cc2c1"), ("Biphenyl", "", "c1ccccc1c1ccccc1"), ("Cumene", "cumen", "CC(C)c1ccccc1"),
    ("Cyclopropane", "xiclopropan", "C1CC1"), ("Cyclobutane", "xiclobutan", "C1CCC1"), ("Cyclopentane", "xiclopentan", "C1CCCC1"), ("Cyclohexane", "xiclohexan", "C1CCCCC1"), ("Cyclohexene", "xiclohexen", "C1CCC=CC1"), ("Pyridine", "piridin", "c1ccncc1"), ("Pyrrole", "pirol pyrole", "c1cc[nH]c1"), ("Furan", "", "c1ccoc1"), ("Thiophene", "thiophen", "c1ccsc1"), ("Limonene", "limonen", "CC1=CCC(C(C)=C)CC1"), ("Menthol", "mentol", "CC1CCC(C(C)C)C(O)C1"), ("Caffeine", "cafein cafeine", "Cn1cnc2c1c(=O)n(C)c(=O)n2C"), 
    ("Methane", "metan", "C"), ("Ethane", "etan", "CC"), ("Propane", "propan", "CCC"), ("Butane", "butan", "CCCC"), ("Isobutane", "isobutan 2-metylpropan", "CC(C)C"), ("Neopentane", "neopentan", "CC(C)(C)C"), ("Isopentane", "isopentan 2-metylbutan", "CCC(C)C"), ("Ethylene", "etilen eten ethene", "C=C"), ("Propene", "propen propilen propylene", "C=CC"), ("But-1-ene", "but-1-en", "C=CCC"), ("But-2-ene", "but-2-en", "CC=CC"), ("Isobutylene", "isobutilen", "C=C(C)C"), ("Buta-1,3-diene", "butadien buta-1,3-dien", "C=CC=C"), ("Isoprene", "isopren", "C=C(C)C=C"), ("Acetylene", "axetilen etin ethyne", "C#C"), ("Propyne", "propin", "CC#C"),
    ("Methanol", "metanol ancol metylic", "CO"), ("Ethanol", "etanol ancol etylic ruou etylic", "CCO"), ("Propan-1-ol", "", "CCCO"), ("Propan-2-ol", "ancol isopropylic", "CC(C)O"), ("tert-Butyl alcohol", "", "CC(C)(C)O"), ("Ethylene glycol", "etilen glicol", "OCCO"), ("Glycerol", "glixerol glixerin", "OCC(O)CO"), ("Diethyl ether", "dietyl ete", "CCOCC"), ("Chloroform", "clorofom", "ClC(Cl)Cl"), ("Ethyl bromide", "etyl bromua", "CCBr"),
    ("Formaldehyde", "fomandehit andehit fomic methanal metanal", "C=O"), ("Acetaldehyde", "axetandehit andehit axetic ethanal etanal", "CC=O"), ("Acetone", "axeton propanone", "CC(C)=O"), ("Formic acid", "axit fomic methanoic acid", "OC=O"), ("Acetic acid", "axit axetic ethanoic acid", "CC(=O)O"), ("Propionic acid", "axit propionic", "CCC(=O)O"), ("Acrylic acid", "axit acrylic", "C=CC(=O)O"), ("Methacrylic acid", "axit metacrylic", "C=C(C)C(=O)O"), ("Oxalic acid", "axit oxalic", "OC(=O)C(=O)O"), ("Adipic acid", "axit adipic", "OC(=O)CCCCC(=O)O"), ("Lactic acid", "axit lactic", "CC(O)C(=O)O"), ("Citric acid", "axit xitric", "OC(=O)CC(O)(CC(=O)O)C(=O)O"),
    ("Ethyl acetate", "etyl axetat", "CC(=O)OCC"), ("Methyl formate", "metyl fomat", "COC=O"), ("Vinyl acetate", "vinyl axetat", "CC(=O)OC=C"), ("Isoamyl acetate", "isoamyl axetat dau chuoi", "CC(=O)OCCC(C)C"), ("Methyl methacrylate", "metyl metacrylat", "C=C(C)C(=O)OC"), ("Methylamine", "metylamin", "CN"), ("Dimethylamine", "dimetylamin", "CNC"), ("Trimethylamine", "trimetylamin", "CN(C)C"), ("Ethylamine", "etylamin", "CCN"),
    ("Glycine", "glyxin", "NCC(=O)O"), ("Alanine", "alanin", "CC(N)C(=O)O"), ("Valine", "valin", "CC(C)C(N)C(=O)O"), ("Lysine", "lysin", "NCCCCC(N)C(=O)O"), ("Glutamic acid", "axit glutamic", "OC(=O)CCC(N)C(=O)O"), ("Gly-Ala", "glyala dipeptit", "NCC(=O)NC(C)C(=O)O"), ("Urea", "ure", "NC(=O)N"), ("Vinyl chloride", "vinyl clorua", "C=CCl"), ("Acrylonitrile", "acrilonitrin", "C=CC#N"), ("Glucose mạch hở", "glucozo glucose", "O=CC(O)C(O)C(O)C(O)CO"), ("Fructose mạch hở", "fructozo fructose", "OCC(=O)C(O)C(O)C(O)CO"),
    // hydrocarbon
    ("Pentane", "pentan", "CCCCC"), ("Hexane", "hexan", "CCCCCC"), ("Heptane", "heptan", "CCCCCCC"), ("Octane", "octan", "CCCCCCCC"), ("Isooctane", "isooctan 2,2,4-trimethylpentane", "CC(C)CC(C)(C)C"), ("cis-But-2-ene", "cis-but-2-en", "C/C=C\\C"), ("trans-But-2-ene", "trans-but-2-en", "C/C=C/C"), ("Pent-1-ene", "pent-1-en", "C=CCCC"), ("Hex-1-ene", "hex-1-en", "C=CCCCC"), ("But-1-yne", "but-1-in", "C#CCC"), ("But-2-yne", "but-2-in", "CC#CC"), ("Vinylacetylene", "vinylaxetilen", "C#CC=C"), ("Ethylbenzene", "etylbenzen", "CCc1ccccc1"), ("Mesitylene", "mesitilen 1,3,5-trimethylbenzene", "Cc1cc(C)cc(C)c1"),
    // dẫn xuất halogen, alcohol, phenol, ether
    ("Chloromethane", "methyl chloride metyl clorua", "CCl"), ("Dichloromethane", "diclometan", "ClCCl"), ("Tetrachloromethane", "carbon tetrachloride cacbon tetraclorua", "ClC(Cl)(Cl)Cl"), ("Chloroethane", "ethyl chloride etyl clorua", "CCCl"), ("Iodoform", "", "IC(I)I"), ("1,2-Dibromoethane", "1,2-dibrometan", "BrCCBr"), ("Dichlorodifluoromethane", "cfc-12 freon-12", "FC(F)(Cl)Cl"), ("Allyl chloride", "anlyl clorua 3-chloropropene", "C=CCCl"), ("Benzyl chloride", "benzyl clorua", "ClCc1ccccc1"), ("Lindane", "666 hexachlorane hexachlorocyclohexane", "ClC1C(Cl)C(Cl)C(Cl)C(Cl)C1Cl"), ("DDT", "", "ClC(Cl)(Cl)C(c1ccc(Cl)cc1)c1ccc(Cl)cc1"),
    ("Butan-1-ol", "ancol butylic", "CCCCO"), ("Butan-2-ol", "ancol sec-butylic", "CCC(C)O"), ("Isobutyl alcohol", "ancol isobutylic 2-methylpropan-1-ol", "CC(C)CO"), ("Isoamyl alcohol", "ancol isoamylic 3-methylbutan-1-ol", "CC(C)CCO"), ("Allyl alcohol", "ancol anlylic prop-2-en-1-ol", "C=CCO"), ("Propane-1,2-diol", "propylene glycol propan-1,2-diol", "CC(O)CO"), ("Propane-1,3-diol", "propan-1,3-diol", "OCCCO"), ("Sorbitol", "sobitol", "OCC(O)C(O)C(O)C(O)CO"), ("Cyclohexanol", "xiclohexanol", "OC1CCCCC1"), ("m-Cresol", "m-crezol", "Oc1cccc(C)c1"), ("Catechol", "", "Oc1ccccc1O"), ("Resorcinol", "rezoxinol", "Oc1cccc(O)c1"), ("1-Naphthol", "alpha-naphthol", "Oc1cccc2ccccc12"), ("2-Naphthol", "beta-naphthol", "Oc1ccc2ccccc2c1"), ("Dimethyl ether", "dimetyl ete", "COC"), ("Ethyl methyl ether", "etyl metyl ete", "CCOC"), ("Anisole", "anisol methyl phenyl ether", "COc1ccccc1"), ("Geraniol", "", "CC(C)=CCC\\C(C)=C\\CO"),
    // aldehyde, ketone, carboxylic acid
    ("Propanal", "propionaldehyde andehit propionic", "CCC=O"), ("Butanal", "butyraldehyde andehit butiric", "CCCC=O"), ("Acrolein", "propenal andehit acrylic", "C=CC=O"), ("Glyoxal", "ethanedial andehit oxalic", "O=CC=O"), ("Cinnamaldehyde", "andehit cinamic", "O=C/C=C/c1ccccc1"), ("Vanillin", "vanilin", "O=Cc1ccc(O)c(OC)c1"), ("Citral", "geranial", "CC(C)=CCC\\C(C)=C\\C=O"), ("Butanone", "butan-2-one metyl etyl xeton", "CCC(C)=O"), ("Acetophenone", "axetophenon metyl phenyl xeton", "CC(=O)c1ccccc1"), ("Menthone", "menton", "CC1CCC(C(C)C)C(=O)C1"),
    ("Butanoic acid", "butyric acid axit butiric", "CCCC(=O)O"), ("Isobutyric acid", "axit isobutiric 2-methylpropanoic acid", "CC(C)C(=O)O"), ("Pentanoic acid", "valeric acid axit valeric", "CCCCC(=O)O"), ("Malonic acid", "axit malonic", "OC(=O)CC(=O)O"), ("Succinic acid", "axit sucxinic", "OC(=O)CCC(=O)O"), ("Maleic acid", "axit maleic", "OC(=O)/C=C\\C(=O)O"), ("Fumaric acid", "axit fumaric", "OC(=O)/C=C/C(=O)O"), ("Tartaric acid", "axit tactric", "OC(=O)C(O)C(O)C(=O)O"), ("Malic acid", "axit malic", "OC(=O)CC(O)C(=O)O"), ("Phthalic acid", "axit phtalic", "OC(=O)c1ccccc1C(=O)O"), ("Cinnamic acid", "axit xinamic", "OC(=O)/C=C/c1ccccc1"), ("Palmitic acid", "axit panmitic", "CCCCCCCCCCCCCCCC(=O)O"), ("Stearic acid", "axit stearic", "CCCCCCCCCCCCCCCCCC(=O)O"), ("Oleic acid", "axit oleic", "CCCCCCCC/C=C\\CCCCCCCC(=O)O"), ("Linoleic acid", "axit linoleic", "CCCCC/C=C\\C/C=C\\CCCCCCCC(=O)O"),
    // ester
    ("Methyl acetate", "metyl axetat", "CC(=O)OC"), ("Ethyl formate", "etyl fomat", "O=COCC"), ("Propyl acetate", "propyl axetat", "CC(=O)OCCC"), ("Butyl acetate", "butyl axetat", "CC(=O)OCCCC"), ("Methyl propionate", "metyl propionat methyl propanoate", "CCC(=O)OC"), ("Ethyl butyrate", "etyl butirat ethyl butanoate", "CCCC(=O)OCC"), ("Methyl acrylate", "metyl acrylat", "C=CC(=O)OC"), ("Benzyl acetate", "benzyl axetat", "CC(=O)OCc1ccccc1"), ("Phenyl acetate", "phenyl axetat", "CC(=O)Oc1ccccc1"), ("Methyl benzoate", "metyl benzoat", "COC(=O)c1ccccc1"), ("Methyl salicylate", "metyl salixylat", "COC(=O)c1ccccc1O"), ("Geranyl acetate", "geranyl axetat", "CC(C)=CCC\\C(C)=C\\COC(C)=O"),
    // amine, amino acid
    ("Diethylamine", "dietylamin", "CCNCC"), ("Triethylamine", "trietylamin", "CCN(CC)CC"), ("Ethylmethylamine", "etylmetylamin N-methylethanamine", "CCNC"), ("Propylamine", "propylamin", "CCCN"), ("Isopropylamine", "isopropylamin propan-2-amine", "CC(C)N"), ("Hexamethylenediamine", "hexametylendiamin", "NCCCCCCN"), ("Benzylamine", "benzylamin", "NCc1ccccc1"), ("N-Methylaniline", "N-metylanilin", "CNc1ccccc1"), ("p-Toluidine", "p-toluidin", "Cc1ccc(N)cc1"), ("2,4,6-Tribromoaniline", "2,4,6-tribromanilin", "Nc1c(Br)cc(Br)cc1Br"), ("Leucine", "leuxin", "CC(C)CC(N)C(=O)O"), ("Serine", "serin", "OCC(N)C(=O)O"), ("Phenylalanine", "phenylalanin", "OC(=O)C(N)Cc1ccccc1"), ("Tyrosine", "tyrosin", "OC(=O)C(N)Cc1ccc(O)cc1"), ("ε-Aminocaproic acid", "epsilon-aminocaproic acid axit aminocaproic 6-aminohexanoic acid", "NCCCCCC(=O)O"), ("ω-Aminoenanthic acid", "omega-aminoenanthic acid axit aminoenantoic 7-aminoheptanoic acid", "NCCCCCCC(=O)O"), ("Caprolactam", "", "O=C1CCCCCN1"), ("Nicotine", "nicotin", "CN1CCCC1c1cccnc1"),
];

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kieu { Khung, Gon, Du }
#[derive(Clone, Debug)]
struct Nt { ten: String, h: i32, q: i32, thom: bool, moc: bool, nb: Vec<(usize, u8)> }
#[derive(Clone, Debug, Default)]
/// `hinh`: liên kết đôi có dạng hình học, [x, a, b, y] với x–a=b–y, kèm cùng phía hay khác phía.
pub struct Pt { a: Vec<Nt>, vong: Vec<Vec<usize>>, hinh: Vec<([usize; 4], bool)> }

pub fn gon(s: &str) -> String {
    s.to_lowercase().chars().filter_map(|c| { for (b, v) in [('a', "áàảãạăắằẳẵặâấầẩẫậ"), ('e', "éèẻẽẹêếềểễệ"), ('i', "íìỉĩị"), ('o', "óòỏõọôốồổỗộơớờởỡợ"), ('u', "úùủũụưứừửữự"), ('y', "ýỳỷỹỵ"), ('d', "đ")] { if v.contains(c) { return Some(b); } } if matches!(c, ' ' | '-' | ',') { None } else { Some(c) } }).collect()
}
/// Tìm theo tên, không phân biệt dấu, hoa thường, khoảng trắng.
pub fn tim(s: &str) -> Option<&'static str> {
    let q = gon(&crate::chu::compose(s)); if q.is_empty() { return None; } if let Some(c) = CHAT.iter().find(|c| gon(c.0) == q) { return Some(c.2); }
    CHAT.iter().find(|c| { let w: Vec<&str> = c.1.split(' ').collect(); (0..w.len()).any(|i| (i + 1..=w.len()).any(|j| gon(&w[i..j].join("")) == q && !["axit", "ancol", "andehit", "mach", "vong"].contains(&q.as_str()))) }).map(|c| c.2)
}
/// Nhóm chất hữu cơ theo nhóm chức, đánh số như `hopchat::LOP`.
pub fn lop(sm: &str) -> usize {
    let Ok(p) = Pt::doc(sm) else { return 6 }; let co = |t: &str| p.a.iter().any(|a| a.ten == t); let oxo = |i: usize| p.a[i].ten == "C" && p.a[i].nb.iter().any(|b| b.1 == 2 && p.a[b.0].ten == "O"); let c = |t: &str| (0..p.a.len()).filter(|&i| p.a[i].ten == t).collect::<Vec<_>>();
    if co("S") || c("N").iter().any(|&i| p.a[i].nb.iter().any(|b| p.a[b.0].ten == "O" || b.1 > 1) || p.trong_vong(i)) { return 6; } if co("N") { return 5; }
    if c("O").iter().any(|&o| p.a[o].nb.len() == 2 && p.a[o].nb.iter().any(|b| oxo(b.0))) { return 3; } if (0..p.a.len()).any(oxo) { return 2; } if p.a.iter().all(|a| a.ten == "C") { 0 } else { 1 }
}
impl Pt {
    pub fn doc(s: &str) -> Result<Pt, String> {
        let sai = || format!("Không có chất \"{s}\". Nhập tên khác hoặc mã SMILES, ví dụ CC(=O)O"); let c: Vec<char> = s.trim().chars().collect(); let mut p = Pt::default(); let mut st: Vec<usize> = vec![]; let mut last: Option<usize> = None; let mut bond = 0u8; let mut nghieng = 0i8; let mut dx: Vec<(usize, usize, i8)> = vec![]; let mut mo: std::collections::HashMap<u32, (usize, u8)> = Default::default(); let mut i = 0;
        while i < c.len() {
            let q = c[i]; i += 1; let mut nt: Option<Nt> = None;
            match q {
                '(' => { st.push(last.ok_or_else(sai)?); } ')' => last = Some(st.pop().ok_or_else(sai)?), '-' => bond = 1, '=' => bond = 2, '#' | '≡' => bond = 3, ':' => {} '/' => nghieng = 1, '\\' => nghieng = -1, '*' => nt = Some(Nt { ten: "*".into(), h: 0, q: 0, thom: false, moc: true, nb: vec![] }),
                '0'..='9' | '%' => { let n = if q == '%' { let n = c.get(i..i + 2).and_then(|v| v.iter().collect::<String>().parse().ok()).ok_or_else(sai)?; i += 2; n } else { q as u32 - 48 }; let a = last.ok_or_else(sai)?; if let Some((b, o)) = mo.remove(&n) { if a == b || p.a[a].nb.iter().any(|x| x.0 == b) { return Err(sai()); } let o = bond.max(o); p.noi(a, b, o); } else { mo.insert(n, (a, bond)); } bond = 0; }
                '[' => { let j = c[i..].iter().position(|q| *q == ']').ok_or_else(sai)? + i; let v: Vec<char> = c[i..j].iter().copied().filter(|q| *q != '@').collect(); i = j + 1; let mut k = 0; while k < v.len() && v[k].is_ascii_digit() { k += 1; } let f = *v.get(k).ok_or_else(sai)?; k += 1; let mut t = f.to_ascii_uppercase().to_string(); if f.is_ascii_uppercase() && v.get(k).is_some_and(|q| q.is_ascii_lowercase()) { t.push(v[k]); k += 1; }
                    let mut h = 0; if v.get(k) == Some(&'H') { k += 1; h = 1; if let Some(d) = v.get(k).and_then(|q| q.to_digit(10)) { h = d as i32; k += 1; } } let mut e = 0; if let Some(g) = v.get(k).filter(|q| matches!(q, '+' | '-')) { let m = v.get(k + 1).and_then(|q| q.to_digit(10)).unwrap_or(1) as i32; e = if *g == '+' { m } else { -m }; } nt = Some(Nt { ten: t, h, q: e, thom: f.is_ascii_lowercase(), moc: true, nb: vec![] }); }
                'C' if c.get(i) == Some(&'l') => { i += 1; nt = Some(moi("Cl", false)); } 'B' if c.get(i) == Some(&'r') => { i += 1; nt = Some(moi("Br", false)); }
                'C' | 'N' | 'O' | 'S' | 'P' | 'F' | 'I' | 'B' | 'R' | 'X' => nt = Some(moi(&q.to_string(), false)), 'c' | 'n' | 'o' | 's' => nt = Some(moi(&q.to_ascii_uppercase().to_string(), true)), _ => return Err(sai()),
            }
            if let Some(n) = nt { p.a.push(n); let b = p.a.len() - 1; if let Some(a) = last { p.noi(a, b, bond); if nghieng != 0 { dx.push((a, b, nghieng)); } } last = Some(b); bond = 0; nghieng = 0; if p.a.len() > 80 { return Err("Phân tử quá lớn".into()); } }
        }
        if p.a.is_empty() || !st.is_empty() || !mo.is_empty() { return Err(sai()); } p.tim_vong(); if !p.kekule() { return Err(sai()); }
        for a in 0..p.a.len() { for &(b, o) in &p.a[a].nb { if o != 2 || b < a || p.cong_vong(a, b) { continue; } let phia = |i: usize| dx.iter().find_map(|d| if d.0 == i { Some((d.1, d.2)) } else if d.1 == i { Some((d.0, -d.2)) } else { None }); if let (Some(x), Some(y)) = (phia(a), phia(b)) { p.hinh.push(([x.0, a, b, y.0], x.1 == y.1)); } } }
        for i in 0..p.a.len() { let v: i32 = p.a[i].nb.iter().map(|b| b.1 as i32).sum(); if p.a[i].moc { continue; } let hoa: &[i32] = match p.a[i].ten.as_str() { "C" => &[4], "N" => &[3, 5], "O" => &[2], "S" => &[2, 4, 6], "P" => &[3, 5], "B" => &[3], _ => &[1] }; p.a[i].h = hoa.iter().find(|h| **h >= v).map(|h| h - v).ok_or_else(|| format!("{} có quá nhiều liên kết", p.a[i].ten))?; }
        Ok(p)
    }
    fn noi(&mut self, a: usize, b: usize, o: u8) { let o = if o == 0 { if self.a[a].thom && self.a[b].thom { 4 } else { 1 } } else { o }; self.a[a].nb.push((b, o)); self.a[b].nb.push((a, o)); }
    fn dat(&mut self, a: usize, b: usize, o: u8) { for (x, y) in [(a, b), (b, a)] { for q in &mut self.a[x].nb { if q.0 == y { q.1 = o; } } } }
    /// Vòng nhỏ nhất qua từng cạnh.
    fn tim_vong(&mut self) {
        let n = self.a.len(); let mut seen = std::collections::HashSet::new(); let mut all: Vec<Vec<usize>> = vec![];
        for a in 0..n { for &(b, _) in &self.a[a].nb { if b < a { continue; } let mut pre = vec![usize::MAX; n]; pre[a] = a; let mut q = std::collections::VecDeque::from([a]); while let Some(x) = q.pop_front() { for &(y, _) in &self.a[x].nb { if (x == a && y == b) || pre[y] != usize::MAX { continue; } pre[y] = x; q.push_back(y); } } if pre[b] == usize::MAX { continue; } let mut r = vec![b]; let mut x = b; while x != a { x = pre[x]; r.push(x); } let mut k = r.clone(); k.sort_unstable(); if seen.insert(k) { all.push(r); } } }
        let m: usize = self.a.iter().map(|a| a.nb.len()).sum::<usize>() / 2; all.sort_by_key(|r| r.len()); all.truncate((m + 1).saturating_sub(n)); self.vong = all;
        // hai vòng thơm nối nhau bằng liên kết đơn, như biphenyl
        for a in 0..n { let v: Vec<usize> = self.a[a].nb.iter().filter(|b| b.1 == 4).map(|b| b.0).collect(); for b in v { if !self.vong.iter().any(|r| r.contains(&a) && r.contains(&b)) { self.dat(a, b, 1); } } }
    }
    fn kekule(&mut self) -> bool {
        // mỗi C thơm cần đúng một liên kết đôi; dị tố chỉ khi còn hóa trị
        let can: Vec<bool> = (0..self.a.len()).map(|i| { let a = &self.a[i]; let ngoai: i32 = a.nb.iter().filter(|b| b.1 != 4).map(|b| b.1 as i32).sum(); a.thom && match a.ten.as_str() { "C" => ngoai < 2, "N" => ngoai == 0 && a.h == 0 && a.nb.len() < 3, _ => false } }).collect();
        fn ghep(p: &Pt, can: &[bool], m: &mut Vec<usize>, k: &mut u32) -> bool { *k += 1; if *k > 200_000 { return false; } let Some(i) = (0..can.len()).filter(|&i| can[i] && m[i] == usize::MAX).min_by_key(|&i| p.a[i].nb.iter().filter(|b| b.1 == 4 && can[b.0] && m[b.0] == usize::MAX).count()) else { return true }; for &(j, o) in &p.a[i].nb { if o == 4 && can[j] && m[j] == usize::MAX { m[i] = j; m[j] = i; if ghep(p, can, m, k) { return true; } m[i] = usize::MAX; m[j] = usize::MAX; } } false }
        let mut m = vec![usize::MAX; can.len()]; let mut k = 0; if !ghep(self, &can, &mut m, &mut k) { return false; }
        for i in 0..self.a.len() { for j in 0..self.a[i].nb.len() { let (b, o) = self.a[i].nb[j]; if o == 4 { self.a[i].nb[j].1 = if m[i] == b { 2 } else { 1 }; } } } true
    }
    fn trong_vong(&self, i: usize) -> bool { self.vong.iter().any(|r| r.contains(&i)) }
    fn cong_vong(&self, a: usize, b: usize) -> bool { self.vong.iter().any(|r| r.contains(&a) && r.contains(&b)) }
    /// Thêm mọi H thành nguyên tử riêng.
    fn them_h(&mut self) { for i in 0..self.a.len() { self.tach_h(i); } }
    /// H ở hai đầu liên kết đôi viết riêng để thấy dạng cis, trans.
    fn them_h_hinh(&mut self) { let v: Vec<usize> = self.hinh.iter().flat_map(|q| [q.0[1], q.0[2]]).collect(); for i in v { self.tach_h(i); } }
    fn tach_h(&mut self, i: usize) { { for _ in 0..self.a[i].h { self.a.push(Nt { ten: "H".into(), h: 0, q: 0, thom: false, moc: true, nb: vec![] }); let b = self.a.len() - 1; self.noi(i, b, 1); } self.a[i].h = 0; } }
}
fn moi(t: &str, thom: bool) -> Nt { Nt { ten: t.into(), h: 0, q: 0, thom, moc: false, nb: vec![] } }

const DAI: f32 = 62.0; const CHU: f32 = 34.0;
fn huong(a: f32) -> P { [a.cos(), a.sin()] }
fn cong(a: P, b: P, k: f32) -> P { [a[0] + b[0] * k, a[1] + b[1] * k] }
fn goc(a: P, b: P) -> f32 { (b[1] - a[1]).atan2(b[0] - a[0]) }

/// Xếp zíc zắc 120°, vòng là đa giác đều.
struct Xep<'a> { p: &'a Pt, at: Vec<Option<P>>, rng: Rng, thu: bool }
impl Xep<'_> {
    fn co(&self, i: usize, tu: usize) -> usize { let mut seen = vec![false; self.p.a.len()]; seen[tu] = true; seen[i] = true; let mut st = vec![i]; let mut n = 0; while let Some(x) = st.pop() { n += if self.p.a[x].ten == "H" { 1 } else { 10 }; for b in &self.p.a[x].nb { if !seen[b.0] { seen[b.0] = true; st.push(b.0); } } } n }
    /// Đặt cả cụm vòng chứa nguyên tử `i` đã có chỗ, tâm vòng nằm về phía `dir`.
    fn vong(&mut self, i: usize, dir: f32) -> bool {
        let Some(k) = self.p.vong.iter().position(|r| r.contains(&i)) else { return true }; let r = &self.p.vong[k]; let n = r.len(); let bk = DAI / (2.0 * (PI / n as f32).sin()); let o = cong(self.at[i].unwrap(), huong(dir), bk); let s = r.iter().position(|x| *x == i).unwrap(); let mut xong = vec![k]; let mut moi = vec![];
        for j in 0..n { let a = r[(s + j) % n]; if j > 0 && self.at[a].is_some() { return false; } self.at[a] = Some(cong(o, huong(dir + PI + TAU * j as f32 / n as f32), bk)); moi.push(a); }
        // các vòng chung cạnh
        loop {
            let Some(k) = (0..self.p.vong.len()).find(|k| !xong.contains(k) && { let r = &self.p.vong[*k]; let m = r.len(); (0..m).any(|j| moi.contains(&r[j]) && moi.contains(&r[(j + 1) % m])) }) else { break }; xong.push(k); let r = self.p.vong[k].clone(); let m = r.len(); if r.iter().filter(|a| moi.contains(a)).count() != 2 { return false; }
            let j = (0..m).find(|&j| moi.contains(&r[j]) && moi.contains(&r[(j + 1) % m])).unwrap(); let (a, b) = (r[j], r[(j + 1) % m]); let (pa, pb) = (self.at[a].unwrap(), self.at[b].unwrap()); let mid = [(pa[0] + pb[0]) / 2.0, (pa[1] + pb[1]) / 2.0]; let u = [-(pb[1] - pa[1]) / DAI, (pb[0] - pa[0]) / DAI];
            let cu = xong[..xong.len() - 1].iter().filter_map(|q| { let q = &self.p.vong[*q]; if q.contains(&a) && q.contains(&b) { let c = q.iter().fold([0.0; 2], |s, x| cong(s, self.at[*x].unwrap(), 1.0 / q.len() as f32)); Some(c) } else { None } }).next().unwrap_or(mid); let ap = DAI / (2.0 * (PI / m as f32).tan()); let sg = if (cu[0] - mid[0]) * u[0] + (cu[1] - mid[1]) * u[1] > 0.0 { -1.0 } else { 1.0 }; let o = cong(mid, u, ap * sg); let bk = DAI / (2.0 * (PI / m as f32).sin());
            let (a0, a1) = (goc(o, pa), goc(o, pb)); let mut d = a1 - a0; while d > PI { d -= TAU; } while d < -PI { d += TAU; } for q in 2..m { let x = r[(j + q) % m]; if self.at[x].is_some() { return false; } self.at[x] = Some(cong(o, huong(a0 + d * q as f32), bk)); moi.push(x); }
        }
        let mut ok = true; let v = moi.clone(); for a in v { let q = self.at[a].unwrap(); let mut u = [0.0; 2]; for b in &self.p.a[a].nb { if self.p.cong_vong(a, b.0) { u = cong(u, huong(goc(q, self.at[b.0].unwrap())), -1.0); } } let ra = u[1].atan2(u[0]); let con: Vec<usize> = self.p.a[a].nb.iter().map(|b| b.0).filter(|b| self.at[*b].is_none()).collect(); let m = con.len() as f32; for (j, b) in con.iter().enumerate() { let t = ra + (j as f32 - (m - 1.0) / 2.0) * 1.15; if self.at[*b].is_none() { ok &= self.nhanh(a, *b, t, j % 2 == 0); } } } ok
    }
    fn nhanh(&mut self, tu: usize, i: usize, t: f32, len: bool) -> bool {
        self.at[i] = Some(cong(self.at[tu].unwrap(), huong(t), DAI)); if self.p.trong_vong(i) { return self.vong(i, t); }
        let mut con: Vec<(usize, u8)> = self.p.a[i].nb.iter().copied().filter(|b| b.0 != tu).collect(); if con.is_empty() { return true; } con.sort_by_key(|b| std::cmp::Reverse(self.co(b.0, i))); let ba = self.p.a[i].nb.iter().any(|b| b.1 == 3) || self.p.a[i].nb.iter().filter(|b| b.1 == 2).count() == 2 && con.len() == 1; let mut s = if len { 1.0 } else { -1.0 }; if self.thu && self.rng.f() < 0.4 && (self.p.hinh.is_empty() || self.p.hinh.iter().any(|q| q.0[1] == i || q.0[2] == i)) { s = -s; } let g = PI / 3.0;
        let v: Vec<f32> = match con.len() { 1 if ba => vec![0.0], 1 => vec![s * g], 2 => vec![s * g, -s * g], 3 => vec![s * g, -s * g * 0.5 - s * 0.35, -s * g * 1.6], _ => (0..con.len()).map(|k| -2.0 + 4.0 * k as f32 / (con.len() - 1) as f32).collect() };
        let mut ok = true; for (k, (b, _)) in con.iter().enumerate() { if self.at[*b].is_some() { return false; } let a = if con.len() == 3 { match k { 0 => t + s * g, 1 => t - s * PI / 6.0, _ => t - s * 2.0 * PI / 3.0 } } else { t + v[k] }; ok &= self.nhanh(i, *b, a, s < 0.0); } ok
    }
}
fn va(p: &Pt, at: &[P]) -> f32 { let mut c = 0.0; for i in 0..at.len() { for j in i + 1..at.len() { if p.a[i].nb.iter().any(|b| b.0 == j) { continue; } let d = crate::geo::dist(at[i], at[j]); if d < DAI * 0.72 { c += (DAI * 0.72 - d) / DAI; } } } c }
/// Số liên kết đôi vẽ sai phía cis, trans.
fn sai_phia(p: &Pt, at: &[P]) -> usize { p.hinh.iter().filter(|(q, cung)| { let [x, a, b, y] = q.map(|i| at[i]); let u = [b[0] - a[0], b[1] - a[1]]; let f = |p: P, o: P| u[0] * (p[1] - o[1]) - u[1] * (p[0] - o[0]); (f(x, a) * f(y, b) > 0.0) != *cung }).count() }
fn dau_mach(p: &Pt) -> (usize, Vec<usize>) {
    // đường dài nhất theo nguyên tử nặng, ưu tiên nhiều C
    let xa = |s: usize| { let mut d: Vec<Option<(i32, usize)>> = vec![None; p.a.len()]; d[s] = Some((0, s)); let mut st = vec![s]; let mut best = (0, s); while let Some(x) = st.pop() { let dx = d[x].unwrap().0; if dx > best.0 { best = (dx, x); } for b in &p.a[x].nb { if d[b.0].is_none() && p.a[b.0].ten != "H" { d[b.0] = Some((dx + if p.a[b.0].ten == "C" { 20 } else if b.1 == 1 { 19 } else { 12 }, x)); st.push(b.0); } } } let mut v = vec![best.1]; while *v.last().unwrap() != s { v.push(d[*v.last().unwrap()].unwrap().1); } v };
    let s = (0..p.a.len()).find(|&i| p.a[i].ten != "H").unwrap_or(0); let a = xa(s); let b = xa(a[0]); (b[0], b)
}
fn xep(p: &Pt) -> Result<Vec<P>, String> { xep_chon(p, &|_| 0.0) }
/// `phat`: điểm trừ thêm cho mỗi cách xếp, như chữ đè lên nhau.
fn xep_chon(p: &Pt, phat: &dyn Fn(&[P]) -> f32) -> Result<Vec<P>, String> {
    let mut best: Option<(f32, Vec<P>)> = None;
    for t in 0..60u32 {
        let mut x = Xep { p, at: vec![None; p.a.len()], rng: Rng(977 + t * 7919), thu: t > 0 };
        let ok = if let Some(r) = p.vong.iter().max_by_key(|r| r.iter().map(|a| p.a[*a].nb.len()).sum::<usize>() * 10 + r.len()) {
            // vòng 6 đứng đỉnh; nhóm thế đầu tiên trong chuỗi nằm trên đỉnh
            let i = *r.iter().filter(|a| p.a[**a].nb.iter().any(|b| !p.cong_vong(**a, b.0) && p.a[b.0].ten != "H")).min().unwrap_or(&r[0]); let i = if p.vong.len() > 1 && p.a[i].nb.len() > 2 && p.a[i].nb.iter().all(|b| p.trong_vong(b.0)) { *r.iter().find(|a| p.a[**a].nb.len() == 2).unwrap_or(&i) } else { i }; x.at[i] = Some([0.0; 2]); let d = PI / 2.0 + if r.len() == 4 { PI / 4.0 } else { 0.0 }; let d = if p.vong.len() > 1 && p.vong.iter().any(|q| q != r && q.iter().filter(|a| r.contains(a)).count() == 2) { PI / 2.0 } else { d }; x.vong(i, d)
        } else {
            let (s, _) = dau_mach(p); x.at[s] = Some([0.0; 2]); let con: Vec<usize> = p.a[s].nb.iter().map(|b| b.0).collect(); let mut ok = true; let heavy = con.iter().position(|b| p.a[*b].ten != "H"); if let Some(k) = heavy { let ba = p.a[s].nb[k].1 == 3; ok &= x.nhanh(s, con[k], if ba { 0.0 } else { -PI / 6.0 }, true); } let rest: Vec<usize> = con.iter().copied().filter(|b| x.at[*b].is_none()).collect(); let m = rest.len(); for (j, b) in rest.iter().enumerate() { let a = if heavy.is_some() { PI - PI / 6.0 + (j as f32 - (m as f32 - 1.0) / 2.0) * if m == 3 { PI / 2.0 } else { 2.0 * PI / 3.0 } } else { TAU * j as f32 / m as f32 }; ok &= x.nhanh(s, *b, a, j % 2 == 0); } ok
        };
        if x.at.iter().any(|a| a.is_none()) { if ok { return Err("Vẽ riêng từng phân tử".into()); } continue; } let v: Vec<P> = x.at.iter().map(|a| a.unwrap()).collect(); let c = va(p, &v) + if ok { 0.0 } else { 100.0 } + 20.0 * sai_phia(p, &v) as f32 + phat(&v); if best.as_ref().is_none_or(|b| c < b.0 - 1e-3) { best = Some((c, v)); } if c < 1e-3 { break; }
    }
    match best { Some((c, v)) if c < 20.0 => Ok(v), _ => Err("Chưa vẽ được loại vòng này".into()) }
}

/// Nhãn một nhóm: các mảnh ký tự, mảnh nào là nguyên tử mang liên kết.
type Chu = Vec<(char, f32, f32)>;
#[derive(Clone, Debug)]
struct Nhom { xuoi: Vec<(String, i32)>, neo: usize, nguoc: bool, /// gốc ancol của ester khi nhóm là COO
    goc: usize }
fn nhom(ten: &str, h: i32, q: i32) -> Nhom { let mut v = vec![(ten.to_string(), 1)]; if h > 0 { v.push(("H".into(), h)); } if q != 0 { v.push((format!("^{}{}", if q.abs() > 1 { q.abs().to_string() } else { String::new() }, if q > 0 { "+" } else { "−" }), 1)); } Nhom { xuoi: v, neo: 0, nguoc: false, goc: usize::MAX } }
impl Nhom {
    /// Chữ, bề rộng, và tâm của nguyên tử mang liên kết tính từ mép trái.
    fn chu(&self) -> (Chu, f32, f32, f32) {
        let mut v: Chu = vec![]; let n = self.xuoi.len(); let mut tam = 0.0; let mut day = 0.0; let ord: Vec<usize> = if self.nguoc { (0..n).rev().collect() } else { (0..n).collect() };
        for i in ord { let (t, k) = &self.xuoi[i]; let x0 = viet(&v, CHU).1; if let Some(e) = t.strip_prefix('^') { v.extend(e.chars().map(|c| (c, 0.6, -0.5))); continue; } v.extend(t.chars().map(|c| if c.is_ascii_digit() { (c, 0.62, 0.22) } else { (c, 1.0, 0.0) })); if i == self.neo { let x1 = viet(&v, CHU).1; tam = (x0 + x1) / 2.0; day = (x1 - x0) / 2.0; } if *k > 1 { v.extend(k.to_string().chars().map(|c| (c, 0.62, 0.22))); } }
        let w = viet(&v, CHU).1; (v, w, tam, day)
    }
}
/// Bậc liên kết i - j để vẽ. N có hai nối đôi với O thì một nối là mũi tên cho - nhận; S, P, Cl theo cách vẽ đang chọn ở phần Lewis. 5: mũi tên chỉ vào j, 6: chỉ vào i.
fn bac_ve(p: &Pt, i: usize, j: usize, o: u8) -> u8 {
    if o != 2 { return o; } let mut_o = |k: usize| p.a[k].ten == "O" && p.a[k].nb.len() == 1 && p.a[k].h == 0;
    for (x, k, ma) in [(i, j, 5), (j, i, 6)] { if !mut_o(k) { continue; } let q = &p.a[x]; let thuong = match q.ten.as_str() { "N" => 3, "P" if !crate::lewis::noi_doi() => 3, "S" if !crate::lewis::noi_doi() => 2, "Cl" if !crate::lewis::noi_doi() => 1, _ => continue };
        let tong = q.h + q.nb.iter().map(|b| b.1 as i32).sum::<i32>(); let ds: Vec<usize> = q.nb.iter().filter(|b| b.1 == 2 && mut_o(b.0)).map(|b| b.0).collect(); let mui = ((tong - thuong - q.q) / 2).max(0) as usize; if ds.iter().rev().take(mui).any(|b| *b == k) { return ma; } }
    o
}
fn noi_net(b: &mut But, p: P, q: P, o: u8, lech: Option<P>) {
    let l = crate::geo::dist(p, q).max(1e-3); let u = [(q[0] - p[0]) / l, (q[1] - p[1]) / l]; let n = [-u[1], u[0]]; let e = 9.0;
    match (o, lech) { (2, Some(c)) => { b.net(&[p, q], 1.0, 0); let m = [(p[0] + q[0]) / 2.0, (p[1] + q[1]) / 2.0]; let s = if (c[0] - m[0]) * n[0] + (c[1] - m[1]) * n[1] > 0.0 { e + 1.0 } else { -e - 1.0 }; b.net(&[cong(cong(p, n, s), u, l * 0.14), cong(cong(q, n, s), u, -l * 0.14)], 0.9, 0); }
        (2, None) => for s in [-e / 2.0, e / 2.0] { b.net(&[cong(p, n, s), cong(q, n, s)], 0.9, 0); }, (3, _) => for s in [-e * 0.85, 0.0, e * 0.85] { b.net(&[cong(p, n, s), cong(q, n, s)], 0.85, 0); }, (5 | 6, _) => { b.net(&[p, q], 1.0, 0); let (m, s) = if o == 5 { (q, -1.0) } else { (p, 1.0) }; let k = (l * 0.5).min(11.0); let g = cong(m, u, k * s); b.net(&[cong(g, n, k * 0.55), m, cong(g, n, -k * 0.55)], 0.9, 0); }
        _ => b.net(&[p, q], 1.0, 0) }
}
/// Gộp nhóm chức cho kiểu thu gọn. Trả về đồ thị mới cùng nhãn từng nút.
fn gop(p: &Pt, cc: bool) -> (Pt, Vec<Nhom>) {
    let n = p.a.len(); let mut bo = vec![false; n]; let mut nh: Vec<Nhom> = p.a.iter().map(|a| nhom(&a.ten, a.h, a.q)).collect(); let mut a = p.a.clone();
    for i in 0..n { if bo[i] || p.trong_vong(i) { continue; } let don = |j: usize| p.a[j].nb.len() == 1;
        if p.a[i].ten == "N" { let o: Vec<usize> = p.a[i].nb.iter().filter(|b| p.a[b.0].ten == "O" && don(b.0) && b.1 == 2).map(|b| b.0).collect(); if o.len() == 2 { for j in o { bo[j] = true; a[i].nb.retain(|b| b.0 != j); } nh[i] = Nhom { xuoi: vec![("N".into(), 1), ("O".into(), 2)], neo: 0, nguoc: false, goc: usize::MAX }; } continue; }
        if p.a[i].ten != "C" { continue; } let Some(o) = p.a[i].nb.iter().find(|b| b.1 == 2 && p.a[b.0].ten == "O" && don(b.0)).map(|b| b.0) else { continue }; if p.a[i].nb.len() == 1 && p.a[i].h == 2 { continue; }
        let oh = p.a[i].nb.iter().find(|b| b.1 == 1 && p.a[b.0].ten == "O" && don(b.0) && p.a[b.0].q == 0).map(|b| b.0); let mut v = vec![("C".to_string(), 1), ("O".to_string(), 1)];
        if let Some(h) = oh { bo[h] = true; a[i].nb.retain(|b| b.0 != h); v = if p.a[i].h > 0 { vec![("H".into(), 1), ("C".into(), 1), ("O".into(), 1), ("O".into(), 1), ("H".into(), 1)] } else { vec![("C".into(), 1), ("O".into(), 1), ("O".into(), 1), ("H".into(), 1)] }; }
        else if p.a[i].h > 0 && p.a[i].nb.len() > 1 && !p.a[i].nb.iter().any(|b| p.a[b.0].ten == "O" && b.1 == 1) { v = vec![("C".into(), 1), ("H".into(), 1), ("O".into(), 1)]; } else if p.a[i].h > 0 { v = vec![("H".into(), 1), ("C".into(), 1), ("O".into(), 1)]; } else if !cc { continue; }
        let este = p.a[i].nb.iter().find(|b| b.1 == 1 && p.a[b.0].ten == "O" && p.a[b.0].nb.len() == 2 && !bo[b.0]).map(|b| b.0).filter(|_| cc && p.vong.is_empty() && oh.is_none()); let mut goc = usize::MAX;
        if let Some(e) = este { let r = p.a[e].nb.iter().map(|b| b.0).find(|b| *b != i).unwrap(); if !p.a[r].nb.iter().any(|b| b.1 == 2 && p.a[b.0].ten == "O") { bo[e] = true; for (x, y) in [(i, r), (r, i)] { for b in &mut a[x].nb { if b.0 == e { b.0 = y; } } } v.push(("O".into(), 1)); goc = r; } }
        let neo = v.iter().position(|q| q.0 == "C").unwrap(); bo[o] = true; a[i].nb.retain(|b| b.0 != o); nh[i] = Nhom { xuoi: v, neo, nguoc: false, goc };
    }
    let mut idx = vec![usize::MAX; n]; let mut k = 0; for i in 0..n { if !bo[i] { idx[i] = k; k += 1; } } let a2: Vec<Nt> = (0..n).filter(|i| !bo[*i]).map(|i| { let mut q = a[i].clone(); q.nb.retain(|b| !bo[b.0]); for b in &mut q.nb { b.0 = idx[b.0]; } q }).collect();
    (Pt { a: a2, vong: p.vong.iter().map(|r| r.iter().map(|x| idx[*x]).collect()).collect(), hinh: p.hinh.iter().map(|q| (q.0.map(|x| if idx[x] == usize::MAX { p.a[x].nb.iter().map(|b| idx[b.0]).find(|b| *b != usize::MAX && *b != idx[q.0[1]] && *b != idx[q.0[2]]).unwrap_or(0) } else { idx[x] }), q.1)).collect() }, (0..n).filter(|i| !bo[*i]).map(|i| { let mut q = nh[i].clone(); if q.goc != usize::MAX { q.goc = idx[q.goc]; } q }).collect())
}
/// Bỏ các nút đã gộp vào nút khác.
fn bot(p: Pt, nh: Vec<Nhom>, bo: &[bool]) -> (Pt, Vec<Nhom>) {
    let mut idx = vec![usize::MAX; p.a.len()]; let mut k = 0; for i in 0..p.a.len() { if !bo[i] { idx[i] = k; k += 1; } } let giu = |i: &usize| !bo[*i];
    let a = (0..p.a.len()).filter(giu).map(|i| { let mut q = p.a[i].clone(); q.nb.retain(|b| !bo[b.0]); for b in &mut q.nb { b.0 = idx[b.0]; } q }).collect(); let n2 = (0..p.a.len()).filter(giu).map(|i| { let mut q = nh[i].clone(); if q.goc != usize::MAX { q.goc = idx[q.goc]; } q }).collect();
    (Pt { a, vong: p.vong.iter().map(|r| r.iter().map(|i| idx[*i]).collect()).collect(), hinh: p.hinh.iter().map(|q| (q.0.map(|i| idx[i]), q.1)).collect() }, n2)
}
/// Kiểu thu gọn: dãy CH2 dài ở mạch hở viết thành [CH2]n; nhánh cạnh vòng hoặc cạnh liên kết đôi cis, trans viết liền một cụm như CH2OH, [CH2]7COOH, CH(CH3)2.
fn rut_ch2((mut p, mut nh): (Pt, Vec<Nhom>)) -> (Pt, Vec<Nhom>) {
    let n = p.a.len(); let mut bo = vec![false; n]; let ch2 = |nh: &[Nhom], i: usize| nh[i].xuoi.len() == 2 && nh[i].xuoi[0].0 == "C" && nh[i].xuoi[1] == ("H".to_string(), 2); let tru = p.hinh.iter().flat_map(|q| q.0).collect::<Vec<_>>();
    if tru.is_empty() && p.vong.is_empty() {
        for s in 0..n { if bo[s] || !ch2(&nh, s) || p.a[s].nb.len() != 2 || p.a[s].nb.iter().any(|b| b.1 != 1) { continue; } let mut v = vec![s]; let mut dau = [usize::MAX; 2];
            for (k, b) in p.a[s].nb.clone().into_iter().enumerate() { let (mut truoc, mut x) = (s, b.0); while ch2(&nh, x) && p.a[x].nb.len() == 2 && p.a[x].nb.iter().all(|b| b.1 == 1) { v.push(x); let y = p.a[x].nb.iter().map(|b| b.0).find(|b| *b != truoc).unwrap(); truoc = x; x = y; } dau[k] = x; if k == 0 { v.reverse(); } }
            if v.len() < 5 { continue; } let cuoi = [v[0], v[v.len() - 1]]; for &x in &v { bo[x] = x != s; } p.a[s].nb = vec![(dau[0], 1), (dau[1], 1)]; for k in 0..2 { for b in &mut p.a[dau[k]].nb { if cuoi.contains(&b.0) { b.0 = s; } } } nh[s] = Nhom { xuoi: vec![("[CH2]".into(), v.len() as i32)], neo: 0, nguoc: false, goc: usize::MAX }; }
        return bot(p, nh, &bo);
    }
    let mut dau: Vec<usize> = p.hinh.iter().flat_map(|q| [q.0[1], q.0[2]]).collect(); dau.extend((0..n).filter(|i| p.trong_vong(*i))); let ch3 = |nh: &[Nhom], i: usize| nh[i].xuoi.len() == 2 && nh[i].xuoi[0].0 == "C" && nh[i].xuoi[1] == ("H".to_string(), 3);
    for &c in &dau { for (s, _) in p.a[c].nb.clone() { if dau.contains(&s) || p.a[s].ten == "H" || p.a[s].ten == "*" || p.a[c].nb.iter().any(|b| b.0 == s && b.1 != 1) || nh[s].goc != usize::MAX { continue; } let mut metyl = vec![]; let mut v = vec![s]; let mut truoc = c; let mut thang = true;
        loop { let x = v[v.len() - 1]; let con: Vec<(usize, u8)> = p.a[x].nb.iter().copied().filter(|b| b.0 != truoc).collect(); match con.as_slice() { [] => break, [_, _, ..] if con.iter().all(|b| b.1 == 1 && ch3(&nh, b.0) && p.a[b.0].nb.len() == 1) => { metyl = con.iter().map(|b| b.0).collect(); break; } [(y, 1)] if !dau.contains(y) && p.a[*y].ten != "*" && nh[*y].goc == usize::MAX && nh[x].goc == usize::MAX => { truoc = x; v.push(*y); } _ => { thang = false; break; } } }
        if !thang || v.len() + metyl.len() < 2 { continue; } let mut x: Vec<(String, i32)> = vec![]; let mut i = 0; while i < v.len() { let mut k = i; while k < v.len() && ch2(&nh, v[k]) { k += 1; } if k - i >= 3 { x.push(("[CH2]".into(), (k - i) as i32)); i = k; } else { x.extend(nh[v[i]].xuoi.clone()); i += 1; } }
        if !metyl.is_empty() { x.push(("(CH3)".into(), metyl.len() as i32)); } for q in v[1..].iter().chain(&metyl) { bo[*q] = true; } nh[s] = Nhom { xuoi: x, neo: 0, nguoc: false, goc: usize::MAX }; } }
    bot(p, nh, &bo)
}
/// Mạch hở viết trên dòng: mạch chính nằm ngang, nhánh lên xuống.
fn ngang(p: &Pt, nh: &[Nhom], b: &mut But) -> bool {
    let n = p.a.len(); let tinh: Vec<(Chu, f32, f32, f32)> = nh.iter().map(|q| q.chu()).collect(); let (_, mut m) = dau_mach(p); if p.a[m[0]].ten == "O" && p.a[*m.last().unwrap()].ten != "O" { m.reverse(); } let phai = |v: &[usize]| { let z = &p.a[v[v.len() - 1]]; (nh[v[v.len() - 1]].xuoi.len() > 2) as i32 * 2 + (z.ten != "C") as i32 }; let mut r = m.clone(); r.reverse(); if phai(&r) > phai(&m) || phai(&r) == phai(&m) && r[0] < m[0] { m = r; }
    let fo = |i: usize| nh[i].xuoi.len() > 2 && nh[i].xuoi[0].0 == "H" && nh[i].xuoi[1].0 == "C"; if fo(*m.last().unwrap()) && !fo(m[0]) { m.reverse(); }
    let mut nh = nh.to_vec(); let k = m.len(); let mut tinh = tinh; if k > 1 && nh[m[0]].xuoi.len() > 1 && (p.a[m[0]].ten != "C" || nh[m[0]].xuoi.len() > 2 && nh[m[0]].goc == usize::MAX) { let q = &mut nh[m[0]]; if q.xuoi[0].0 != "H" || q.xuoi.len() > 3 { q.nguoc = true; } if q.xuoi.len() == 3 && q.xuoi[1].0 == "H" && q.xuoi[0].0 == "C" && q.xuoi[2].0 == "O" { *q = Nhom { xuoi: vec![("O".into(), 1), ("H".into(), 1), ("C".into(), 1)], neo: 2, nguoc: false, goc: usize::MAX }; } tinh[m[0]] = q.chu(); }
    for i in 1..k { if nh[m[i]].goc == m[i - 1] { nh[m[i]].nguoc = true; tinh[m[i]] = nh[m[i]].chu(); } }
    'thu: for bond in [34.0f32, 62.0, 92.0, 130.0, 175.0] {
        let mut at = vec![[f32::NAN; 2]; n]; let mut x = 0.0; let mut noi: Vec<(P, P, u8)> = vec![]; let o = |a: usize, b: usize| p.a[a].nb.iter().find(|q| q.0 == b).map_or(1, |q| q.1); let net = |a: usize, b: usize| bac_ve(p, a, b, o(a, b));
        let (cao, half) = (DAI + 6.0, CHU / 2.0 + 7.0);
        for (i, &a) in m.iter().enumerate() { if i > 0 { let c = m[i - 1]; let x0 = at[c][0] + tinh[c].1 - tinh[c].2 + 6.0; noi.push(([x0, 0.0], [x0 + bond, 0.0], net(c, a))); x = x0 + bond + 6.0 + tinh[a].2; } at[a] = [x, 0.0]; }
        for &a in &m { let mut con: Vec<usize> = p.a[a].nb.iter().map(|b| b.0).filter(|b| !m.contains(b)).collect(); con.sort_by_key(|b| (o(a, *b) != 2, p.a[*b].ten == "H", p.a[*b].nb.len())); let mut dx = vec![(0.0f32, -1.0f32), (0.0, 1.0)]; if a == m[0] { dx.push((-1.0, 0.0)); } if a == m[k - 1] { dx.push((1.0, 0.0)); }
            if con.len() == 1 && (p.a[a].ten != "C" || p.a[a].nb.iter().any(|b| b.1 == 3)) && (a == m[0] || a == m[k - 1]) && k > 1 { dx = vec![if a == m[0] { (-1.0, 0.0) } else { (1.0, 0.0) }]; }
            if con.len() > dx.len() { return false; } let mut st: Vec<(usize, usize, (f32, f32))> = con.into_iter().zip(dx).map(|(b, d)| (a, b, d)).collect();
            while let Some((a, c, d)) = st.pop() { let bond = if m.contains(&a) && d.0 != 0.0 { bond.min(62.0) } else { 26.0 }; let e = if d.0 == 0.0 { cao } else { bond + 12.0 + tinh[a].1 - tinh[a].2 + tinh[c].2 }; let e = if d.0 < 0.0 { bond + 12.0 + tinh[a].2 + tinh[c].1 - tinh[c].2 } else { e }; at[c] = [at[a][0] + d.0 * e, at[a][1] + d.1 * e];
                noi.push(if d.0 == 0.0 { ([at[a][0], at[a][1] + d.1 * half], [at[c][0], at[c][1] - d.1 * half], net(a, c)) } else if d.0 > 0.0 { let x0 = at[a][0] + tinh[a].1 - tinh[a].2 + 6.0; ([x0, at[a][1]], [x0 + bond, at[a][1]], net(a, c)) } else { let x0 = at[a][0] - tinh[a].2 - 6.0; ([x0, at[a][1]], [x0 - bond, at[a][1]], net(a, c)) });
                let mut con: Vec<usize> = p.a[c].nb.iter().map(|b| b.0).filter(|b| *b != a).collect(); con.sort_by_key(|b| p.a[*b].ten == "H"); let t = [d, (d.1, d.0), (-d.1, -d.0)]; if con.len() > 3 { return false; } for (q, e) in con.into_iter().zip(t) { st.push((c, q, e)); } }
        }
        let hop = |i: usize| [at[i][0] - tinh[i].2 - 9.0, at[i][1] - half + 3.0, at[i][0] - tinh[i].2 + tinh[i].1 + 9.0, at[i][1] + half - 3.0];
        for i in 0..n { let a = hop(i); for j in i + 1..n { let c = hop(j); if a[0] < c[2] && c[0] < a[2] && a[1] < c[3] && c[1] < a[3] { continue 'thu; } } for l in &noi { let (x0, x1, y0, y1) = (l.0[0].min(l.1[0]), l.0[0].max(l.1[0]), l.0[1].min(l.1[1]), l.0[1].max(l.1[1])); if x0 < a[2] - 4.0 && x1 > a[0] + 4.0 && y0 < a[3] - 1.0 && y1 > a[1] + 1.0 { continue 'thu; } } }
        for i in 0..n { chu(b, &tinh[i].0, [at[i][0] - tinh[i].2, at[i][1] - CHU / 2.0]); } for (u, v, o) in noi { noi_net(b, u, v, o, None); } return true;
    }
    false
}
fn chu(b: &mut But, t: &Chu, at: P) { let m = 0.85f32.min(CHU * 0.082 / b.pen.base); for l in viet(t, CHU).0 { let l: Vec<P> = l.iter().map(|q| [q[0] + at[0], q[1] + at[1]]).collect(); b.chu_1(&l, m); } }

/// Vẽ công thức, góc trên trái ở gốc toạ độ.
pub fn ve(s: &str, kieu: Kieu, vong_tron: bool, pen: Pen) -> Result<Vec<Seg>, String> {
    let sm = tim(s).unwrap_or(s); let mut goc0 = Pt::doc(sm)?; if kieu == Kieu::Gon { goc0.them_h_hinh(); } let goc0 = goc0; let mut b = But::new(Pen { base: pen.base.min(6.0), ..pen }, true); let ho = goc0.vong.is_empty();
    let khung1 = kieu == Kieu::Khung && goc0.a.iter().filter(|a| a.ten == "C").count() > 1;
    let (p, nh) = if kieu == Kieu::Du { let mut q = goc0.clone(); q.them_h(); let nh = q.a.iter().map(|a| nhom(&a.ten, 0, a.q)).collect::<Vec<_>>(); (q, nh) } else if khung1 { if ho { (goc0.clone(), goc0.a.iter().map(|a| nhom(&a.ten, a.h, a.q)).collect()) } else { let mut q = gop(&goc0, false); let co: Vec<bool> = q.0.a.iter().map(|_| true).collect(); let _ = co; q.1.iter_mut().zip(&q.0.a).for_each(|(n, a)| if a.ten == "C" && a.nb.len() > 1 && n.xuoi.len() <= 2 { n.neo = 0; }); q } } else { rut_ch2(gop(&goc0, true)) };
    if ho && !khung1 && goc0.hinh.is_empty() && ngang(&p, &nh, &mut b) { return Ok(don(b.out)); }
    // liên kết đôi cis, trans đặt nằm ngang, liên kết dài hơn cho đủ chỗ chữ
    let at = if let (Some((q, _)), true) = (p.hinh.first(), ho && !khung1) {
        let k = if kieu == Kieu::Gon { 1.25 } else { 1.0 }; let xoay = |at: &[P]| -> Vec<P> { let t = -goc(at[q[1]], at[q[2]]); let t = if t.cos() < 0.0 { t + PI } else { t }; let (s, c) = t.sin_cos(); at.iter().map(|a| [(a[0] * c - a[1] * s) * k, (a[0] * s + a[1] * c) * k]).collect() };
        // khung chữ của từng nút, chữ quay về phía không có liên kết
        let hop = |at: &[P], i: usize| { let u = p.a[i].nb.iter().map(|b| at[b.0][0] - at[i][0]).sum::<f32>(); let mut q = nh[i].clone(); q.nguoc = u > 0.3 * DAI && q.xuoi.len() > 1; let (_, w, m, _) = q.chu(); [at[i][0] - m, at[i][1] - CHU / 2.0, at[i][0] - m + w, at[i][1] + CHU / 2.0] };
        let de = |at: &[P]| { let at = xoay(at); let h: Vec<[f32; 4]> = (0..at.len()).map(|i| hop(&at, i)).collect(); let mut n = 0; for i in 0..h.len() { for j in i + 1..h.len() { if h[i][0] < h[j][2] && h[j][0] < h[i][2] && h[i][1] < h[j][3] && h[j][1] < h[i][3] { n += 1; } } } n as f32 * 0.5 };
        xoay(&if kieu == Kieu::Gon { xep_chon(&p, &de)? } else { xep(&p)? })
    } else { xep(&p)? };
    let an = |i: usize| { let a = &p.a[i]; a.ten == "*" || a.ten == "C" && a.q == 0 && kieu != Kieu::Du && (p.trong_vong(i) || (khung1 && nh[i].xuoi.len() <= 2 && !(a.nb.len() == 1 && !ho && nh[i].xuoi.len() > 1) && !nh[i].xuoi.iter().any(|q| q.0 == "O"))) };
    // hướng chữ: chìa ra phía không có liên kết
    let mut nhan: Vec<Option<(Chu, f32, f32, f32)>> = vec![]; for i in 0..p.a.len() { if an(i) { nhan.push(None); continue; } let mut q = nh[i].clone(); let u = p.a[i].nb.iter().fold(0.0, |s, b| s + (at[b.0][0] - at[i][0]) / DAI); if u > 0.3 && q.xuoi.len() > 1 { q.nguoc = true; if q.xuoi.len() == 3 && q.xuoi[1].0 == "H" && q.xuoi[2].0 == "O" { q = Nhom { xuoi: vec![("O".into(), 1), ("H".into(), 1), ("C".into(), 1)], neo: 2, nguoc: false, goc: usize::MAX }; } } nhan.push(Some(q.chu())); }
    let thom: Vec<&Vec<usize>> = p.vong.iter().filter(|r| vong_tron && r.len() == 6 && r.iter().all(|a| p.a[*a].thom && p.a[*a].ten == "C" || p.a[*a].thom && p.a[*a].ten == "N") && r.iter().all(|a| p.a[*a].nb.iter().any(|b| b.1 == 2 && p.a[b.0].thom))).collect(); let tam = |r: &Vec<usize>| r.iter().fold([0.0; 2], |s, x| cong(s, at[*x], 1.0 / r.len() as f32));
    for i in 0..p.a.len() { for &(j, o) in &p.a[i].nb { if j < i { continue; }
        let cat = |i: usize, t: f32| match &nhan[i] { None => 0.0, Some(n) => { let (c, s) = (t.cos().abs(), t.sin().abs()); ((if t.cos() > 0.0 { n.1 - n.2 } else { n.2 }.max(n.3) + 6.0) / c.max(1e-3)).min((CHU / 2.0 + 7.0) / s.max(1e-3)) } }; let t = goc(at[i], at[j]); let u = huong(t); let (a, c) = (cong(at[i], u, cat(i, t)), cong(at[j], u, -cat(j, t + PI)));
        let r = p.vong.iter().filter(|r| r.contains(&i) && r.contains(&j)).min_by_key(|r| (r.iter().filter(|a| p.a[**a].nb.iter().any(|b| b.1 == 2 && r.contains(&b.0))).count() as i32 * -1, r.len())); let o = if thom.iter().any(|r| r.contains(&i) && r.contains(&j)) { 1 } else { o };
        let lech = r.map(&tam).or_else(|| if an(i) && an(j) && p.a[i].nb.len() + p.a[j].nb.len() > 2 { let v: Vec<P> = [i, j].iter().flat_map(|&x| p.a[x].nb.iter().map(|b| b.0).filter(|b| *b != i && *b != j).map(|b| at[b])).collect(); let n = v.len() as f32; let l: Vec<P> = v; let m = [(at[i][0] + at[j][0]) / 2.0, (at[i][1] + at[j][1]) / 2.0]; let q = l.iter().fold([0.0; 2], |s, x| cong(s, *x, 1.0 / n)); if ((q[0] - m[0]) * -u[1] + (q[1] - m[1]) * u[0]).abs() < 4.0 { Some(l[0]) } else { Some(q) } } else { None }); noi_net(&mut b, a, c, bac_ve(&p, i, j, o), lech); } }
    for r in thom { let c = tam(r); b.net(&cung(c[0], c[1], DAI * 0.58, DAI * 0.58, -90.0, 270.0), 0.9, 0); }
    for (i, n) in nhan.iter().enumerate() { if let Some((t, _, m, _)) = n { chu(&mut b, t, [at[i][0] - m, at[i][1] - CHU / 2.0]); } }
    Ok(don(b.out))
}
fn don(mut s: Vec<Seg>) -> Vec<Seg> { let r = khung(&s); for g in &mut s { for p in [&mut g.a, &mut g.b] { p[0] -= r.x0; p[1] -= r.y0; } } s }

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Feel;
    const PEN: Pen = Pen { color: 0, base: 3.4, feel: Feel { contrast: 0.6, direction: false, kind: 0 } };
    /// Công thức phân tử C, H, O, N.
    fn cthh(s: &str) -> (i32, i32, i32, i32) { let p = Pt::doc(tim(s).unwrap_or(s)).unwrap(); let d = |t: &str| p.a.iter().filter(|a| a.ten == t).count() as i32; (d("C"), p.a.iter().map(|a| a.h).sum(), d("O"), d("N")) }
    #[test] fn dung_cong_thuc_phan_tu() {
        for (t, k) in [("benzen", (6, 6, 0, 0)), ("Axit axetic", (2, 4, 2, 0)), ("anilin", (6, 7, 0, 1)), ("naphtalen", (10, 8, 0, 0)), ("Caffeine", (8, 10, 2, 4)), ("aspirin", (9, 8, 4, 0)), ("glucozơ", (6, 12, 6, 0)), ("fructozơ", (6, 12, 6, 0)), ("isopren", (5, 8, 0, 0)), ("axit xitric", (6, 8, 7, 0)), ("lysin", (6, 14, 2, 2)), ("etyl axetat", (4, 8, 2, 0)), ("TNT", (7, 5, 6, 3)), ("Pyrrole", (4, 5, 0, 1)), ("Menthol", (10, 20, 1, 0)), ("Limonene", (10, 16, 0, 0)), ("ancol etylic", (2, 6, 1, 0)), ("Gly-Ala", (5, 10, 3, 2)), ("Paracetamol", (8, 9, 2, 1)), ("Anthracene", (14, 10, 0, 0))] { assert_eq!(cthh(t), k, "{t}"); }
    }
    #[test] fn moi_chat_ve_duoc_ca_ba_kieu() {
        for c in CHAT { for k in [Kieu::Khung, Kieu::Gon, Kieu::Du] { let s = ve(c.0, k, true, PEN).unwrap_or_else(|e| panic!("{} {k:?}: {e}", c.0)); let r = khung(&s); assert!(!s.is_empty() && s.iter().all(|g| g.a[0].is_finite() && g.b[1].is_finite()), "{}", c.0); assert!(r.x1 < 1500.0 && r.y1 < 900.0, "{} {k:?} {r:?}", c.0); } }
    }
    #[test] fn cho_nhan() {
        let f = |s: &str| { let p = Pt::doc(s).unwrap(); let mut v = [0; 2]; for i in 0..p.a.len() { for &(j, o) in &p.a[i].nb { if j > i { match bac_ve(&p, i, j, o) { 2 => v[0] += 1, 5 | 6 => v[1] += 1, _ => {} } } } } v };
        // số nối đôi, số mũi tên
        for (s, mui, doi) in [("CN(=O)=O", [1, 1], [1, 1]), ("O=N(=O)C", [1, 1], [1, 1]), ("CS(=O)(=O)O", [0, 2], [2, 0]), ("CS(=O)C", [0, 1], [1, 0]), ("O=S=O", [1, 1], [2, 0]), ("COP(=O)(OC)OC", [0, 1], [1, 0]), ("CC(=O)O", [1, 0], [1, 0]), ("C[N+](=O)[O-]", [1, 0], [1, 0]), ("CC(=S)C", [1, 0], [1, 0])] { assert_eq!(f(s), mui, "{s}"); crate::lewis::dat_noi_doi(true); assert_eq!(f(s), doi, "{s}"); crate::lewis::dat_noi_doi(false); }
    }
    #[test] fn khong_de_nguyen_tu_len_nhau() { for c in CHAT { let p = Pt::doc(c.2).unwrap(); let at = xep(&p).unwrap(); assert!(va(&p, &at) < 0.02, "{} {}", c.0, va(&p, &at)); for i in 0..p.a.len() { for b in &p.a[i].nb { assert!((crate::geo::dist(at[i], at[b.0]) - DAI).abs() < 1.0, "{}", c.0); } } } }
    #[test] fn go_sai_khong_sap() { for s in ["", "(", ")", "C(", "C1", "1", "c", "cc", "C=", "[", "[]", "[N", "C(C)(C)(C)(C)C", "xyz", "C%", "C%1", "C11", "=C", "C.C", "C1CC1C1", "[NH4+]", "[Na+]", "C1CC2CCC1C2", "#", "CCCCCCCCCCCCCCCCCCCC", "O=C=O", "C%12CC%12", "é"] { for k in [Kieu::Khung, Kieu::Gon, Kieu::Du] { let _ = ve(s, k, true, PEN); } } assert!(ve("O=C=O", Kieu::Du, true, PEN).is_ok()); assert!(ve("axit", Kieu::Gon, true, PEN).is_err()); }
}
