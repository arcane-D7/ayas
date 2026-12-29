struct Uniforms { viewport: vec2<f32>, };
@group(0) @binding(0) var<uniform> uniforms: Uniforms;
@group(0) @binding(1) var atlas: texture_2d<f32>;
@group(0) @binding(2) var atlas_sampler: sampler;
struct Input { @location(0) position: vec2<f32>, @location(1) uv: vec2<f32>, @location(2) color: vec4<f32>, };
struct Output { @builtin(position) position: vec4<f32>, @location(0) uv: vec2<f32>, @location(1) color: vec4<f32>, };
@vertex fn vs_main(input: Input) -> Output {
    var out: Output;
    out.position = vec4(input.position.x / uniforms.viewport.x * 2.0 - 1.0, 1.0 - input.position.y / uniforms.viewport.y * 2.0, 0.0, 1.0);
    out.uv = input.uv;
    out.color = input.color;
    return out;
}
@fragment fn fs_main(input: Output) -> @location(0) vec4<f32> {
    let coverage = textureSample(atlas, atlas_sampler, input.uv).r;
    return vec4(input.color.rgb, input.color.a * coverage);
}
