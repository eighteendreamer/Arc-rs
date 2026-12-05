// 透视图片平面，参考 React Bits © David Haz，MIT + Commons Clause。
// 与 GPUI 无关：反向投影后统一采样图片和遮罩，以屏幕导数计算圆角覆盖。
struct Params {
    size: vec4<f32>,
    pose: vec4<f32>,
    material: vec4<f32>,
    effects: vec4<f32>,
    light: vec4<f32>,
    tint: vec4<f32>,
    source: vec4<f32>,
};
@group(0) @binding(0) var<uniform> u: Params;
@group(0) @binding(1) var picture: texture_2d<f32>;
@group(0) @binding(3) var smp: sampler;
struct Vertex { @builtin(position) position: vec4<f32>, @location(0) uv: vec2<f32> };
@vertex fn vs_main(@builtin(vertex_index) index: u32) -> Vertex {
    let p = vec2<f32>(f32((index << 1u) & 2u), f32(index & 2u));
    var v: Vertex;
    v.position = vec4<f32>(p * vec2<f32>(2.0, -2.0) + vec2<f32>(-1.0, 1.0), 0.0, 1.0);
    v.uv = p;
    return v;
}
@fragment fn fs_main(v: Vertex) -> @location(0) vec4<f32> {
    let screen = (v.uv - 0.5) * (u.size.xy + 2.0 * u.size.w);
    let a = u.pose.x;
    let vertical = u.pose.y > 0.5;
    let bx = select(vec3<f32>(cos(a), 0.0, -sin(a)), vec3<f32>(1.0, 0.0, 0.0), vertical);
    let by = select(vec3<f32>(0.0, 1.0, 0.0), vec3<f32>(0.0, cos(a), -sin(a)), vertical);
    let n = cross(bx, by);
    let origin = vec3<f32>(0.0, 0.0, -1400.0);
    let ray = vec3<f32>(screen, 1400.0);
    let hit = origin + ray * (-dot(origin, n) / dot(ray, n));
    let p = vec2<f32>(dot(hit, bx), dot(hit, by));
    let half_size = u.size.xy * 0.5;
    let radius = clamp(u.size.z, 0.0, min(half_size.x, half_size.y));
    let q = abs(p) - half_size + radius;
    let d = length(max(q, vec2<f32>(0.0))) + min(max(q.x, q.y), 0.0) - radius;
    let footprint = length(vec2<f32>(dpdx(d), dpdy(d)));
    let coverage = clamp(0.5 - d / max(footprint, 0.0001), 0.0, 1.0);
    let natural = vec2<f32>(textureDimensions(picture));
    let wanted = select(vec2<f32>(max(u.material.x, u.size.x), u.size.y), vec2<f32>(u.size.x, max(u.material.x, u.size.y)), vertical);
    let image_size = natural * max(wanted.x / natural.x, wanted.y / natural.y);
    let drift = select(vec2<f32>(u.material.y * u.material.x, 0.0), vec2<f32>(0.0, u.material.y * u.material.x), vertical);
    let uv = clamp((p - drift) / image_size + 0.5, vec2<f32>(0.0), vec2<f32>(1.0));
    let sample = textureSampleLevel(picture, smp, uv, 0.0);
    let gray = dot(sample.rgb, vec3<f32>(0.2126, 0.7152, 0.0722));
    var color = mix(sample.rgb, vec3<f32>(gray), clamp(u.material.z, 0.0, 1.0));
    var alpha = sample.a;
    // 非预乘源先正确合成遮罩，最后只乘同一个轮廓覆盖率。
    let gradient = clamp(((p.y + half_size.y) / u.size.y - 0.45) / 0.55, 0.0, 1.0) * 0.78;
    let dim_alpha = clamp(u.material.w * u.tint.a, 0.0, 1.0);
    let overlay_alpha = 1.0 - (1.0 - dim_alpha) * (1.0 - gradient * u.tint.a);
    let out_alpha = overlay_alpha + alpha * (1.0 - overlay_alpha);
    color = (u.tint.rgb * overlay_alpha + color * alpha * (1.0 - overlay_alpha)) / max(out_alpha, 0.0001);
    return vec4<f32>(color, out_alpha * coverage);
}
