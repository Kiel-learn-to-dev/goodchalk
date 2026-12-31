//! Direct3D 11: ô mực giữ sẵn, lớp nét đang viết, và bảng nút vẽ bằng Direct2D.
use bangphan::{geo::NONE, Board, Rect, Seg, PAGE_W};
use bangphan::{dam, mau_so, muc};
use bangphan::{face, unit};
use std::collections::HashMap;
use windows::core::{s, w, Interface, Result, PCSTR, PCWSTR};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Direct2D::{Common::*, *};
use windows::Win32::Graphics::Direct3D::{Fxc::*, *};
use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::Graphics::DirectWrite::*;
use windows::Win32::Graphics::Dxgi::{Common::*, *};
use windows::Win32::Graphics::Imaging::*;
use windows::Win32::System::Com::*;

pub const TILE: i32 = 512;
const DYN: usize = 8192;
const fn hex(c: u32) -> [f32; 4] { [(c >> 16 & 255) as f32 / 255.0, (c >> 8 & 255) as f32 / 255.0, (c & 255) as f32 / 255.0, 1.0] }
/// 30 màu có sẵn, xếp 3 hàng 10 màu.
/// Màu của nét, alpha là độ đậm nhạt.
pub const fn rgba(c: u8) -> [f32; 4] { let q = COLORS[mau_so(c) as usize]; [q[0], q[1], q[2], dam(c)] }
pub const COLORS: [[f32; 4]; 30] = [hex(0xF5F7F0), hex(0xD0D3D0), hex(0x9EA39F), hex(0x5A5F5C), hex(0x101412), hex(0xFFF3D6), hex(0xFFC9D3), hex(0xFF9EB8), hex(0xFF5FA8), hex(0xFF3B3B), hex(0xFF6A3D), hex(0xFF9A2E), hex(0xFFC21F), hex(0xFFE600), hex(0xFFF57A), hex(0xC6F24E), hex(0x5BE05B), hex(0x9BF2C0), hex(0x2FD3B0), hex(0x2EF0FF), hex(0x8FD8FF), hex(0x4AA8FF), hex(0x2F6BFF), hex(0x1E3FA8), hex(0xC9B8FF), hex(0x9A6BFF), hex(0xC04DFF), hex(0x9A6034), hex(0xD9AE7A), hex(0x8C1F38)];

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Cb { origin: [f32; 2], zoom: f32, kind: f32, target: [f32; 2], page: [f32; 2], color: [f32; 4], rect: [f32; 4], face: [[f32; 4]; 4] }

pub struct Tex { pub rtv: ID3D11RenderTargetView, pub srv: ID3D11ShaderResourceView, tex: ID3D11Texture2D }
struct Tile { t: Tex, used: u64, valid: bool, /// có ảnh chưa kịp tải lúc dựng ô
    miss: bool }
/// Ảnh đang nằm trên card.
struct Img { srv: ID3D11ShaderResourceView, w: u32, bytes: usize, used: std::cell::Cell<u64> }
/// Đánh dấu bản nhỏ dùng cho ảnh thu nhỏ.
pub const SMALL: u32 = 1 << 31;
const IMG_CAP: usize = 420 << 20;
/// Một hình chữ nhật dán lên màn hình.
pub type Quad = (ID3D11ShaderResourceView, [f32; 4]);
/// Nhóm nét cùng màu, cùng loại, vẽ đè lên bảng theo khung nhìn riêng.
pub type Over = (Vec<Seg>, u8, u8, View);
pub struct Panel { t: Tex, bmp: ID2D1Bitmap1, pub w: f32, pub h: f32 }

/// Khung nhìn: `ox, oy` là góc trên trái cửa sổ theo px của trang, luôn là số nguyên.
#[derive(Clone, Copy, PartialEq)]
pub struct View { pub ox: f32, pub oy: f32, pub zoom: f32, pub page_h: f32 }

pub struct Gpu {
    sheets: HashMap<u32, Sheet>, sheet: u32,
    dev: ID3D11Device, ctx: ID3D11DeviceContext, swap: IDXGISwapChain1, pub wait: HANDLE, adapter: IDXGIAdapter,
    back: Option<ID3D11RenderTargetView>, pub w: i32, pub h: i32,
    vs_seg: ID3D11VertexShader, vs_quad: ID3D11VertexShader, ps_seg: ID3D11PixelShader, ps_board: ID3D11PixelShader,
    ps_ink: ID3D11PixelShader, ps_copy: ID3D11PixelShader, ps_img: ID3D11PixelShader, layout: ID3D11InputLayout,
    bmax: ID3D11BlendState, bover: ID3D11BlendState, bnone: ID3D11BlendState, rast: ID3D11RasterizerState,
    cb: ID3D11Buffer, dynb: ID3D11Buffer, grain: ID3D11ShaderResourceView, samp: ID3D11SamplerState,
    segb: ID3D11Buffer, seg_cap: usize, seg_len: usize,
    tile_mask: Tex, wet: Option<Tex>, tail: Option<Tex>, wet_drawn: usize, wet_view: Option<View>,
    tiles: HashMap<(i32, i32), Tile>, pool: Vec<Tex>, tile_key: (f32, f32), frame: u64,
    pub d2: ID2D1DeviceContext, dw: IDWriteFactory, toan: std::cell::Cell<Option<PCWSTR>>, wic: IWICImagingFactory, imgs: HashMap<u32, Img>, missed: std::cell::Cell<bool>,
}

fn sv(b: &ID3DBlob) -> &[u8] { unsafe { std::slice::from_raw_parts(b.GetBufferPointer() as *const u8, b.GetBufferSize()) } }
fn compile(entry: PCSTR, target: PCSTR) -> Result<ID3DBlob> {
    let src = include_str!("shader.hlsl");
    let (mut o, mut e) = (None, None);
    let r = unsafe { D3DCompile(src.as_ptr() as _, src.len(), s!("shader"), None, None, entry, target, D3DCOMPILE_OPTIMIZATION_LEVEL3, 0, &mut o, Some(&mut e)) };
    if let Err(x) = r {
        let m = e.map(|b| String::from_utf8_lossy(sv(&b)).into_owned()).unwrap_or_default();
        return Err(windows::core::Error::new(x.code(), format!("shader: {m}")));
    }
    Ok(o.unwrap())
}
unsafe fn tex(dev: &ID3D11Device, w: i32, h: i32, f: DXGI_FORMAT) -> Result<Tex> {
    let d = D3D11_TEXTURE2D_DESC {
        Width: w as u32, Height: h as u32, MipLevels: 1, ArraySize: 1, Format: f, SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
        Usage: D3D11_USAGE_DEFAULT, BindFlags: (D3D11_BIND_RENDER_TARGET.0 | D3D11_BIND_SHADER_RESOURCE.0) as u32, ..Default::default()
    };
    let (mut t, mut r, mut s) = (None, None, None);
    dev.CreateTexture2D(&d, None, Some(&mut t))?; let t: ID3D11Texture2D = t.unwrap();
    dev.CreateRenderTargetView(&t, None, Some(&mut r))?; dev.CreateShaderResourceView(&t, None, Some(&mut s))?;
    Ok(Tex { rtv: r.unwrap(), srv: s.unwrap(), tex: t })
}
unsafe fn buffer(dev: &ID3D11Device, size: usize, bind: D3D11_BIND_FLAG, dynamic: bool) -> Result<ID3D11Buffer> {
    let d = D3D11_BUFFER_DESC {
        ByteWidth: size as u32, Usage: if dynamic { D3D11_USAGE_DYNAMIC } else { D3D11_USAGE_DEFAULT }, BindFlags: bind.0 as u32,
        CPUAccessFlags: if dynamic { D3D11_CPU_ACCESS_WRITE.0 as u32 } else { 0 }, ..Default::default()
    };
    let mut b = None; dev.CreateBuffer(&d, None, Some(&mut b))?; Ok(b.unwrap())
}
unsafe fn blend(dev: &ID3D11Device, on: bool, op: D3D11_BLEND_OP, dst: D3D11_BLEND) -> Result<ID3D11BlendState> {
    let mut d = D3D11_BLEND_DESC::default();
    d.RenderTarget[0] = D3D11_RENDER_TARGET_BLEND_DESC {
        BlendEnable: on.into(), SrcBlend: D3D11_BLEND_ONE, DestBlend: dst, BlendOp: op, SrcBlendAlpha: D3D11_BLEND_ONE, DestBlendAlpha: dst, BlendOpAlpha: op,
        RenderTargetWriteMask: D3D11_COLOR_WRITE_ENABLE_ALL.0 as u8,
    };
    let mut b = None; dev.CreateBlendState(&d, Some(&mut b))?; Ok(b.unwrap())
}

