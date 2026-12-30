//! Linh kiện mạch điện của gói circuitikz, vẽ theo kí hiệu sách giáo khoa Vật lí.
use super::tikz::Stroke;
type P2 = [f32; 2];
#[derive(Default)]
pub(super) struct Ra { pub lines: Vec<Stroke>, pub dots: Vec<(P2, bool)>, pub text: Vec<(P2, [i8; 2], String)>, pub odd: bool }
#[derive(Clone, Copy, PartialEq)]
pub(super) enum K { Wire, Open, R, Var, C, L, Cell, Cells, Ac, Dc, Flow, Lamp, Meter(char), Off, On, Diode, Led, Fuse }

pub(super) fn kind(k: &str) -> Option<K> { Some(match k {
    "short" => K::Wire, "open" => K::Open, "R" | "european resistor" | "american resistor" | "resistor" | "generic" | "xgeneric" | "ageneric" => K::R, "vR" | "pR" | "variable resistor" | "potentiometer" | "variable european resistor" | "variable american resistor" | "european potentiometer" | "american potentiometer" | "tgeneric" => K::Var,
    "C" | "capacitor" | "cC" | "eC" | "pC" | "polar capacitor" | "ecapacitor" | "curved capacitor" | "vC" | "variable capacitor" => K::C, "L" | "inductor" | "cute inductor" | "american inductor" | "european inductor" | "vL" => K::L, "battery1" | "battery2" => K::Cell, "battery" => K::Cells,
    "sV" | "vsourcesin" | "sinusoidal voltage source" | "vsourcesinusoidal" | "isourcesin" | "sI" => K::Ac, "V" | "vsource" | "american voltage source" | "european voltage source" | "voltage source" | "dcvsource" => K::Dc, "I" | "isource" | "american current source" | "european current source" | "current source" => K::Flow,
    "lamp" | "bulb" => K::Lamp, "ammeter" => K::Meter('A'), "voltmeter" => K::Meter('V'), "ohmmeter" => K::Meter('Ω'), "rmeter" | "rmeterwa" | "smeter" | "qiprobe" => K::Meter(' '),
    "switch" | "spst" | "nos" | "normal open switch" | "opening switch" | "closing switch" | "ospst" | "ohmic switch" | "push button" | "normally open push button" => K::Off, "ncs" | "cspst" | "normal closed switch" | "normally closed push button" => K::On,
    "D" | "D*" | "Do" | "diode" | "full diode" | "empty diode" | "stroke diode" | "zD" | "zDo" => K::Diode, "led" | "leD" | "leDo" | "leD*" | "pD" => K::Led, "fuse" | "afuse" => K::Fuse, _ => return None }) }

