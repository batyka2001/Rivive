struct VertexOutput {
    @builtin(position) position: vec4f,
    @location(0) uv: vec2f,
    @location(1) tint: vec4f,
}

@group(0) @binding(0) var image: texture_2d<f32>;
@group(0) @binding(1) var filtering: sampler;

@vertex
fn vertex(@location(0) position: vec2f, @location(1) uv: vec2f,
          @location(2) tint: vec4f) -> VertexOutput {
    return VertexOutput(vec4f(position, 0.0, 1.0), uv, tint);
}

@fragment
fn fragment(v: VertexOutput) -> @location(0) vec4f {
    return textureSample(image, filtering, v.uv) * v.tint;
}

// DDNet colors and PNG samples are already display encoded.
@fragment
fn fragment_srgb(v: VertexOutput) -> @location(0) vec4f {
    return to_linear(textureSample(image, filtering, v.uv) * v.tint);
}

fn to_linear(c: vec4f) -> vec4f {
    let linear = select(pow((c.rgb + 0.055) / 1.055, vec3f(2.4)),
                        c.rgb / 12.92, c.rgb <= vec3f(0.04045));
    return vec4f(linear, c.a);
}

// At normal scales the vertex shader rejects empty tiles. At overview
// scales a single quad covers a layer and each pixel looks up its own cell.
@group(0) @binding(2) var tile_map: texture_2d<u32>;

struct TileOutput {
    @builtin(position) position: vec4f,
    @location(0) uv: vec2f,
    @location(1) tint: vec4f,
    @location(2) @interpolate(flat) overview: u32,
}

fn map_cell(tile: vec2i) -> vec2u {
    let at = clamp(tile, vec2i(0), vec2i(textureDimensions(tile_map)) - vec2i(1));
    return textureLoad(tile_map, at, 0).rg;
}

fn atlas_uv(cell: vec2u, corner: vec2f) -> vec2f {
    var uv = corner;
    if (cell.y & 8u) != 0u { uv = vec2f(uv.y, 1. - uv.x); }
    if (cell.y & 1u) != 0u { uv.x = 1. - uv.x; }
    if (cell.y & 2u) != 0u { uv.y = 1. - uv.y; }
    let base = vec2f(f32(cell.x % 16u), f32(cell.x / 16u));
    return (base + uv * 0.98 + vec2f(0.01)) / 16.;
}

@vertex
fn tile_vertex(@builtin(vertex_index) vertex_id: u32,
               @location(0) bounds: vec4i, @location(1) camera: vec4f,
               @location(2) ndc: vec4f, @location(3) color: vec4f) -> TileOutput {
    let corners = array<vec2f, 6>(vec2f(0.,0.),vec2f(1.,0.),vec2f(1.,1.),
                                  vec2f(0.,0.),vec2f(1.,1.),vec2f(0.,1.));
    let corner = corners[vertex_id % 6u];
    if camera.w == 0. {
        let coord = vec2f(bounds.xy) + corner * vec2f(bounds.zw);
        let pos = (coord * 32. - camera.xy) * camera.z;
        return TileOutput(vec4f(pos * ndc.xy + ndc.zw, 0., 1.), coord, color, 1u);
    }
    let index = i32(vertex_id / 6u);
    let tile = bounds.xy + vec2i(index % bounds.z, index / bounds.z);
    let cell = map_cell(tile);
    if cell.x == 0u {
        return TileOutput(vec4f(2.,2.,0.,1.), vec2f(0.), vec4f(0.), 0u);
    }
    let pos = (vec2f(tile) * 32. - camera.xy) * camera.z + corner * camera.w;
    return TileOutput(vec4f(pos * ndc.xy + ndc.zw, 0., 1.), atlas_uv(cell, corner), color, 0u);
}

fn tile_color(v: TileOutput) -> vec4f {
    var uv = v.uv;
    if v.overview != 0u {
        let cell = map_cell(vec2i(floor(uv)));
        if cell.x == 0u { return vec4f(0.); }
        uv = atlas_uv(cell, fract(uv));
    }
    return textureSampleLevel(image, filtering, uv, 0.) * v.tint;
}

@fragment
fn tile_fragment(v: TileOutput) -> @location(0) vec4f {
    return tile_color(v);
}

@fragment
fn tile_fragment_srgb(v: TileOutput) -> @location(0) vec4f {
    return to_linear(tile_color(v));
}