/// Mực đã dựng sẵn của một trang, cất đi khi trang đó không phải trang đang viết.
struct Sheet { segb: ID3D11Buffer, seg_cap: usize, seg_len: usize, tiles: HashMap<(i32, i32), Tile>, key: (f32, f32), used: u64 }

impl Gpu {
    /// Chuyển sang mực của trang `uid`. Giữ sẵn vài trang quanh đó để cuộn qua lại không phải vẽ lại.
    pub unsafe fn select(&mut self, uid: u32) -> Result<()> {
        if uid == self.sheet { return Ok(()); }
        let new = match self.sheets.remove(&uid) { Some(s) => s, None => { let cap = 1 << 13; Sheet { segb: buffer(&self.dev, cap * 32, D3D11_BIND_VERTEX_BUFFER, false)?, seg_cap: cap, seg_len: 0, tiles: HashMap::new(), key: (0.0, 0.0), used: 0 } } };
        let old = Sheet { segb: std::mem::replace(&mut self.segb, new.segb), seg_cap: std::mem::replace(&mut self.seg_cap, new.seg_cap), seg_len: std::mem::replace(&mut self.seg_len, new.seg_len), tiles: std::mem::replace(&mut self.tiles, new.tiles), key: std::mem::replace(&mut self.tile_key, new.key), used: self.frame };
        self.sheets.insert(self.sheet, old); self.sheet = uid;
        while self.sheets.len() > 3 { let k = *self.sheets.iter().min_by_key(|(_, s)| s.used).unwrap().0; self.forget(k); }
        Ok(())
    }
    pub fn forget(&mut self, uid: u32) { if uid == self.sheet { self.seg_len = 0; self.drop_tiles(); } else if let Some(s) = self.sheets.remove(&uid) { for (_, t) in s.tiles { if self.pool.len() < 6 { self.pool.push(t.t); } } } }
    pub fn forget_all(&mut self) { self.sheets.clear(); self.seg_len = 0; self.drop_tiles(); }
    pub unsafe fn new(hwnd: HWND, w: i32, h: i32) -> Result<Gpu> {
        let (mut dev, mut ctx) = (None, None);
        let mut last = Ok(());
        for t in [D3D_DRIVER_TYPE_HARDWARE, D3D_DRIVER_TYPE_WARP] {
            last = D3D11CreateDevice(None, t, HMODULE::default(), D3D11_CREATE_DEVICE_BGRA_SUPPORT | D3D11_CREATE_DEVICE_SINGLETHREADED,
                Some(&[D3D_FEATURE_LEVEL_11_0, D3D_FEATURE_LEVEL_10_1, D3D_FEATURE_LEVEL_10_0]), D3D11_SDK_VERSION, Some(&mut dev), None, Some(&mut ctx));
            if last.is_ok() { break; }
        }
        last?;
        let (dev, ctx): (ID3D11Device, ID3D11DeviceContext) = (dev.unwrap(), ctx.unwrap());
        let dx: IDXGIDevice1 = dev.cast()?;
        let adapter = dx.GetAdapter()?;
        let fac: IDXGIFactory2 = adapter.GetParent()?;
        let mut sd = DXGI_SWAP_CHAIN_DESC1 {
            Width: w as u32, Height: h as u32, Format: DXGI_FORMAT_B8G8R8A8_UNORM, SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
            BufferUsage: DXGI_USAGE_RENDER_TARGET_OUTPUT, BufferCount: 2, SwapEffect: DXGI_SWAP_EFFECT_FLIP_DISCARD, Scaling: DXGI_SCALING_NONE,
            AlphaMode: DXGI_ALPHA_MODE_IGNORE, Flags: DXGI_SWAP_CHAIN_FLAG_FRAME_LATENCY_WAITABLE_OBJECT.0 as u32, ..Default::default()
        };
        let mut wait = HANDLE::default();
        let swap = match fac.CreateSwapChainForHwnd(&dev, hwnd, &sd, None, None) {
            Ok(s) => {
                if let Ok(s2) = s.cast::<IDXGISwapChain2>() { let _ = s2.SetMaximumFrameLatency(1); wait = s2.GetFrameLatencyWaitableObject(); }
                s
            }
            Err(_) => { sd.Flags = 0; let _ = dx.SetMaximumFrameLatency(1); fac.CreateSwapChainForHwnd(&dev, hwnd, &sd, None, None)? }
        };
        let _ = fac.MakeWindowAssociation(hwnd, DXGI_MWA_NO_ALT_ENTER);
        let (vb, qb) = (compile(s!("vs_seg"), s!("vs_4_0"))?, compile(s!("vs_quad"), s!("vs_4_0"))?);
        let (mut vs_seg, mut vs_quad, mut layout) = (None, None, None);
        dev.CreateVertexShader(sv(&vb), None, Some(&mut vs_seg))?; dev.CreateVertexShader(sv(&qb), None, Some(&mut vs_quad))?;
        let el = |n: PCSTR, o: u32| D3D11_INPUT_ELEMENT_DESC { SemanticName: n, SemanticIndex: 0, Format: DXGI_FORMAT_R32G32_FLOAT, InputSlot: 0, AlignedByteOffset: o, InputSlotClass: D3D11_INPUT_PER_INSTANCE_DATA, InstanceDataStepRate: 1 };
        dev.CreateInputLayout(&[el(s!("A"), 0), el(s!("B"), 8), el(s!("R"), 16), el(s!("D"), 24)], sv(&vb), Some(&mut layout))?;
        let ps = |e: PCSTR| -> Result<ID3D11PixelShader> { let b = compile(e, s!("ps_4_0"))?; let mut p = None; dev.CreatePixelShader(sv(&b), None, Some(&mut p))?; Ok(p.unwrap()) };
        let ps_img = ps(s!("ps_img"))?; let (ps_seg, ps_board, ps_ink, ps_copy) = (ps(s!("ps_seg"))?, ps(s!("ps_board"))?, ps(s!("ps_ink"))?, ps(s!("ps_copy"))?);
        let mut rast = None;
        dev.CreateRasterizerState(&D3D11_RASTERIZER_DESC { FillMode: D3D11_FILL_SOLID, CullMode: D3D11_CULL_NONE, DepthClipEnable: true.into(), ScissorEnable: true.into(), ..Default::default() }, Some(&mut rast))?;
        let mut samp = None;
        dev.CreateSamplerState(&D3D11_SAMPLER_DESC { Filter: D3D11_FILTER_MIN_MAG_MIP_LINEAR, AddressU: D3D11_TEXTURE_ADDRESS_WRAP, AddressV: D3D11_TEXTURE_ADDRESS_WRAP, AddressW: D3D11_TEXTURE_ADDRESS_WRAP, MaxLOD: f32::MAX, ComparisonFunc: D3D11_COMPARISON_NEVER, ..Default::default() }, Some(&mut samp))?;
        let (g0, g1) = (bangphan::grain(512, 1.1), bangphan::grain(512, 0.15));
        let gd: Vec<u8> = g0.iter().zip(&g1).flat_map(|(a, b)| [*a, *b]).collect();
        let td = D3D11_TEXTURE2D_DESC { Width: 512, Height: 512, MipLevels: 1, ArraySize: 1, Format: DXGI_FORMAT_R8G8_UNORM, SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 }, Usage: D3D11_USAGE_IMMUTABLE, BindFlags: D3D11_BIND_SHADER_RESOURCE.0 as u32, ..Default::default() };
        let (mut gt, mut gs) = (None, None);
        dev.CreateTexture2D(&td, Some(&D3D11_SUBRESOURCE_DATA { pSysMem: gd.as_ptr() as _, SysMemPitch: 1024, SysMemSlicePitch: 0 }), Some(&mut gt))?;
        let gt: ID3D11Texture2D = gt.unwrap(); dev.CreateShaderResourceView(&gt, None, Some(&mut gs))?;
        let f2: ID2D1Factory1 = D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)?;
        let d2 = f2.CreateDevice(&dx)?.CreateDeviceContext(D2D1_DEVICE_CONTEXT_OPTIONS_NONE)?;
        d2.SetTextAntialiasMode(D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE);
        let seg_cap = 1 << 16;
        let mut g = Gpu {
            bmax: blend(&dev, true, D3D11_BLEND_OP_MAX, D3D11_BLEND_ONE)?, bover: blend(&dev, true, D3D11_BLEND_OP_ADD, D3D11_BLEND_INV_SRC_ALPHA)?, bnone: blend(&dev, false, D3D11_BLEND_OP_ADD, D3D11_BLEND_ZERO)?,
            cb: buffer(&dev, std::mem::size_of::<Cb>(), D3D11_BIND_CONSTANT_BUFFER, true)?, dynb: buffer(&dev, DYN * 32, D3D11_BIND_VERTEX_BUFFER, true)?,
            segb: buffer(&dev, seg_cap * 32, D3D11_BIND_VERTEX_BUFFER, false)?, seg_cap, seg_len: 0, tile_mask: tex(&dev, TILE, TILE, DXGI_FORMAT_R8G8_UNORM)?,
            dev, ctx, swap, wait, adapter, back: None, w, h, vs_seg: vs_seg.unwrap(), vs_quad: vs_quad.unwrap(), ps_seg, ps_board, ps_ink, ps_copy, ps_img, layout: layout.unwrap(),
            rast: rast.unwrap(), grain: gs.unwrap(), samp: samp.unwrap(), wet: None, tail: None, wet_drawn: 0, wet_view: None,
            sheets: HashMap::new(), sheet: u32::MAX, tiles: HashMap::new(), pool: vec![], tile_key: (0.0, 0.0), frame: 0, d2, toan: Default::default(), dw: DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)?, missed: Default::default(), wic: CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER)?, imgs: HashMap::new(),
        };
        g.size_targets()?;
        Ok(g)
    }
    unsafe fn size_targets(&mut self) -> Result<()> {
        let b: ID3D11Texture2D = self.swap.GetBuffer(0)?;
        let mut r = None; self.dev.CreateRenderTargetView(&b, None, Some(&mut r))?; self.back = r;
        self.wet = Some(tex(&self.dev, self.w, self.h, DXGI_FORMAT_R8G8_UNORM)?); self.tail = Some(tex(&self.dev, self.w, self.h, DXGI_FORMAT_R8G8_UNORM)?);
        self.wet_view = None; Ok(())
    }
    pub unsafe fn resize(&mut self, w: i32, h: i32) -> Result<()> {
        if w == self.w && h == self.h { return Ok(()); }
        self.ctx.ClearState(); self.back = None; self.wet = None; self.tail = None; self.ctx.Flush();
        let f = if self.wait.is_invalid() { DXGI_SWAP_CHAIN_FLAG(0) } else { DXGI_SWAP_CHAIN_FLAG_FRAME_LATENCY_WAITABLE_OBJECT };
        self.swap.ResizeBuffers(0, w as u32, h as u32, DXGI_FORMAT_UNKNOWN, f)?;
        self.w = w; self.h = h; self.size_targets()
    }
    pub unsafe fn info(&self) -> (String, u64) {
        let n = self.adapter.GetDesc().map(|d| String::from_utf16_lossy(d.Description.split(|c| *c == 0).next().unwrap_or(&[]))).unwrap_or_default();
        let mut m = DXGI_QUERY_VIDEO_MEMORY_INFO::default();
        if let Ok(a) = self.adapter.cast::<IDXGIAdapter3>() { let _ = a.QueryVideoMemoryInfo(0, DXGI_MEMORY_SEGMENT_GROUP_LOCAL, &mut m); }
        (n, m.CurrentUsage)
    }

    // ---- dữ liệu nét ----
    pub unsafe fn sync_segs(&mut self, segs: &[Seg]) -> Result<()> {
        if segs.len() < self.seg_len { self.seg_len = 0; }
        if segs.len() > self.seg_cap { self.seg_cap = (segs.len() * 3 / 2).next_power_of_two(); self.segb = buffer(&self.dev, self.seg_cap * 32, D3D11_BIND_VERTEX_BUFFER, false)?; self.seg_len = 0; }
        if segs.len() > self.seg_len {
            let b = D3D11_BOX { left: self.seg_len as u32 * 32, right: segs.len() as u32 * 32, top: 0, bottom: 1, front: 0, back: 1 };
            self.ctx.UpdateSubresource(&self.segb, 0, Some(&b), segs[self.seg_len..].as_ptr() as _, 0, 0);
            self.seg_len = segs.len();
        }
        Ok(())
    }
    pub unsafe fn reload(&mut self, segs: &[Seg]) -> Result<()> { self.seg_len = 0; self.drop_tiles(); self.sync_segs(segs) }
    pub fn drop_tiles(&mut self) { self.pool.extend(self.tiles.drain().map(|(_, t)| t.t)); }
    pub fn invalidate(&mut self, r: &Rect, zoom: f32) {
        for (k, t) in self.tiles.iter_mut() { if tile_rect(*k, zoom).hits(r) { t.valid = false; } }
    }

    // ---- vẽ ----
    unsafe fn cbuf(&self, c: Cb) {
        let mut m = D3D11_MAPPED_SUBRESOURCE::default();
        if self.ctx.Map(&self.cb, 0, D3D11_MAP_WRITE_DISCARD, 0, Some(&mut m)).is_ok() { *(m.pData as *mut Cb) = c; self.ctx.Unmap(&self.cb, 0); }
    }
    unsafe fn begin(&self) {
        let c = &self.ctx;
        c.RSSetState(&self.rast); c.IASetPrimitiveTopology(D3D_PRIMITIVE_TOPOLOGY_TRIANGLESTRIP);
        c.VSSetConstantBuffers(0, Some(&[Some(self.cb.clone())])); c.PSSetConstantBuffers(0, Some(&[Some(self.cb.clone())]));
        c.PSSetSamplers(0, Some(&[Some(self.samp.clone())]));
    }
    unsafe fn to(&self, r: &ID3D11RenderTargetView, w: i32, h: i32) {
        self.ctx.PSSetShaderResources(0, Some(&[None, None, None]));
        self.ctx.OMSetRenderTargets(Some(&[Some(r.clone())]), None);
        self.ctx.RSSetViewports(Some(&[D3D11_VIEWPORT { Width: w as f32, Height: h as f32, MaxDepth: 1.0, ..Default::default() }]));
        self.ctx.RSSetScissorRects(Some(&[RECT { left: 0, top: 0, right: w, bottom: h }]));
    }
    unsafe fn segs(&self, buf: &ID3D11Buffer, first: u32, n: u32) {
        let c = &self.ctx;
        c.IASetInputLayout(&self.layout); c.IASetVertexBuffers(0, 1, Some(&Some(buf.clone())), Some(&32), Some(&0));
        c.VSSetShader(&self.vs_seg, None); c.PSSetShader(&self.ps_seg, None); c.OMSetBlendState(&self.bmax, None, u32::MAX);
        c.DrawInstanced(4, n, 0, first);
    }
    unsafe fn dyn_segs(&self, v: &[Seg]) {
        for ch in v.chunks(DYN) {
            let mut m = D3D11_MAPPED_SUBRESOURCE::default();
            if self.ctx.Map(&self.dynb, 0, D3D11_MAP_WRITE_DISCARD, 0, Some(&mut m)).is_err() { return; }
            std::ptr::copy_nonoverlapping(ch.as_ptr(), m.pData as *mut Seg, ch.len()); self.ctx.Unmap(&self.dynb, 0);
            self.segs(&self.dynb, 0, ch.len() as u32);
        }
    }
    unsafe fn quad(&self, ps: &ID3D11PixelShader, b: &ID3D11BlendState, srv: &[Option<ID3D11ShaderResourceView>]) {
        let c = &self.ctx;
        c.IASetInputLayout(None); c.VSSetShader(&self.vs_quad, None); c.PSSetShader(ps, None); c.OMSetBlendState(b, None, u32::MAX);
        if !srv.is_empty() { c.PSSetShaderResources(0, Some(srv)); }
        c.Draw(4, 0);
    }
    fn cb0(&self, o: [f32; 2], v: &View, w: i32, h: i32) -> Cb {
        Cb { origin: o, zoom: v.zoom, kind: 0.0, target: [w as f32, h as f32], page: [PAGE_W, v.page_h], color: [0.0; 4], rect: [0.0, 0.0, w as f32, h as f32], face: { let f = face(); [unit(f.board), unit(f.grid), unit(f.edge), unit(f.out)] } }
    }
    /// Chồng một nhóm nét cùng màu, không đè nhau, lên một ô đã có.
    unsafe fn ink_tile(&self, k: (i32, i32), t: &Tex, b: &Board, ids: &[u32], v: &View) {
        let o = [(k.0 * TILE) as f32, (k.1 * TILE) as f32];
        let im = b.strokes[ids[0] as usize].img;
        if im != NONE { self.image(&t.rtv, TILE, TILE, im, &b.strokes[ids[0] as usize].bbox, &View { ox: o[0], oy: o[1], ..*v }, 0.0); return; }
        let mut c = self.cb0(o, v, TILE, TILE); let mut bb = Rect::EMPTY;
        for &i in ids { let q = b.strokes[i as usize].bbox; bb = Rect { x0: bb.x0.min(q.x0), y0: bb.y0.min(q.y0), x1: bb.x1.max(q.x1), y1: bb.y1.max(q.y1) }; }
        let r = |x: f32, o: f32| (x * v.zoom - o).clamp(0.0, TILE as f32);
        c.rect = [r(bb.x0, o[0]).floor(), r(bb.y0, o[1]).floor(), r(bb.x1, o[0]).ceil(), r(bb.y1, o[1]).ceil()];
        let s0 = &b.strokes[ids[0] as usize]; c.color = rgba(s0.color); c.kind = s0.kind as f32;
        self.cbuf(c);
        self.to(&self.tile_mask.rtv, TILE, TILE);
        self.ctx.ClearRenderTargetView(&self.tile_mask.rtv, &[0.0; 4]);
        for &i in ids { let s = &b.strokes[i as usize]; self.segs(&self.segb, s.first, s.count); }
        self.to(&t.rtv, TILE, TILE);
        self.quad(&self.ps_ink, &self.bover, &[Some(self.tile_mask.srv.clone()), None, Some(self.grain.clone())]);
    }
    unsafe fn image(&self, to: &ID3D11RenderTargetView, w: i32, h: i32, im: u32, r: &Rect, v: &View, a: f32) {
        let t = match self.imgs.get(&im) { Some(t) => t, None => { self.missed.set(true); let Some(t) = self.imgs.get(&(im | SMALL)) else { return }; t } }; t.used.set(self.frame);
        let mut c = self.cb0([v.ox, v.oy], v, w, h); c.rect = [r.x0 * v.zoom - v.ox, r.y0 * v.zoom - v.oy, r.x1 * v.zoom - v.ox, r.y1 * v.zoom - v.oy];
        // ảnh đang xoay: khung vẽ nới ra cho đủ, điểm ảnh lấy theo góc
        let q = c.rect; let (w2, h2) = ((q[2] - q[0]) / 2.0, (q[3] - q[1]) / 2.0); c.color = [w2, h2, a.cos(), a.sin()]; if a != 0.0 { let (o, k) = ([(q[0] + q[2]) / 2.0, (q[1] + q[3]) / 2.0], bangphan::anh::khung(w2, h2, a)); c.rect = [o[0] - k.0, o[1] - k.1, o[0] + k.0, o[1] + k.1]; } self.cbuf(c);
        self.to(to, w, h); self.quad(&self.ps_img, &self.bover, &[Some(t.srv.clone())]);
    }
    // ---- ảnh ----
    pub fn drop_images(&mut self) { self.imgs.clear(); }
    pub fn drop_image(&mut self, id: u32) { self.imgs.remove(&id); }
    /// Ảnh đã có trên card chưa, rộng bao nhiêu điểm. Gọi hàm này cũng là báo ảnh còn đang dùng.
    pub fn has_image(&self, id: u32) -> Option<u32> { self.imgs.get(&id).map(|t| { t.used.set(self.frame); t.w }) }
    /// Giải mã ảnh, đưa lên card. Trả về kích thước điểm ảnh.
    pub unsafe fn load_image(&mut self, id: u32, data: &[u8]) -> Result<(u32, u32)> { let (w, h, px) = decode(&self.wic, data, 4096)?; self.put_pixels(id, w, h, &px)?; Ok((w, h)) }
    /// Đưa điểm ảnh BGRA lên card, rồi dựng lại những ô đang thiếu ảnh.
    pub unsafe fn put_pixels(&mut self, id: u32, w: u32, h: u32, px: &[u8]) -> Result<()> {
        let d = D3D11_TEXTURE2D_DESC { Width: w, Height: h, MipLevels: 0, ArraySize: 1, Format: DXGI_FORMAT_B8G8R8A8_UNORM, SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 }, Usage: D3D11_USAGE_DEFAULT, BindFlags: (D3D11_BIND_RENDER_TARGET.0 | D3D11_BIND_SHADER_RESOURCE.0) as u32, MiscFlags: D3D11_RESOURCE_MISC_GENERATE_MIPS.0 as u32, ..Default::default() };
        let (mut t, mut s) = (None, None); self.dev.CreateTexture2D(&d, None, Some(&mut t))?; let t: ID3D11Texture2D = t.unwrap();
        self.ctx.UpdateSubresource(&t, 0, None, px.as_ptr() as _, w * 4, 0); self.dev.CreateShaderResourceView(&t, None, Some(&mut s))?; let s = s.unwrap(); self.ctx.GenerateMips(&s);
        self.imgs.insert(id, Img { srv: s, w, bytes: w as usize * h as usize * 16 / 3, used: std::cell::Cell::new(self.frame) });
        // bỏ bớt ảnh lâu không dùng, giữ bộ nhớ card có trần
        let mut sum: usize = self.imgs.values().map(|i| i.bytes).sum(); while sum > IMG_CAP { let Some((&k, i)) = self.imgs.iter().filter(|(k, i)| **k != id && i.used.get() + 2 < self.frame).min_by_key(|(_, i)| i.used.get()) else { break }; sum -= i.bytes; self.imgs.remove(&k); }
        for t in self.tiles.values_mut().chain(self.sheets.values_mut().flat_map(|s| s.tiles.values_mut())) { if t.miss { t.valid = false; } } Ok(())
    }
    /// Điểm ảnh của một ảnh trong bài, và nén điểm ảnh thành PNG hoặc JPEG.
    pub unsafe fn giai(&self, data: &[u8]) -> Result<(u32, u32, Vec<u8>)> { decode(&self.wic, data, 4096) }
    pub unsafe fn goi(&self, w: u32, h: u32, px: &[u8], png: bool) -> Result<Vec<u8>> { pack(&self.wic, w, h, px, png) }
    /// Nén lại thành PNG, dùng cho ảnh chụp từ bộ nhớ tạm.
    pub unsafe fn to_png(&self, data: &[u8]) -> Result<Vec<u8>> { encode(&self.wic, &source(&self.wic, data, 4096)?, true) }
    /// Hình trong đề: nét đen nền trắng thì thành phấn trên bảng, ảnh chụp thì giữ nguyên. Trả về (dữ liệu, rộng, cao).
    pub unsafe fn figure(&self, data: Vec<u8>) -> Result<(Vec<u8>, u32, u32)> { let (w, h, mut px) = decode(&self.wic, &data, 4096)?; if !bangphan::mopdf::chalk(&mut px) { return Ok((data, w, h)); } for p in px.chunks_exact_mut(4) { let a = p[3] as u32; if a > 0 && a < 255 { for c in &mut p[..3] { *c = (*c as u32 * 255 / a).min(255) as u8; } } } Ok((pack(&self.wic, w, h, &px, true)?, w, h)) }
    /// Cả trang thành ảnh PNG rộng 2500 điểm, đúng nét phấn như trên màn hình.
    pub unsafe fn page_png(&mut self, b: &Board, page_h: f32) -> Result<Vec<u8>> {
        let (w, h) = (PAGE_W as i32, (page_h as i32).min(30_000)); let v = View { ox: 0.0, oy: 0.0, zoom: 1.0, page_h }; self.drop_tiles(); self.sync_segs(&b.segs)?; self.begin(); let mut o = vec![0u8; w as usize * h as usize * 4]; let mut ids = vec![];
        let d = D3D11_TEXTURE2D_DESC { Width: TILE as u32, Height: TILE as u32, MipLevels: 1, ArraySize: 1, Format: DXGI_FORMAT_B8G8R8A8_UNORM, SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 }, Usage: D3D11_USAGE_STAGING, CPUAccessFlags: D3D11_CPU_ACCESS_READ.0 as u32, ..Default::default() }; let mut s = None; self.dev.CreateTexture2D(&d, None, Some(&mut s))?; let s: ID3D11Texture2D = s.unwrap();
        for y in 0..=(h - 1) / TILE { for x in 0..=(w - 1) / TILE {
            self.render_tile((x, y), b, &v, &mut ids)?; let Some(t) = self.tiles.remove(&(x, y)) else { continue }; self.ctx.CopyResource(&s, &t.t.tex); self.pool.push(t.t); let mut m = D3D11_MAPPED_SUBRESOURCE::default(); self.ctx.Map(&s, 0, D3D11_MAP_READ, 0, Some(&mut m))?; let n = (w - x * TILE).min(TILE) as usize * 4;
            for r in 0..(h - y * TILE).min(TILE) { let a = ((y * TILE + r) as usize * w as usize + (x * TILE) as usize) * 4; std::ptr::copy_nonoverlapping((m.pData as *const u8).add(r as usize * m.RowPitch as usize), o.as_mut_ptr().add(a), n); } self.ctx.Unmap(&s, 0);
        } }
        for p in o.chunks_exact_mut(4) { p[3] = 255; } pack(&self.wic, w as u32, h as u32, &o, true)
    }
    /// Ảnh thu nhỏ của một trang, rộng `w` điểm.
    pub unsafe fn thumb(&mut self, b: &Board, w: f32, h: f32, old: Option<Tex>) -> Result<Tex> {
        self.begin(); let t = match old { Some(t) => t, None => tex(&self.dev, TILE, TILE, DXGI_FORMAT_B8G8R8A8_UNORM)? };
        let v = View { ox: 0.0, oy: 0.0, zoom: w / PAGE_W, page_h: 1e6 }; let r = Rect { x0: 0.0, y0: 0.0, x1: PAGE_W, y1: h / v.zoom };
        self.cbuf(self.cb0([0.0; 2], &v, TILE, TILE)); self.to(&t.rtv, TILE, TILE); self.quad(&self.ps_board, &self.bnone, &[]);
        let mut ids = vec![]; b.query(&r, &mut ids); b.xep(&mut ids); let mut g: Vec<((u8, u8), Vec<Seg>)> = vec![];
        for i in ids { let s = &b.strokes[i as usize]; if s.img != NONE { self.image(&t.rtv, TILE, TILE, s.img, &s.bbox, &v, 0.0); continue; }
            let q = &b.segs[s.first as usize..(s.first + s.count) as usize]; let k = (s.color, s.kind); let o = match g.iter().position(|x| x.0 == k) { Some(i) => i, None => { g.push((k, vec![])); g.len() - 1 } };
            // ảnh chỉ rộng hơn trăm điểm: gộp các đoạn nối nhau cho nhẹ, trang dày nét không làm khựng tay viết
            let o = &mut g[o].1; let mut i = 0; while i < q.len() { let mut j = i; while j + 1 < q.len() && j - i < 3 && q[j + 1].a == q[j].b { j += 1; } o.push(Seg { a: q[i].a, b: q[j].b, r: [q[i].r[0], q[j].r[1]], d: [q[i].d[0], q[j].d[1]] }); i = j + 1; } }
        for ((color, kind), q) in g {
            let mut c = self.cb0([0.0; 2], &v, TILE, TILE); c.color = rgba(color); c.kind = kind.max(2) as f32; self.cbuf(c);
            self.to(&self.tile_mask.rtv, TILE, TILE); self.ctx.ClearRenderTargetView(&self.tile_mask.rtv, &[0.0; 4]); self.dyn_segs(&q);
            self.to(&t.rtv, TILE, TILE); self.quad(&self.ps_ink, &self.bover, &[Some(self.tile_mask.srv.clone()), None, Some(self.grain.clone())]);
        }
        Ok(t)
    }
    /// Vẽ dụng cụ, khung chọn, laser thẳng lên khung hình sắp hiện.
    pub unsafe fn overlay(&self, f: impl FnOnce(&Paint)) -> Result<()> {
        let sf: IDXGISurface = self.swap.GetBuffer(0)?; self.ctx.OMSetRenderTargets(None, None);
        let p = D2D1_BITMAP_PROPERTIES1 { pixelFormat: D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_B8G8R8A8_UNORM, alphaMode: D2D1_ALPHA_MODE_IGNORE }, dpiX: 96.0, dpiY: 96.0, bitmapOptions: D2D1_BITMAP_OPTIONS_TARGET | D2D1_BITMAP_OPTIONS_CANNOT_DRAW, ..Default::default() };
        let b = self.d2.CreateBitmapFromDxgiSurface(&sf, Some(&p))?; self.d2.SetTarget(&b); self.d2.BeginDraw(); f(&Paint(&self.d2)); let r = self.d2.EndDraw(None, None); self.d2.SetTarget(None); r
    }
    /// Nét vừa viết xong: chỉ chồng lên các ô nó chạm, không vẽ lại nét cũ.
    pub unsafe fn commit(&mut self, b: &Board, id: u32, v: &View) -> Result<()> {
        self.sync_segs(&b.segs)?; self.begin();
        let bb = b.strokes[id as usize].bbox;
        // nét nhạt cắt nét cùng bút: dựng lại ô để chỗ cắt không đậm lên
        let s = &b.strokes[id as usize]; let mut o = vec![]; if muc(s.color) > 0 { b.query(&bb, &mut o); } let cat = o.iter().any(|&j| { let q = &b.strokes[j as usize]; j != id && q.color == s.color && q.kind == s.kind && q.img == NONE });
        let ks: Vec<_> = self.tiles.iter().filter(|(k, t)| t.valid && tile_rect(**k, v.zoom).hits(&bb)).map(|(k, _)| *k).collect();
        for k in ks { if cat { self.render_tile(k, b, v, &mut o)?; } else { self.ink_tile(k, &self.tiles[&k].t, b, &[id], v); } }
        Ok(())
    }
    unsafe fn render_tile(&mut self, k: (i32, i32), b: &Board, v: &View, ids: &mut Vec<u32>) -> Result<()> {
        let mut t = match self.tiles.remove(&k) { Some(t) => t, None => Tile { t: match self.pool.pop() { Some(t) => t, None => tex(&self.dev, TILE, TILE, DXGI_FORMAT_B8G8R8A8_UNORM)? }, used: 0, valid: false, miss: false } }; self.missed.set(false);
        self.cbuf(self.cb0([(k.0 * TILE) as f32, (k.1 * TILE) as f32], v, TILE, TILE));
        self.to(&t.t.rtv, TILE, TILE); self.quad(&self.ps_board, &self.bnone, &[]);
        b.query(&tile_rect(k, v.zoom), ids); b.xep(ids);
        for l in bangphan::layers(b, ids, 2.0 / v.zoom) { self.ink_tile(k, &t.t, b, &l, v); }
        t.miss = self.missed.get(); t.valid = true; t.used = self.frame; self.tiles.insert(k, t); Ok(())
    }
    /// Dựng các ô mực đang thấy của trang đang chọn, có trần thời gian để không lỡ nhịp màn hình.
    unsafe fn ready(&mut self, b: &Board, v: &View, prefetch: bool) -> Result<(bool, [i32; 4])> {
        self.begin(); self.sync_segs(&b.segs)?;
        if self.tile_key.0 != v.zoom { self.drop_tiles(); }
        // trang dài thêm: chỉ dựng lại các ô quanh mép dưới
        else if self.tile_key.1 != v.page_h { let y = (self.tile_key.1.min(v.page_h) * v.zoom) as i32; for (k, t) in self.tiles.iter_mut() { if (k.1 + 1) * TILE >= y { t.valid = false; } } }
        self.tile_key = (v.zoom, v.page_h);
        let (tx0, tx1) = ((v.ox.max(0.0) as i32).div_euclid(TILE), ((v.ox + self.w as f32).min(PAGE_W * v.zoom) as i32 - 1).div_euclid(TILE));
        let (ty0, ty1) = ((v.oy.max(0.0) as i32).div_euclid(TILE), ((v.oy + self.h as f32).min(v.page_h * v.zoom) as i32 - 1).div_euclid(TILE));
        let last = ((v.page_h * v.zoom) as i32 - 1).div_euclid(TILE);
        let t0 = std::time::Instant::now(); let mut ids = vec![]; let mut more = false; let mut done = 0;
        for y in ty0..=ty1 { for x in tx0..=tx1 {
            if self.tiles.get(&(x, y)).map_or(true, |t| !t.valid) {
                if done > 0 && t0.elapsed().as_secs_f32() > 0.0035 { more = true; continue; }
                self.render_tile((x, y), b, v, &mut ids)?; done += 1;
            }
            if let Some(t) = self.tiles.get_mut(&(x, y)) { t.used = self.frame; }
        } }
        if done == 0 && prefetch { 'p: for y in [ty1 + 1, ty0 - 1] { if y < 0 || y > last { continue; } for x in tx0..=tx1 {
            if self.tiles.get(&(x, y)).map_or(true, |t| !t.valid) { self.render_tile((x, y), b, v, &mut ids)?; more = true; break 'p; }
        } } }
        // giữ bộ nhớ có trần: bỏ các ô lâu không dùng
        let cap = (((tx1 - tx0 + 1) * (ty1 - ty0 + 4)) as usize).max(12);
        while self.tiles.len() > cap {
            let Some((&k, _)) = self.tiles.iter().min_by_key(|(_, t)| t.used) else { break };
            if let Some(t) = self.tiles.remove(&k) { if self.pool.len() < 6 { self.pool.push(t.t); } }
        }

        Ok((more, [tx0, tx1, ty0, ty1]))
    }
    unsafe fn blit(&self, v: &View, r: [i32; 4]) {
        let (w, h) = (self.w, self.h);
        for y in r[2]..=r[3] { for x in r[0]..=r[1] {
            let mut c = self.cb0([v.ox, v.oy], v, w, h); let (px, py) = ((x * TILE) as f32 - v.ox, (y * TILE) as f32 - v.oy);
            // cắt đúng mép trang để không đè lên trang bên cạnh
            c.rect = [px, py, px + TILE as f32, py + TILE as f32]; self.cbuf(c);
            let (y0, y1) = ((-v.oy).max(0.0) as i32, ((v.page_h * v.zoom - v.oy).ceil().max(0.0) as i32).min(h)); self.ctx.RSSetScissorRects(Some(&[RECT { left: 0, top: y0, right: w, bottom: y1 }]));
            match self.tiles.get(&(x, y)) { Some(t) => self.quad(&self.ps_copy, &self.bnone, &[Some(t.t.srv.clone())]), None => self.quad(&self.ps_board, &self.bnone, &[]) }
        } }
        self.ctx.RSSetScissorRects(Some(&[RECT { left: 0, top: 0, right: w, bottom: h }]));
    }
    /// Vẽ một khung. Trả về true nếu còn ô chưa dựng xong.
    pub unsafe fn frame(&mut self, b: &Board, v: &View, wet: Option<(&[Seg], Vec<Seg>, u8, u8)>, overs: &[Over], imgs: &[(u32, Rect, View, f32)], panels: &[Quad], samples: &[Over], prefetch: bool, sides: &[(u32, &Board, View)]) -> Result<bool> {
        self.frame += 1; let cur = self.sheet; let mut more = false; let mut parts = vec![];
        let (m, r) = self.ready(b, v, prefetch)?; more |= m;
        for (u, q, sv) in sides { self.select(*u)?; let (m, r) = self.ready(q, sv, false)?; more |= m; parts.push((*u, *sv, r)); } self.select(cur)?; self.begin();
        let back = self.back.clone().unwrap(); let (w, h) = (self.w, self.h); let o = [v.ox, v.oy];
        // nét đang viết: chỉ vẽ thêm đoạn mới vào mặt nạ
        if let Some((segs, _, _, _)) = wet {
            let wt = self.wet.as_ref().unwrap();
            self.cbuf(self.cb0(o, v, w, h)); self.to(&wt.rtv, w, h);
            if self.wet_view != Some(*v) || self.wet_drawn > segs.len() { self.ctx.ClearRenderTargetView(&wt.rtv, &[0.0; 4]); self.wet_drawn = 0; self.wet_view = Some(*v); }
            self.dyn_segs(&segs[self.wet_drawn..]); self.wet_drawn = segs.len();
        } else { self.wet_view = None; }

        self.to(&back, w, h); self.ctx.ClearRenderTargetView(&back, &unit(face().out));
        self.blit(v, r); for (u, sv, r) in parts { self.select(u)?; self.blit(&sv, r); } self.select(cur)?;
        for (i, r, iv, a) in imgs { self.image(&back, w, h, *i, r, iv, *a); }
        for (l, c, k, ov) in overs { let mut bb = Rect::EMPTY; for s in l { bb.add_seg(s); } self.over(l, bb, *c, *k, ov, None); }
        if let Some((segs, tail, color, kind)) = wet { let mut bb = Rect::EMPTY; for s in segs { bb.add_seg(s); } for s in &tail { bb.add_seg(s); } self.over(&tail, bb, color, kind, v, Some(self.wet.as_ref().unwrap().srv.clone())); }
        self.paste(panels, samples, v);
        Ok(more)
    }
    /// Một nhóm nét vẽ đè lên khung hình; `base` là phần mặt nạ đã có sẵn.
    unsafe fn over(&self, list: &[Seg], bb: Rect, color: u8, kind: u8, v: &View, base: Option<ID3D11ShaderResourceView>) {
        let (back, tl) = (self.back.as_ref().unwrap(), self.tail.as_ref().unwrap()); let (w, h) = (self.w, self.h); let mut c = self.cb0([v.ox, v.oy], v, w, h); c.kind = kind as f32;
        c.rect = [(bb.x0 * v.zoom - v.ox).floor().max(0.0), (bb.y0 * v.zoom - v.oy).floor().max(0.0), (bb.x1 * v.zoom - v.ox).ceil().min(w as f32), (bb.y1 * v.zoom - v.oy).ceil().min(h as f32)];
        if c.rect[2] <= c.rect[0] || c.rect[3] <= c.rect[1] { return; }
        c.color = rgba(color); self.cbuf(c);
        self.to(&tl.rtv, w, h); self.ctx.ClearRenderTargetView(&tl.rtv, &[0.0; 4]); self.dyn_segs(list);
        self.to(back, w, h); self.quad(&self.ps_ink, &self.bover, &[Some(tl.srv.clone()), base, Some(self.grain.clone())]);
    }
    /// Dán thanh công cụ và nét mẫu lên trên cùng.
    pub unsafe fn paste(&self, panels: &[Quad], samples: &[Over], v: &View) {
        let back = self.back.as_ref().unwrap(); self.begin(); self.to(back, self.w, self.h);
        for (t, r) in panels { let mut c = self.cb0([v.ox, v.oy], v, self.w, self.h); c.rect = *r; self.cbuf(c); self.quad(&self.ps_copy, &self.bover, &[Some(t.clone())]); }
        for (l, c, k, sv) in samples { let mut bb = Rect::EMPTY; for s in l { bb.add_seg(s); } self.over(l, bb, *c, *k, sv, None); }
    }
    pub unsafe fn present(&self) -> Result<()> { self.swap.Present(1, DXGI_PRESENT(0)).ok() }

    // ---- nút và chữ ----
    pub unsafe fn panel(&self, w: f32, h: f32) -> Result<Panel> {
        let t = tex(&self.dev, w.ceil() as i32, h.ceil() as i32, DXGI_FORMAT_B8G8R8A8_UNORM)?;
        let p = D2D1_BITMAP_PROPERTIES1 { pixelFormat: D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_B8G8R8A8_UNORM, alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED }, dpiX: 96.0, dpiY: 96.0, bitmapOptions: D2D1_BITMAP_OPTIONS_TARGET, ..Default::default() };
        let bmp = self.d2.CreateBitmapFromDxgiSurface(&t.tex.cast::<IDXGISurface>()?, Some(&p))?;
        Ok(Panel { t, bmp, w: w.ceil(), h: h.ceil() })
    }
    pub unsafe fn font(&self, size: f32, center: bool) -> Result<IDWriteTextFormat> {
        let f = self.dw.CreateTextFormat(w!("Segoe UI"), None, DWRITE_FONT_WEIGHT_NORMAL, DWRITE_FONT_STYLE_NORMAL, DWRITE_FONT_STRETCH_NORMAL, size, w!("vi-vn"))?;
        if center { f.SetTextAlignment(DWRITE_TEXT_ALIGNMENT_CENTER)?; f.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER)?; }
        Ok(f)
    }
    /// Chữ trong công thức, có chân, chữ biến thì nghiêng.
    pub unsafe fn font_toan(&self, size: f32, it: bool) -> Result<IDWriteTextFormat> { let co = |t: PCWSTR| { let mut c = None; let (mut i, mut ok) = (0, windows::core::BOOL(0)); self.dw.GetSystemFontCollection(&mut c, false).is_ok() && c.is_some_and(|c| c.FindFamilyName(t, &mut i, &mut ok).is_ok()) && ok.as_bool() };
        // máy thiếu Cambria thì dùng phông khác, không để app dừng
        let ten = self.toan.get().unwrap_or_else(|| { let t = [w!("Cambria"), w!("Times New Roman")].into_iter().find(|t| co(*t)).unwrap_or(w!("Segoe UI")); self.toan.set(Some(t)); t }); self.dw.CreateTextFormat(ten, None, DWRITE_FONT_WEIGHT_NORMAL, if it { DWRITE_FONT_STYLE_ITALIC } else { DWRITE_FONT_STYLE_NORMAL }, DWRITE_FONT_STRETCH_NORMAL, size, w!("vi-vn")) }
    /// Từ mép trên của dòng tới chân chữ.
    pub unsafe fn chan(&self, f: &IDWriteTextFormat) -> Result<f32> { let l = self.dw.CreateTextLayout(&[120], f, 1e5, 100.0)?; let (mut m, mut n) = ([DWRITE_LINE_METRICS::default()], 0); Ok(if l.GetLineMetrics(Some(&mut m), &mut n).is_ok() { m[0].baseline } else { f.GetFontSize() * 0.95 }) }
    /// Bề rộng một dòng chữ, kể cả dấu cách ở cuối.
    pub unsafe fn measure(&self, t: &str, f: &IDWriteTextFormat) -> Result<f32> { let v: Vec<u16> = t.encode_utf16().collect(); let l = self.dw.CreateTextLayout(&v, f, 1e5, 100.0)?; let mut m = DWRITE_TEXT_METRICS::default(); l.GetMetrics(&mut m)?; Ok(m.widthIncludingTrailingWhitespace) }
    pub unsafe fn draw(&self, p: &Panel, f: impl FnOnce(&Paint)) -> Result<()> {
        self.ctx.OMSetRenderTargets(None, None); self.ctx.PSSetShaderResources(0, Some(&[None, None, None]));
        self.d2.SetTarget(&p.bmp); self.d2.BeginDraw(); self.d2.Clear(Some(&D2D1_COLOR_F::default()));
        f(&Paint(&self.d2)); let r = self.d2.EndDraw(None, None); self.d2.SetTarget(None); r
    }
}
/// Bộ giải mã ảnh cho luồng tải riêng.
pub unsafe fn wic() -> Result<IWICImagingFactory> { CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER) }
pub unsafe fn decode(wic: &IWICImagingFactory, data: &[u8], max: u32) -> Result<(u32, u32, Vec<u8>)> {
    let src = source(wic, data, max)?; let (mut w, mut h) = (0, 0); src.GetSize(&mut w, &mut h)?; let mut px = vec![0u8; w as usize * h as usize * 4]; src.CopyPixels(std::ptr::null(), w * 4, &mut px)?; Ok((w, h, px))
}
/// Nén điểm ảnh BGRA thành PNG hoặc JPEG.
pub unsafe fn pack(wic: &IWICImagingFactory, w: u32, h: u32, px: &[u8], png: bool) -> Result<Vec<u8>> { encode(wic, &wic.CreateBitmapFromMemory(w, h, &GUID_WICPixelFormat32bppBGRA, w * 4, px)?.cast()?, png) }
unsafe fn encode(wic: &IWICImagingFactory, src: &IWICBitmapSource, png: bool) -> Result<Vec<u8>> {
    let (mut w, mut h) = (0, 0); src.GetSize(&mut w, &mut h)?; let kind = if png { GUID_ContainerFormatPng } else { GUID_ContainerFormatJpeg };
    let st = windows::Win32::System::Com::StructuredStorage::CreateStreamOnHGlobal(HGLOBAL::default(), true)?; let e = wic.CreateEncoder(&kind, std::ptr::null())?; e.Initialize(&st, WICBitmapEncoderNoCache)?;
    let mut f = None; let mut bag = None; e.CreateNewFrame(&mut f, &mut bag)?; let f = f.unwrap(); f.Initialize(None)?; f.SetSize(w, h)?; let mut pf = if png { GUID_WICPixelFormat32bppBGRA } else { GUID_WICPixelFormat24bppBGR }; f.SetPixelFormat(&mut pf)?; let c = wic.CreateFormatConverter()?; c.Initialize(src, &pf, WICBitmapDitherTypeNone, None, 0.0, WICBitmapPaletteTypeCustom)?; f.WriteSource(&c, std::ptr::null())?; f.Commit()?; e.Commit()?;
    let mut st2 = STATSTG::default(); st.Stat(&mut st2, STATFLAG_NONAME)?; let n = st2.cbSize as usize; st.Seek(0, STREAM_SEEK_SET, None)?;
    let mut o = vec![0u8; n]; let mut got = 0; st.Read(o.as_mut_ptr() as _, n as u32, Some(&mut got)).ok()?; o.truncate(got as usize); Ok(o)
}
/// Ảnh dạng PBGRA, cạnh dài tối đa `max` điểm.
unsafe fn source(wic: &IWICImagingFactory, data: &[u8], max: u32) -> Result<IWICBitmapSource> {
    let st = wic.CreateStream()?; st.InitializeFromMemory(data)?;
    let f = wic.CreateDecoderFromStream(&st, std::ptr::null(), WICDecodeMetadataCacheOnLoad)?.GetFrame(0)?; let c = wic.CreateFormatConverter()?;
    c.Initialize(&f, &GUID_WICPixelFormat32bppPBGRA, WICBitmapDitherTypeNone, None, 0.0, WICBitmapPaletteTypeCustom)?;
    let (mut w, mut h) = (0, 0); c.GetSize(&mut w, &mut h)?; if w == 0 || h == 0 { return Err(E_INVALIDARG.into()); }
    let k = max as f32 / w.max(h) as f32; if k >= 1.0 { return c.cast(); }
    let q = wic.CreateBitmapScaler()?; q.Initialize(&c, ((w as f32 * k) as u32).max(1), ((h as f32 * k) as u32).max(1), WICBitmapInterpolationModeFant)?; q.cast()
}
impl Panel { pub fn at(&self, x: f32, y: f32) -> Quad { (self.t.srv.clone(), [x, y, x + self.w, y + self.h]) } }
pub fn tile_rect(k: (i32, i32), z: f32) -> Rect {
    let t = TILE as f32; Rect { x0: k.0 as f32 * t / z, y0: k.1 as f32 * t / z, x1: (k.0 + 1) as f32 * t / z, y1: (k.1 + 1) as f32 * t / z }
}
pub struct Paint<'a>(&'a ID2D1DeviceContext);
impl Paint<'_> {
    /// Đặt hệ toạ độ xoay quanh một điểm; `None` là trở về bình thường.
    pub unsafe fn turn(&self, t: Option<(f32, f32, f32)>) {
        let m = match t { Some((x, y, a)) => { let (s, c) = a.sin_cos(); windows_numerics::Matrix3x2 { m11: c, m12: s, m21: -s, m22: c, m31: x, m32: y } } None => windows_numerics::Matrix3x2 { m11: 1.0, m12: 0.0, m21: 0.0, m22: 1.0, m31: 0.0, m32: 0.0 } };
        self.0.SetTransform(&m);
    }
    /// Tô kín một hình lồi.
    pub unsafe fn fan(&self, pts: &[[f32; 2]], c: [f32; 4]) {
        let v = |p: [f32; 2]| windows_numerics::Vector2 { x: p[0], y: p[1] };
        let go = || -> Result<()> { let f = self.0.GetFactory()?; let g = f.CreatePathGeometry()?; let s = g.Open()?; s.BeginFigure(v(pts[0]), D2D1_FIGURE_BEGIN_FILLED); for p in &pts[1..] { s.AddLine(v(*p)); } s.EndFigure(D2D1_FIGURE_END_CLOSED); s.Close()?; if let Some(b) = self.br(c) { self.0.FillGeometry(&g, &b, None); } Ok(()) }; let _ = go();
    }
    pub unsafe fn frame(&self, r: [f32; 4], w: f32, c: [f32; 4]) { if let Some(b) = self.br(c) { self.0.DrawRectangle(&rc(r), &b, w, None); } }
    unsafe fn br(&self, c: [f32; 4]) -> Option<ID2D1SolidColorBrush> { self.0.CreateSolidColorBrush(&D2D1_COLOR_F { r: c[0], g: c[1], b: c[2], a: c[3] }, None).ok() }
    pub unsafe fn round(&self, r: [f32; 4], rad: f32, c: [f32; 4]) {
        if let Some(b) = self.br(c) { self.0.FillRoundedRectangle(&D2D1_ROUNDED_RECT { rect: rc(r), radiusX: rad, radiusY: rad }, &b); }
    }
    pub unsafe fn dot(&self, x: f32, y: f32, r: f32, c: [f32; 4]) {
        if let Some(b) = self.br(c) { self.0.FillEllipse(&D2D1_ELLIPSE { point: windows_numerics::Vector2 { x, y }, radiusX: r, radiusY: r }, &b); }
    }
    /// Đường gấp khúc đầu tròn, dùng để vẽ biểu tượng.
    pub unsafe fn poly(&self, pts: &[[f32; 2]], w: f32, c: [f32; 4]) {
        let Some(b) = self.br(c) else { return }; let v = |p: [f32; 2]| windows_numerics::Vector2 { x: p[0], y: p[1] };
        for q in pts.windows(2) { self.0.DrawLine(v(q[0]), v(q[1]), &b, w, None); }
        for q in pts { self.dot(q[0], q[1], w / 2.0, c); }
    }
    pub unsafe fn ring(&self, x: f32, y: f32, r: f32, w: f32, c: [f32; 4]) {
        if let Some(b) = self.br(c) { self.0.DrawEllipse(&D2D1_ELLIPSE { point: windows_numerics::Vector2 { x, y }, radiusX: r, radiusY: r }, &b, w, None); }
    }
    pub unsafe fn text(&self, s: &str, f: &IDWriteTextFormat, r: [f32; 4], c: [f32; 4]) {
        let u: Vec<u16> = s.encode_utf16().collect();
        if let Some(b) = self.br(c) { self.0.DrawText(&u, f, &rc(r), &b, D2D1_DRAW_TEXT_OPTIONS_NONE, DWRITE_MEASURING_MODE_NATURAL); }
    }
}
fn rc(r: [f32; 4]) -> D2D_RECT_F { D2D_RECT_F { left: r[0], top: r[1], right: r[2], bottom: r[3] } }
