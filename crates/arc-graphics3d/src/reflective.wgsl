// ReflectiveCard native WGSL adaptation of React Bits © David Haz, MIT + Commons Clause.
// 反向射线与倾斜平面求交，材质和内容共享同一透视坐标；无纹理分条近似。
struct Params {
    size: vec4<f32>, // width, height, radius, output padding
    pose: vec4<f32>, // rotateX, rotateY, opacity, lift
    material: vec4<f32>, // metal, rough, blur, grayscale
    effects: vec4<f32>, // warp, warpScale, shine, bevel
    light: vec4<f32>, // glare, pointerX, pointerY, theme
    tint: vec4<f32>, // linear RGB, environment mix
    source: vec4<f32>, // mirror, environment aspect, mean luminance, output scale
};
@group(0) @binding(0) var<uniform> u: Params;
@group(0) @binding(1) var ink: texture_2d<f32>;
@group(0) @binding(2) var env: texture_2d<f32>;
@group(0) @binding(3) var smp: sampler;
struct Vertex { @builtin(position) position: vec4<f32>, @location(0) uv: vec2<f32> };
@vertex fn vs_main(@builtin(vertex_index) index: u32) -> Vertex {
    let p = vec2<f32>(f32((index << 1u) & 2u), f32(index & 2u));
    var v: Vertex; v.position = vec4<f32>(p * vec2<f32>(2.0, -2.0) + vec2<f32>(-1.0, 1.0), 0.0, 1.0); v.uv = p; return v;
}
fn rotate(p: vec3<f32>) -> vec3<f32> {
    let cx=cos(u.pose.x); let sx=sin(u.pose.x); let cy=cos(u.pose.y); let sy=sin(u.pose.y);
    return vec3<f32>(cy*p.x+sy*p.z, sx*sy*p.x+cx*p.y-sx*cy*p.z, -cx*sy*p.x+sx*p.y+cx*cy*p.z);
}
fn inverse_rotate(p: vec3<f32>) -> vec3<f32> {
    return vec3<f32>(dot(p,rotate(vec3<f32>(1,0,0))),dot(p,rotate(vec3<f32>(0,1,0))),dot(p,rotate(vec3<f32>(0,0,1))));
}
fn hash(p: vec2<f32>) -> f32 {
    var p3=fract(vec3<f32>(p.x,p.y,p.x)*0.1031); p3+=dot(p3,p3.yzx+33.33); return fract((p3.x+p3.y)*p3.z);
}
fn hash2(p: vec2<f32>) -> vec2<f32> {
    var p3=fract(vec3<f32>(p.x,p.y,p.x)*vec3<f32>(0.1031,0.103,0.0973)); p3+=dot(p3,p3.yzx+33.33); return fract((p3.xx+p3.yz)*p3.zy)*2.0-1.0;
}
fn gradient_noise(p: vec2<f32>) -> vec3<f32> {
    let i=floor(p); let f=fract(p); let a=f*f*f*(f*(f*6.0-15.0)+10.0); let da=30.0*f*f*(f*(f-2.0)+1.0);
    let ga=hash2(i); let gb=hash2(i+vec2<f32>(1,0)); let gc=hash2(i+vec2<f32>(0,1)); let gd=hash2(i+vec2<f32>(1,1));
    let va=dot(ga,f); let vb=dot(gb,f-vec2<f32>(1,0)); let vc=dot(gc,f-vec2<f32>(0,1)); let vd=dot(gd,f-vec2<f32>(1,1)); let k=va-vb-vc+vd;
    return vec3<f32>(va+a.x*(vb-va)+a.y*(vc-va)+a.x*a.y*k, ga+a.x*(gb-ga)+a.y*(gc-ga)+a.x*a.y*(ga-gb-gc+gd)+da*(a.yx*k+vec2<f32>(vb,vc)-va));
}
fn noise(p: vec2<f32>) -> f32 {
    let i=floor(p); let f=fract(p); let a=f*f*(3.0-2.0*f); return mix(mix(hash(i),hash(i+vec2<f32>(1,0)),a.x),mix(hash(i+vec2<f32>(0,1)),hash(i+vec2<f32>(1,1)),a.x),a.y);
}
fn erf(x: f32) -> f32 { let x2=x*x; return sign(x)*sqrt(max(0.0,1.0-exp(-x2*(1.2732395+0.147*x2)/(1.0+0.147*x2)))); }
fn band(x: f32, half_width: f32, sigma: f32) -> f32 { let s=1.4142136*max(sigma,0.0001); return 0.5*(erf((x+half_width)/s)-erf((x-half_width)/s)); }
fn strip(q: vec2<f32>, center: vec2<f32>, dir: vec2<f32>, half_width: f32, sigma: vec2<f32>) -> f32 { let normal=vec2<f32>(-dir.y,dir.x); return band(dot(q-center,normal),half_width,length(sigma*normal)); }
fn softbox(q: vec2<f32>, sigma: vec2<f32>) -> f32 {
    return strip(q,vec2<f32>(-0.1,-0.16),normalize(vec2<f32>(0.5,0.86)),0.022,sigma+0.018)+band(q.y+0.6,0.12,sigma.y+0.05)*0.8+band(q.x-0.46,0.05,sigma.x+0.05)*0.35;
}
fn room(q: vec2<f32>, sigma: vec2<f32>) -> f32 {
    return mix(0.85,0.12,smoothstep(-0.55,0.5,q.y))*(1.0-0.6*strip(q,vec2<f32>(0.24,-0.02),normalize(vec2<f32>(0.5,0.86)),0.09,sigma+0.08));
}
fn rounded_distance(p: vec2<f32>, half_size: vec2<f32>, radius: f32) -> f32 {
    let q=abs(p)-half_size+radius; return length(max(q,vec2<f32>(0)))+min(max(q.x,q.y),0.0)-radius;
}
fn reflected(uv: vec2<f32>) -> vec3<f32> {
    let aspect=u.size.x/u.size.y; let src=u.source.y;
    var scale=vec2<f32>(1.0,min(1.0,src/aspect)); if src>aspect { scale=vec2<f32>(aspect/src,1.0); }
    var st=(uv-0.5)*scale+0.5; if u.source.x>0.5 { st.x=1.0-st.x; }
    let step=vec2<f32>(u.material.z,u.material.z*(1.0+1.5*u.material.y)+10.0*u.material.y)/u.size.xy;
    // 对称可分离高斯9×9采样；GPU执行，静态内容不重复上传。
    var c=vec3<f32>(0); var total=0.0;
    for(var y=-4; y<=4; y++) { for(var x=-4; x<=4; x++) {
        let d=vec2<f32>(f32(x),f32(y))*0.7; let weight=exp(-0.5*dot(d,d));
        c+=textureSampleLevel(env,smp,st+d*step,0.0).rgb*weight; total+=weight;
    }}
    return c/total;
}
@fragment fn fs_main(v: Vertex) -> @location(0) vec4<f32> {
    let extent=u.size.xy+2.0*u.size.w;
    let screen=(v.uv-0.5)*extent-vec2<f32>(0,u.pose.w);
    let origin=inverse_rotate(vec3<f32>(0,0,900)); let ray=inverse_rotate(vec3<f32>(screen,-900));
    let p=(origin+ray*(-origin.z/ray.z)).xy;
    let half_size=u.size.xy*0.5; let r=min(u.size.z,min(half_size.x,half_size.y));
    let d=rounded_distance(p,half_size,r); let coverage=clamp(0.5-d*u.source.w,0.0,1.0);
    let shadow_d=rounded_distance(screen-vec2<f32>(0,16),half_size-vec2<f32>(3),r);
    let shadow=exp(-max(shadow_d,0.0)*max(shadow_d,0.0)/400.0)*select(0.45,0.16,u.light.w>0.5);
    if coverage<=0.0 { return vec4<f32>(0,0,0,shadow*u.pose.z); }
    let corner=abs(p)-half_size+r; let side=sign(p); var outward=vec2<f32>(0);
    if corner.x>0.0 && corner.y>0.0 { outward=normalize(corner)*side; }
    else if corner.x>corner.y { outward=vec2<f32>(side.x,0); } else { outward=vec2<f32>(0,side.y); }
    let bevel=min(u.effects.w,max(r,1.0)); var chamfer=0.0;
    if bevel>0.01 { chamfer=1.0-smoothstep(0.0,bevel,-d); }
    let wp=p/(220.0*u.effects.y); let ripple=(gradient_noise(wp).yz+gradient_noise(wp*2.07+13.7).yz*0.5)*u.effects.x;
    let grain=noise(vec2<f32>(p.x*0.008,p.y*0.55))*0.45+noise(vec2<f32>(p.x*0.019+3.7,p.y*0.23))*0.35+noise(vec2<f32>(p.x*0.004+9.2,p.y*0.09))*0.2;
    let brush=u.material.y*u.material.y; var slope=outward*chamfer+ripple*0.008; slope.y+=(grain-0.5)*brush*0.004;
    let normal=rotate(normalize(vec3<f32>(slope,1))); let position=rotate(vec3<f32>(p,0));
    let bounce=reflect(normalize(position-vec3<f32>(0,0,900)),normal); let q=bounce.xy/max(bounce.z,0.2);
    let footprint=fwidth(q); let sigma=sqrt(vec2<f32>(u.material.z/900.0)*vec2<f32>(u.material.z/900.0)+footprint*footprint*0.5)+vec2<f32>(0.004,0.05)*u.material.y;
    var scene=vec3<f32>(room(q,sigma));
    if u.tint.w>0.0 {
        let shift=clamp((q-p/900.0)*46.0+ripple*10.0,-u.size.xy,u.size.xy);
        var captured=pow(max(reflected((p+shift)/(u.size.xy*1.2)+0.5),vec3<f32>(0)),vec3<f32>(2.2))*(0.5/max(pow(u.source.z,2.2),0.02));
        captured=mix(captured,vec3<f32>(dot(captured,vec3<f32>(0.2126,0.7152,0.0722))),u.material.w);
        captured=pow(max(captured*1.2,vec3<f32>(0)),vec3<f32>(mix(2.0,1.5,u.light.w)));
        scene=mix(scene,captured,u.tint.w*(1.0-chamfer)*mix(1.0,0.6,u.light.w));
    }
    scene*=1.0+(grain-0.5)*brush*0.3;
    let to_pointer=(u.light.yz-p)/(120.0+u.material.z*4.0); let spread=to_pointer*vec2<f32>(1,1.0/(1.0+2.5*u.material.y)); let reach=dot(spread,spread);
    let glare=(exp(-reach*1.6)+exp(-reach*0.35)*0.15)*max(1.0+3.0*dot(slope,to_pointer),0.0)*u.light.x*(1.0+0.8*(grain-0.5)*brush);
    let highlight=(softbox(q,sigma)*u.effects.z+glare)*mix(0.4,1.0,u.material.x);
    let dark=vec3<f32>(0.005,0.005,0.006)+u.tint.rgb*(scene*0.05*u.material.x+highlight*0.36);
    let light=u.tint.rgb*(vec3<f32>(0.83,0.83,0.85)*(1.0-0.45*u.material.x*(1.0-clamp(scene,vec3<f32>(0),vec3<f32>(1))))+highlight*0.35);
    var color=mix(dark,light,u.light.w); color=min(color,vec3<f32>(0.7))+0.3*(1.0-exp(-max(color-0.7,vec3<f32>(0))/0.3));
    color=pow(clamp(color,vec3<f32>(0),vec3<f32>(1)),vec3<f32>(1.0/2.2)); color+=(hash(v.position.xy)-0.5)/255.0;
    let uv=(p+half_size)/u.size.xy; let content=textureSampleLevel(ink,smp,uv,0.0);
    color=mix(color,content.rgb,content.a);
    let rim=(1.0-smoothstep(0.0,1.0,-d))*select(0.09,0.13,u.light.w>0.5); color=mix(color,vec3<f32>(1),rim);
    // GPUI RenderImage 接收 straight BGRA；阴影与卡面先以预乘合成，再还原。
    let alpha=coverage+shadow*(1.0-coverage); color=color*coverage/max(alpha,0.0001);
    return vec4<f32>(clamp(color,vec3<f32>(0),vec3<f32>(1)),alpha*u.pose.z);
}
