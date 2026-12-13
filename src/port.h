// C interface of the Rust layer (rust/src/lib.rs).
#pragma once

#include <cstddef>
#include <cstdint>

extern "C" {
using SRSettingSink = void (*)(void* user, const char* name, size_t name_len, const char* value,
                               size_t value_len);
void sr_default_settings(SRSettingSink sink, void* user);
int32_t sr_patch_graphics_driver();
struct SRFrameReport {
  float fps;
  float worst_ms;
};
bool sr_frame_presented(SRFrameReport* report);
void sr_idle();
void sr_gpu_poll();
int32_t sr_mixer_stream_short(uint32_t stream);
uint32_t sr_mixer_stream_delivered(uint32_t stream);
size_t sr_describe_xma_context(const uint8_t* context, char* out, size_t capacity);
}
