struct Uniforms { viewport: vec2<f32>, premultiplied: u32, padding: u32, };
@group(0) @binding(0) var<uniform> uniforms: Uniforms;
@group(0) @binding(1) var image: texture_2d<f32>;
@group(0) @binding(2) var image_sampler: sampler;
struct Input { @location(0) position: vec2<f32>, @location(1) uv: vec2<f32>, };
struct Output { @builtin(position) position: vec4<f32>, @location(0) uv: vec2<f32>, };
@vertex fn vs_main(input: Input) -> Output {
    var out: Output;
    out.position = vec4(input.position.x / uniforms.viewport.x * 2.0 - 1.0, 1.0 - input.position.y / uniforms.viewport.y * 2.0, 0.0, 1.0);
    out.uv = input.uv;
    return out;
}
@fragment fn fs_main(input: Output) -> @location(0) vec4<f32> {
    var rgba = textureSample(image, image_sampler, input.uv);
    if uniforms.premultiplied != 0u {
        if rgba.a > 0.0001 { rgba = vec4(rgba.rgb / rgba.a, rgba.a); }
        else { rgba = vec4(0.0); }
    }
    return rgba;
}
