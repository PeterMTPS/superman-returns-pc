// Hooks on guest functions. Each one forwards to the Rust layer.

#include <rex/logging/log_category.h>
#include <rex/kernel/title_runtime.h>
#include <rex/ppc/hook.h>
#include <rex/ppc/midasm.h>

#include "generated/default/superman_returns_funcs.h"
#include "port.h"

// Starts the core, render, simulation and sound threads. See rust/src/frame_rate.rs.
REX_EXTERN(__imp__sub_8218CFE8);
REX_HOOK_RAW(sub_8218CFE8) {
  auto rates = REX_GUEST_MEMORY()->GetWritableSpan(0x82911888, 12);
  if (!rates || !sr_set_thread_rates(reinterpret_cast<uint8_t*>(rates->data()))) {
    REXLOG_ERROR("port.fps has no effect: the table with the thread rates is not the expected one");
  }
  __imp__sub_8218CFE8(ctx, base);
}

// D3DDevice_Swap: the only caller of VdSwap, so it runs once per presented frame.
REX_EXTERN(__imp__sub_82112050);
REX_HOOK_RAW(sub_82112050) {
  __imp__sub_82112050(ctx, base);
  SRFrameReport report;
  if (sr_frame_presented(&report)) {
    REXLOG_INFO("fps {:.2f}, worst frame {:.1f} ms", report.fps, report.worst_ms);
  }
}

// Waits that only poll. See rust/src/pacing.rs.
REX_MIDASM_HOOK(Idle, ()) {
  sr_idle();
}
// sub_82720B50, the loop of the core, simulation, render and sound threads: no tick is due yet.
REX_MIDASM_AT(Idle, 0x82720C28, before);
// sub_82176300, the main thread: the game is still running.
REX_MIDASM_AT(Idle, 0x82176328, before);

// D3D waits for the GPU. Returns 0 when the wait is over or the GPU hangs.
REX_EXTERN(__imp__sub_820F33E8);
REX_HOOK_RAW(sub_820F33E8) {
  sr_gpu_poll();
  __imp__sub_820F33E8(ctx, base);
}

// XMA mixer (sub_826592F0), end of the loop over its streams. See rust/src/mixer.rs.
//   r31  the stream. Its first word points to an object whose first word is the XMA context.
//   r26  not zero to poll the same stream again
//   r27  samples of this pass
//   r29  samples mixed, which the mixer adds to its total after the loop
REX_IMPORT(__imp__XMAEnableContext, xma_enable_context, u32(u32));

static u32 XMAContextOf(u32 stream) {
  auto* memory = REX_GUEST_MEMORY();
  const auto object = memory->Load<be_u32>(stream);
  const auto context = object ? memory->Load<be_u32>(*object) : object;
  return context ? static_cast<u32>(*context) : 0;
}

REX_MIDASM_HOOK(LimitMixerWait, (PPCRegister& poll_again, u32 stream, u32 samples,
                                 PPCRegister& mixed)) {
  if (!poll_again.u32) {
    if (const u32 passes = sr_mixer_stream_delivered(stream)) {
      REXLOG_DEBUG("audio: stream {:08X} is back after {} passes", stream, passes);
    }
    return;
  }
  const int action = sr_mixer_stream_short(stream);
  if (action == 0) {
    return;
  }
  const u32 context = XMAContextOf(stream);
  if (action == 3) {
    char text[320];
    size_t length = 0;
    if (auto bytes = REX_GUEST_MEMORY()->GetReadOnlySpan(context, 64)) {
      length = sr_describe_xma_context(reinterpret_cast<const uint8_t*>(bytes->data()), text,
                                       sizeof(text));
    }
    REXLOG_DEBUG("audio: stream {:08X} ran dry, context {:08X}: {}", stream, context,
                std::string_view(text, length));
  }
  if (context) {
    xma_enable_context(context);
  }
  if (action >= 2) {
    poll_again.u64 = 0;
    mixed.u64 = samples;
  }
}
REX_MIDASM_AT(LimitMixerWait, 0x826595B8, before, r26, r31, r27, r29);