pub(super) fn draw(a: P2, b: P2, kv: &[(String, String)]) -> Ra {
    let mut o = Ra::default(); let Some((ki, name)) = kv.iter().find_map(|k| kind(&k.0).map(|q| (q, k.1.clone()))) else { return o }; let d = [b[0] - a[0], b[1] - a[1]]; let l = d[0].hypot(d[1]); if l < 1e-3 { return o; } let u = [d[0] / l, d[1] / l];
    let flip = kv.iter().any(|k| k.0 == "invert"); let c = [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0]; let s = (l / 1.3).min(1.0); let at = |x: f32, y: f32| -> P2 { let x = if flip { -x } else { x } * s; let y = y * s; [c[0] + u[0] * x - u[1] * y, c[1] + u[1] * x + u[0] * y] };
    let mut v: Vec<Vec<P2>> = vec![]; let half; let ring = |r: f32| (0..=48).map(|i| { let (s, q) = (i as f32 * std::f32::consts::TAU / 48.0).sin_cos(); [r * q, r * s] }).collect::<Vec<P2>>(); let slab = |w: f32, h: f32| vec![[-w, -h], [w, -h], [w, h], [-w, h], [-w, -h]]; let head = |p: P2, g: f32| { let k = 0.15f32; let f = |a: f32| { let (s, q) = (g + a).sin_cos(); [p[0] - k * q, p[1] - k * s] }; vec![f(0.42), p, f(-0.42)] };
    let side; let mut inside = String::new();
    match ki {
        K::Wire | K::Open => { half = 0.0; side = 0.05; } K::R => { half = 0.42; v.push(slab(0.42, 0.15)); side = 0.22; } K::Fuse => { half = 0.38; v.push(slab(0.38, 0.12)); v.push(vec![[-0.38, 0.0], [0.38, 0.0]]); side = 0.2; }
        K::Var => { half = 0.42; v.push(slab(0.42, 0.15)); v.push(vec![[-0.3, -0.36], [0.3, 0.36]]); v.push(head([0.3, 0.36], 0.876)); side = 0.42; }
        K::C => { half = 0.08; for x in [-0.08, 0.08] { v.push(vec![[x, -0.27], [x, 0.27]]); } side = 0.34; } K::L => { half = 0.48; let mut p = vec![]; for k in 0..4 { for i in 0..=10 { let (s, q) = (std::f32::consts::PI * (1.0 - i as f32 / 10.0)).sin_cos(); p.push([-0.36 + 0.24 * k as f32 + 0.12 * q, 0.17 * s]); } } v.push(p); side = 0.24; }
        K::Cell | K::Cells => { let n = if ki == K::Cell { 1 } else { 2 }; half = if n == 1 { 0.07 } else { 0.21 }; for k in 0..n { let x = -half + 0.28 * k as f32; v.push(vec![[x, -0.3], [x, 0.3]]); v.push(vec![[x + 0.14, -0.15], [x + 0.14, 0.15]]); } side = 0.36; }
        K::Ac | K::Dc | K::Flow | K::Lamp | K::Meter(_) => { half = 0.3; v.push(ring(0.3)); side = 0.36; match ki { K::Lamp => { let q = 0.212; v.push(vec![[-q, -q], [q, q]]); v.push(vec![[-q, q], [q, -q]]); } K::Flow => { v.push(vec![[-0.18, 0.0], [0.18, 0.0]]); v.push(head([0.18, 0.0], 0.0)); } K::Ac => inside = "∼".into(), K::Meter(c) => inside = c.to_string(), _ => { v.push(vec![[-0.22, 0.0], [-0.08, 0.0]]); v.push(vec![[0.08, 0.0], [0.22, 0.0]]); v.push(vec![[0.15, -0.07], [0.15, 0.07]]); if !flip { for l in v.iter_mut().skip(1) { for p in l { p[0] = -p[0]; } } } } } }
        K::Off | K::On => { half = 0.3; let y = if ki == K::On { 0.05 } else { 0.24 }; v.push(vec![[-0.3, 0.0], [0.28, y]]); o.dots.extend([(at(-0.3, 0.0), true), (at(0.3, 0.0), true)]); side = 0.32; }
        K::Diode | K::Led => { half = 0.17; v.push(vec![[-0.17, -0.2], [0.17, 0.0], [-0.17, 0.2], [-0.17, -0.2]]); v.push(vec![[0.17, -0.2], [0.17, 0.2]]); side = if ki == K::Led { 0.5 } else { 0.28 }; if ki == K::Led { for x in [-0.08f32, 0.1] { v.push(vec![[x, 0.24], [x + 0.16, 0.46]]); v.push(head([x + 0.16, 0.46], 0.942)); } } }
    }
    let mut ink = |l: Vec<P2>| o.lines.push(Stroke { l, dash: 0, hi: false }); if ki == K::Wire { ink(vec![a, b]); } else if ki != K::Open { let (p, q) = (at(if flip { half } else { -half }, 0.0), at(if flip { -half } else { half }, 0.0)); ink(vec![a, p]); ink(vec![q, b]); } for l in v { ink(l.into_iter().map(|p| at(p[0], p[1])).collect()); }
    // chữ đứng thẳng bên trái hay bên phải chiều vẽ
    let place = |left: bool, k: f32| -> (P2, [i8; 2]) { let g = if left { 1.0 } else { -1.0 }; let n = [-u[1] * g, u[0] * g]; let r = |v: f32| if v.abs() < 0.383 { 0 } else { v.signum() as i8 }; let k = k * s; ([c[0] + n[0] * k, c[1] + n[1] * k], [r(n[0]), r(n[1])]) };
    let mut put = |left: bool, k: f32, t: &str| { let (p, s) = place(left, k); o.text.push((p, s, t.to_string())); }; let mut used = [false; 2];
    if !name.is_empty() { put(true, side, &name); used[1] = true; } let mut flow = None;
    for (k, t) in kv { let left = !k.contains('_'); match k.trim_end_matches(['_', '^', '>', '<']) { "l" | "label" | "a" | "annotation" | "l2" => { let left = if k.starts_with('a') { !left && k != "a" } else { left }; if t.is_empty() { continue; } put(left, side, t); used[left as usize] = true; } "v" if !t.is_empty() => { let left = k.contains('^'); let left = if used[left as usize] { !left } else { left }; put(left, side, t); used[left as usize] = true; } "i" | "f" if !t.is_empty() => flow = Some((t.clone(), left, k.contains('<'))), "t" => inside = t.clone(), _ => {} } }
    if !inside.trim().is_empty() { let t = if inside == "∼" { "$\\sim$".into() } else { inside }; o.text.push((c, [0, 0], t)); }
    if let Some((t, left, back)) = flow { let x = if ki == K::Wire { 0.0 } else { (half * s + l / 2.0) / 2.0 / s }; let g = if back { std::f32::consts::PI } else { 0.0 }; let p = [x + if back { -0.08 } else { 0.08 }, 0.0]; o.lines.push(Stroke { l: head(p, g).into_iter().map(|p| at(p[0], p[1])).collect(), dash: 0, hi: false }); let (m, sd) = place(left, 0.12); let q = at(x, 0.0); o.text.push(([m[0] - c[0] + q[0], m[1] - c[1] + q[1]], sd, t)); }
    for (k, _) in kv { if let [x, '-', y] | ['-', x, y] = k.chars().chain(" ".chars()).take(3).collect::<Vec<_>>()[..] { let q = |c: char| match c { '*' => Some(true), 'o' => Some(false), _ => None }; if k.starts_with('-') { if let Some(f) = q(x) { o.dots.push((b, f)); } let _ = y; } else { if let Some(f) = q(x) { o.dots.push((a, f)); } if let Some(f) = q(y) { o.dots.push((b, f)); } } } }
    o
}
