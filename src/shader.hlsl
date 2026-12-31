cbuffer C : register(b0) {
  float2 origin; float zoom; float kind;       // origin: góc trên trái của đích, tính theo px của trang
  float2 target; float2 page;                  // kích thước đích (px); khổ trang (đơn vị bảng)
  float4 color;
  float4 rect;                                 // vùng vẽ (px của đích)
  float4 board, lines, edge, outer;            // màu mặt bảng, ô kẻ, lề, ngoài trang
};
Texture2D<float4> t0 : register(t0);
Texture2D<float4> t1 : register(t1);
SamplerState smp : register(s0);

struct SV { float4 pos:SV_Position; nointerpolation float4 ab:A; nointerpolation float4 rd:B; };
SV vs_seg(float2 a:A, float2 b:B, float2 r:R, float2 d:D, uint id:SV_VertexID) {
  SV o; float2 pa=a*zoom-origin, pb=b*zoom-origin; float2 pr=r*zoom;
  float2 u=pb-pa; float l=length(u); u = l>1e-4 ? u/l : float2(1,0); float2 n=float2(-u.y,u.x);
  float m=max(pr.x,pr.y)+1.5;
  float2 p = (id&1) ? pb+u*m : pa-u*m; p += (id&2) ? n*m : -n*m;
  o.pos=float4(p.x/target.x*2-1, 1-p.y/target.y*2, 0, 1);
  o.ab=float4(pa,pb); o.rd=float4(pr,d); return o;
}
// R: độ phủ có khử răng cưa, G: lượng phấn (đậm giữa nét, thưa ở mép)
float2 ps_seg(SV i):SV_Target {
  float2 v=i.ab.zw-i.ab.xy, w=i.pos.xy-i.ab.xy; float l=dot(v,v);
  float t = l>1e-6 ? saturate(dot(w,v)/l) : 0;
  float r=lerp(i.rd.x,i.rd.y,t), d=lerp(i.rd.z,i.rd.w,t), s=length(w-v*t)-r;
  // mép giữ đủ phấn để hạt không cắn thành bậc thang; hạt chỉ còn lộ ở chỗ nhẹ tay
  float m=d*saturate(0.60-s/max(r*0.60,1.0));
  m=lerp(m,1,0.6*saturate((2.2-r)/2.2));
  return float2(smoothstep(0.95,-0.95,s), m);   // dốc mép rộng gần 2 điểm ảnh
}
float4 vs_quad(uint id:SV_VertexID):SV_Position {
  float2 p=float2((id&1)?rect.z:rect.x,(id&2)?rect.w:rect.y);
  return float4(p.x/target.x*2-1, 1-p.y/target.y*2, 0, 1);
}
float grid(float x,float w){ float h=max(w*0.5*zoom,0.5); return saturate(h+0.5-abs(x)*zoom); }
float4 ps_board(float4 pos:SV_Position):SV_Target {
  float2 p=(pos.xy+origin)/zoom;
  float3 c=board.rgb;
  float2 q=p-55*round(p/55);
  if(zoom>0.15) c=lerp(c,lines.rgb,max(grid(q.x,2),grid(q.y,2)));
  c=lerp(c,edge.rgb,max(grid(p.x-120,2.5),grid(p.x-(page.x-120),2.5)));
  if(any(p<0)||any(p>page)) c=outer.rgb;
  return float4(c,1);
}
Texture2D<float2> gt : register(t2);
float4 ps_ink(float4 pos:SV_Position):SV_Target {
  int3 k=int3(pos.xy,0);
  float2 m=max(t0.Load(k).rg,t1.Load(k).rg);
  float2 p=(pos.xy+origin)/zoom;   // vân gắn vào mặt bảng, không trôi theo nét
  float a=m.r; float3 c=color.rgb;
  if(kind<0.5) {
    // phấn mịn: thân nét đặc, đều màu, mép gọn; không rắc hạt nên không loang lổ
    float u=gt.Sample(smp,p/(512*3.1)).r;
    c*=0.985+0.02*u;
  } else if(kind<1.5) {
    float g=gt.Sample(smp,p/(512*1.05)).r*0.80;
    a*=lerp(1,smoothstep(g-0.22,g+0.14,m.g),0.8)*0.97;
  } else if(kind>4.5) {
    // tô màu: phấn miết nghiêng, mỏng, lộ hạt; đủ nhạt để đọc được nét bên trên
    float g=gt.Sample(smp,p/(512*1.05)).r, u=gt.Sample(smp,p/(512*3.1)).r;
    // hồng, đỏ, tím phủ mỏng lên bảng xanh thì ngả xám, nên tô tươi hơn, dày hơn và che bớt màu bảng
    float k=saturate((max(c.r,c.b)-c.g-0.12)*2.5), l=dot(c,float3(0.3,0.59,0.11)); c=saturate(l+(c-l)*(1.6+0.6*k));
    a*=lerp(0.47,0.60,k)*(0.66+0.34*smoothstep(g*0.7-0.10,g*0.7+0.40,m.g))*(0.90+0.10*u)*color.a;
    return float4(c*a,a*(1+0.22*k));
  } else if(kind>3.5) { a*=0.36*color.a; return float4(c*a,a*0.35); }  // sáng lên trên nền bảng thay vì xỉn đi
  a*=color.a; return float4(c*a,a);
}
float4 ps_copy(float4 pos:SV_Position):SV_Target { return t0.Load(int3(pos.xy-rect.xy,0)); }

// color: nửa bề ngang, nửa bề cao của ảnh, cos và sin của góc đang xoay
float4 ps_img(float4 pos:SV_Position):SV_Target {
  float2 p=pos.xy-(rect.xy+rect.zw)*0.5; p=float2(p.x*color.z+p.y*color.w, p.y*color.z-p.x*color.w);
  float2 uv=p/(color.xy*2)+0.5; float4 c=t0.Sample(smp,uv);
  if (color.w!=0) { float2 e=saturate(color.xy-abs(p)+0.5); c*=e.x*e.y; }
  return c;
}
