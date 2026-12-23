// The backdrop blur shaders. They are compiled after `shaders.metal`, whose functions they
// use, but as a library of their own: see `BackdropPipelines`.

// Covers the whole target.
vertex float4 fill_vertex(uint vertex_id [[vertex_id]]) {
  float2 unit_vertex = float2(float(vertex_id & 1u), 0.5 * float(vertex_id & 2u));
  return float4(unit_vertex * 2.0 - 1.0, 0.0, 1.0);
}

fragment float4 frame_copy_fragment(
    float4 position [[position]],
    texture2d<float> frame [[texture(BackdropInputIndex_Texture)]]) {
  return frame.read(uint2(position.xy));
}

constexpr sampler backdrop_sampler(mag_filter::linear, min_filter::linear,
                                   address::clamp_to_edge);

// Averages the `scale` by `scale` pixels of the frame that one pixel stands for. A sample
// between four pixels is their average already.
fragment float4 backdrop_shrink_fragment(
    float4 position [[position]],
    constant BackdropParams *params [[buffer(BackdropInputIndex_Params)]],
    texture2d<float> frame [[texture(BackdropInputIndex_Texture)]]) {
  float2 origin = float2(params->source.origin.x, params->source.origin.y);
  float2 frame_size =
      float2(float(params->frame_size.width), float(params->frame_size.height));
  float2 center = origin + position.xy * params->scale;
  int count = max(int(params->scale) / 2, 1);
  float2 first = center - float(count - 1);
  float4 sum = float4(0.0);
  for (int y = 0; y < count; y++) {
    for (int x = 0; x < count; x++) {
      float2 sample_position = first + 2.0 * float2(float(x), float(y));
      sum += frame.sample(backdrop_sampler, sample_position / frame_size, level(0.0));
    }
  }
  return sum / float(count * count);
}

// One axis of a Gaussian blur.
fragment float4 backdrop_blur_fragment(
    float4 position [[position]],
    constant BackdropParams *params [[buffer(BackdropInputIndex_Params)]],
    texture2d<float> backdrop [[texture(BackdropInputIndex_Texture)]]) {
  float2 size =
      float2(params->source.size.width, params->source.size.height) / params->scale;
  float2 direction = float2(params->direction.x, params->direction.y);
  int radius = int(ceil(3.0 * params->sigma));
  float falloff = -0.5 / max(params->sigma * params->sigma, 0.0001);
  float4 sum = float4(0.0);
  float total = 0.0;
  for (int i = -radius; i <= radius; i++) {
    float offset = float(i);
    float weight = exp(falloff * offset * offset);
    float2 sample_position = position.xy + offset * direction;
    sum += weight * backdrop.sample(backdrop_sampler, sample_position / size, level(0.0));
    total += weight;
  }
  return sum / total;
}

vertex float4 backdrop_vertex(
    uint vertex_id [[vertex_id]],
    constant Size_DevicePixels *viewport_size
    [[buffer(GlobalInputIndex_ViewportSize)]],
    constant BackdropParams *params [[buffer(BackdropInputIndex_Params)]]) {
  float2 unit_vertex = float2(float(vertex_id & 1u), 0.5 * float(vertex_id & 2u));
  ClippedVertex clipped =
      clip_to_mask(unit_vertex, params->bounds, params->content_mask.bounds);
  return to_device_position_impl(clipped.position, viewport_size);
}

fragment float4 backdrop_fragment(
    float4 position [[position]],
    constant BackdropParams *params [[buffer(BackdropInputIndex_Params)]],
    texture2d<float> backdrop [[texture(BackdropInputIndex_Texture)]]) {
  float2 origin = float2(params->source.origin.x, params->source.origin.y);
  float2 size = float2(params->source.size.width, params->source.size.height);
  float3 color =
      backdrop.sample(backdrop_sampler, (position.xy - origin) / size, level(0.0)).rgb;
  // The luminance weights of the CSS `saturate()` filter.
  float luminance = dot(color, float3(0.213, 0.715, 0.072));
  float3 saturated = saturate(mix(float3(luminance), color, params->saturation));
  float coverage =
      saturate(0.5 - quad_sdf(position.xy, params->bounds, params->corner_radii));
  return float4(saturated, coverage * params->opacity);
}
