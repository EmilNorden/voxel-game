import bevy_pbr::render::{
    pbr_fragment::pbr_input_from_standard_material,
    forward_io::{FragmentOutput},
    mesh_functions,
    mesh_view_bindings::view,
    pbr_types::{STANDARD_MATERIAL_FLAGS_DOUBLE_SIDED_BIT, PbrInput, pbr_input_new},
    pbr_functions as fns,
    pbr_bindings,
    pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing},
    view_transformations::position_world_to_clip,
};
import bevy_core_pipeline::tonemapping::tone_mapping;

struct VertexInput {
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
    @location(16) vertex_layer: i32,
};

struct VertexOutput {
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
    @location(16) vertex_layer: i32,
}

@vertex
fn vertex(in: VertexInput) -> VertexOutput {
    var out: VertexOutput;

    let model = mesh_functions::get_world_from_local(0);
    let world_position = mesh_functions::mesh_position_local_to_world(model, vec4<f32>(in.position, 1.0));

    out.position = position_world_to_clip(world_position.xyz);
    // out.pos = world_position;
    out.normal = mesh_functions::mesh_normal_local_to_world(in.normal, 0);
    out.uv = in.uv;
    out.vertex_layer = in.vertex_layer;

    // If your Bevy version's VertexOutput doesn't already have an extra inter-stage slot
    // or you want explicit control, define a custom VertexOutput struct with the exact
    // fields pbr_fragment expects plus `@location(...) custom_data: vec4<f32>`.
    return out;
}

@group(constants::MATERIAL_BIND_GROUP) @binding(100) var voxel_layers: texture_2d_array<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(101) var voxel_sampler: sampler;

@fragment
fn fragment(
    in: VertexOutput,
    @location(16) @interpolate(flat) vertex_layer: i32,
    @builtin(front_facing) is_front: bool,
) -> FragmentOutput {
    // Replace `in.uv` / layer plumbing with your actual VertexOutput/FragmentInput fields.
    var pbr_input = pbr_input_from_standard_material(in, is_front);

    let layer: i32 = vertex_layer; // wire from your mesh layer attribute
    let tex_color = textureSample(voxel_layers, voxel_sampler, in.uv, layer);
    pbr_input.material.base_color *= tex_color;

    var out: FragmentOutput;
    out.color = apply_pbr_lighting(pbr_input);
    out.color = main_pass_post_lighting_processing(pbr_input, out.color);
    return out;
}