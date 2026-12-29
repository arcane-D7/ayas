struct Uniforms { viewport: vec2<f32>, };
@group(0) @binding(0) var<uniform> uniforms: Uniforms;
struct Input {
    @location(0) quad: vec4<f32>,
    @location(1) shape: vec4<f32>,
    @location(2) radii: vec4<f32>,
    @location(3) color: vec4<f32>,
    @location(4) blur: f32,
    @builtin(vertex_index) vertex: u32,
};
struct Output {
    @builtin(position) position: vec4<f32>,
    @location(0) local: vec2<f32>,
    @location(1) size: vec2<f32>,
    @location(2) radii: vec4<f32>,
    @location(3) color: vec4<f32>,
    @location(4) blur: f32,
};
@vertex fn vs_main(input: Input) -> Output {
    var corners = array<vec2<f32>, 6>(vec2(0.0,0.0), vec2(1.0,0.0), vec2(0.0,1.0), vec2(0.0,1.0), vec2(1.0,0.0), vec2(1.0,1.0));
    let uv = corners[input.vertex];
    let pixel = input.quad.xy + uv * input.quad.zw;
    var out: Output;
    out.position = vec4(pixel.x / uniforms.viewport.x * 2.0 - 1.0, 1.0 - pixel.y / uniforms.viewport.y * 2.0, 0.0, 1.0);
    out.local = pixel - input.shape.xy;
    out.size = input.shape.zw;
    out.radii = input.radii;
    out.color = input.color;
    out.blur = input.blur;
    return out;
}
fn rounded_distance(p: vec2<f32>, half_size: vec2<f32>, radius: f32) -> f32 {
    let r = clamp(radius, 0.0, min(half_size.x, half_size.y));
    let q = abs(p) - half_size + vec2(r);
    return min(max(q.x, q.y), 0.0) + length(max(q, vec2(0.0))) - r;
}
@fragment fn fs_main(input: Output) -> @location(0) vec4<f32> {
    let centered = input.local - input.size * 0.5;
    var radius = input.radii.x;
    if centered.x >= 0.0 && centered.y < 0.0 { radius = input.radii.y; }
    if centered.x >= 0.0 && centered.y >= 0.0 { radius = input.radii.z; }
    if centered.x < 0.0 && centered.y >= 0.0 { radius = input.radii.w; }
    let distance = rounded_distance(centered, input.size * 0.5, radius);
    // Smoothstep across signed distance [-blur, +blur] approximates Gaussian falloff.
    let coverage = 1.0 - smoothstep(-input.blur, input.blur, distance);
    return vec4(input.color.rgb, input.color.a * coverage);
}
