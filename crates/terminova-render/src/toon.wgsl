struct CameraUniform {
    view_proj: mat4x4<f32>,
    model: mat4x4<f32>,
    camera_pos: vec4<f32>,
    light_dir: vec4<f32>,
}

@group(0) @binding(0)
var<uniform> u: CameraUniform;

struct VertexIn {
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(3) color: vec3<f32>,
}

struct VertexOut {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) world_pos: vec3<f32>,
    @location(1) world_normal: vec3<f32>,
    @location(2) color: vec3<f32>,
}

@vertex
fn vs_main(in: VertexIn) -> VertexOut {
    let world = u.model * vec4<f32>(in.position, 1.0);
    var out: VertexOut;
    out.clip_pos = u.view_proj * world;
    out.world_pos = world.xyz;
    out.world_normal = normalize((u.model * vec4<f32>(in.normal, 0.0)).xyz);
    out.color = in.color;
    return out;
}

@fragment
fn fs_main(in: VertexOut) -> @location(0) vec4<f32> {
    let n = normalize(in.world_normal);
    let l = normalize(u.light_dir.xyz);
    let v = normalize(u.camera_pos.xyz - in.world_pos);

    let ndotl = max(dot(n, l), 0.0);

    // 3D animation shell sharing 
    var shade: f32 = 0.42;
    if ndotl > 0.65 {
        shade = 1.0;
    } else if ndotl > 0.25 {
        shade = 0.72;
    }

    // Subtle rim light for low-res terminal redability
    let rim = pow(1.0 - max(dot(n, v), 0.0), 3.0) * 0.22;
    let final_rgba = clamp(in.color * shade + vec3<f32>(rim), vec3<f32>(0.0), vec3<f32>(1.0));

    return vec4<f32>(final_rgba, 1.0);
}
