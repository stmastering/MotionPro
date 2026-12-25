struct Params {
    width: u32, height: u32,
    exposure: f32, contrast: f32, highlights: f32, shadows: f32,
    whites: f32, blacks: f32, temperature: f32, tint: f32,
    padding: vec2<f32>,
};
@group(0) @binding(0) var<storage, read> input_pixels: array<vec4<f32>>;
@group(0) @binding(1) var<storage, read_write> output_pixels: array<vec4<f32>>;
@group(0) @binding(2) var<uniform> params: Params;
@compute @workgroup_size(64)
fn main(@builtin(global_invocation_id) id: vec3<u32>) {
    let index = id.x;
    if (index >= params.width * params.height) { return; }
    let source = input_pixels[index].rgb;
    let luma = max(dot(source, vec3<f32>(0.2627, 0.6780, 0.0593)), 0.0);
    let y = clamp(luma, 0.0, 1.0);
    let sw = pow(1.0 - y, 2.0);
    let hw = pow(y, 2.0);
    let tonal = params.shadows * sw * 0.18 + params.highlights * hw * 0.18
        + params.whites * hw * 0.08 + params.blacks * sw * 0.08;
    var rgb = (source * params.exposure - vec3<f32>(0.18)) * params.contrast + vec3<f32>(0.18 + tonal);
    rgb.r = rgb.r * params.temperature;
    rgb.g = rgb.g / max(params.tint, 0.0001);
    rgb.b = rgb.b / params.temperature;
    output_pixels[index] = vec4<f32>(rgb, 1.0);
}
