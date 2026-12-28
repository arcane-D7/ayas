struct Uniforms { viewport: vec2<f32>, };
@group(0) @binding(0) var<uniform> uniforms: Uniforms;

struct VertexIn {
    @location(0) rect: vec4<f32>,
    @location(1) color: vec4<f32>,
    @location(2) radii: vec4<f32>,
    @location(3) border: vec4<f32>,
    @builtin(vertex_index) vertex: u32,
};
struct VertexOut {
    @builtin(position) position: vec4<f32>,
    @location(0) local: vec2<f32>,
    @location(1) size: vec2<f32>,
    @location(2) color: vec4<f32>,
    @location(3) radii: vec4<f32>,
    @location(4) border: vec4<f32>,
};
@vertex fn vs_main(input: VertexIn) -> VertexOut {
    var corners = array<vec2<f32>, 6>(vec2(0.0,0.0), vec2(1.0,0.0), vec2(0.0,1.0), vec2(0.0,1.0), vec2(1.0,0.0), vec2(1.0,1.0));
    let uv = corners[input.vertex];
    let pixel = input.rect.xy + uv * input.rect.zw;
    var out: VertexOut;
    out.position = vec4(pixel.x / uniforms.viewport.x * 2.0 - 1.0, 1.0 - pixel.y / uniforms.viewport.y * 2.0, 0.0, 1.0);
    out.local = uv * input.rect.zw;
    out.size = input.rect.zw;
    out.color = input.color;
    out.radii = input.radii;
    out.border = input.border;
    return out;
}
fn rounded_distance(p: vec2<f32>, half_size: vec2<f32>, radius: f32) -> f32 {
    let r = clamp(radius, 0.0, min(half_size.x, half_size.y));
    let q = abs(p) - half_size + vec2(r);
    return min(max(q.x, q.y), 0.0) + length(max(q, vec2(0.0))) - r;
}
@fragment fn fs_main(input: VertexOut) -> @location(0) vec4<f32> {
    let centered = input.local - input.size * 0.5;
    var radius = input.radii.x;
    if centered.x >= 0.0 && centered.y < 0.0 { radius = input.radii.y; }
    if centered.x >= 0.0 && centered.y >= 0.0 { radius = input.radii.z; }
    if centered.x < 0.0 && centered.y >= 0.0 { radius = input.radii.w; }
    let distance = rounded_distance(centered, input.size * 0.5, radius);
    let aa = max(fwidth(distance), 0.7);
    let coverage = 1.0 - smoothstep(-aa, aa, distance);
    let border_width = input.border.x;
    if border_width > 0.0 {
        let inner = rounded_distance(centered, max(input.size * 0.5 - vec2(border_width), vec2(0.0)), max(radius - border_width, 0.0));
        let fill_coverage = 1.0 - smoothstep(-aa, aa, inner);
        let border_color = vec4(input.border.yzw, input.color.a);
        return mix(input.color, border_color, 1.0 - fill_coverage) * coverage;
    }
    return input.color * coverage;
}
