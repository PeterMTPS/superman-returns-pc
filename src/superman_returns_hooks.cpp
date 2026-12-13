// Hooks on guest functions. Each one forwards to the Rust layer.

#include <rex/logging/log_category.h>
#include <rex/ppc/hook.h>

#include "generated/default/superman_returns_funcs.h"
#include "port.h"

// D3DDevice_Swap: the only caller of VdSwap, so it runs once per presented frame.
REX_EXTERN(__imp__sub_82112050);
REX_HOOK_RAW(sub_82112050) {
  __imp__sub_82112050(ctx, base);
  if (const uint32_t fps = sr_frame_presented()) {
    REXLOG_INFO("fps {}.{:02}", fps / 100, fps % 100);
  }
}
