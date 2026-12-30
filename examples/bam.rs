use bangphan::{congthuc::Soan, bpt, dothi, trucso, geo::*, Feel};
fn main() { let k: Vec<char> = "xxxyy/^()+-=12250,;[]√²ⒻⓅⓇⒷⓁⒺⓢⓛπ_<≤>|→←⌫↵ ".chars().collect(); let mut r = std::env::args().nth(1).and_then(|a| a.parse().ok()).unwrap_or(1u32);
    let pen = Pen { color: 1, base: 3.0, feel: Feel { contrast: 0.6, direction: false, kind: 0 } }; let (mut a, mut b, mut c) = (0, 0, 0); let t0 = std::time::Instant::now(); let mut lau = (0.0f32, String::new());
    while t0.elapsed().as_secs() < 40 { let mut s = Soan::new("", 3); r = r.wrapping_mul(1664525).wrapping_add(1013904223); let n = 1 + (r >> 20) % 14;
        for _ in 0..n { r = r.wrapping_mul(1664525).wrapping_add(1013904223); match k[(r >> 16) as usize % k.len()] { '→' => s.dich(1), '←' => s.dich(-1), '⌫' => s.xoa(), '↵' => { s.xuong_dong(); } c => s.go(c) } }
        let t = s.chuoi(); let t1 = std::time::Instant::now();
        let e = std::panic::catch_unwind(|| { let mut q = (0, 0, 0);
            for l in t.lines() { if let Ok(h) = dothi::doc(l) { q.0 += 1; let k = h.khao_sat(); let v = [(h.clone(), k)]; let _ = dothi::bang(&v[0].0, &v[0].1, [0.0; 2], pen); let (f, st) = dothi::khung(&v); let kk = 55.0f64.min(1210.0 / (f[1] - f[0])).min(880.0 / (f[3] - f[2])); let f = f.map(|x| (x * kk) as f32); let mut g = Geo::default(); let ax = axes_at(&mut g, Snap::New(K::Free, [0; 4], [900.0, 900.0]), [f[0], -f[3]], [f[1], -f[2]], kk as f32, [st[0] as f32, st[1] as f32], pen); g.func(ax, l, 0, pen); let pos = g.eval(); let mut o = vec![]; for i in 0..g.n.len() { g.build(i as u32, &pos, &mut o); } assert!(o.len() < 60000, "{} nét", o.len()); } }
            if let Ok(v) = trucso::doc(&t) { q.1 += 1; trucso::ve(&v, [0.0; 2], pen); }
            if let Ok(v) = bpt::parse(&t) { q.2 += 1; let mut g = Geo::default(); bpt::draw(&mut g, &v, None, [900.0; 2], 0, pen); let pos = g.eval(); let mut o = vec![]; for i in 0..g.n.len() { g.build(i as u32, &pos, &mut o); } assert!(o.len() < 60000, "{} nét", o.len()); } q });
        match e { Ok(q) => { a += q.0; b += q.1; c += q.2; } Err(_) => println!("SẬP: {t:?}") } let d = t1.elapsed().as_secs_f32(); if d > lau.0 { lau = (d, t); } }
    println!("{a} hàm, {b} trục số, {c} hệ; lâu nhất {lau:?}"); }
