// C interface of the Rust layer (rust/src/lib.rs).
#pragma once

#include <cstddef>
#include <cstdint>

extern "C" {
using SRSettingSink = void (*)(void* user, const char* name, size_t name_len, const char* value,
                               size_t value_len);
void sr_default_settings(SRSettingSink sink, void* user);
int32_t sr_patch_graphics_driver();
uint32_t sr_frame_presented();
}
