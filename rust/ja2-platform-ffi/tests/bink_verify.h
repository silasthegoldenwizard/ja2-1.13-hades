#pragma once
#include <cstdint>
#include "ja2_platform.h"

namespace platform_calls {

inline bool binkSlot(std::uint8_t open, std::uint8_t observed) {
    for (std::uint8_t i = 0; i < 4; ++i)
        if (!(open & (1u << i))) return observed == i;
    return observed == 4;
}

inline bool binkRead(std::uint8_t has_frame, std::uint8_t eof,
                     std::uint8_t error, BinkRead observed) {
    if (error) return observed == BinkRead_DecoderError;
    if (!has_frame && !eof) return observed == BinkRead_Stalled;
    return observed == BinkRead_Ready;
}

inline bool binkStart(std::uint32_t flags, std::uint32_t top,
                      std::uint32_t screen_height, std::uint32_t video_height,
                      BinkStart observed) {
    if (flags & 0x10u)
        top = video_height < screen_height ? (screen_height - video_height) / 2 : 0;
    const auto add = 0x02u | ((flags & 0x08u) ? 0x08u : 0x04u);
    return observed.top == top && observed.add_flags == add;
}

namespace bink_detail {
inline BinkStep reference(std::uint8_t previous, std::uint8_t result,
                          const BinkState& s) {
    const auto step = [](BinkAction action, std::uint64_t value = 0,
                         std::uint32_t frame = 0) -> BinkStep {
        return {value, frame, action, {}};
    };
    const auto tick = [&] {
        auto elapsed = s.elapsed_ms;
        if (s.anchored) elapsed += static_cast<std::uint32_t>(s.now - s.previous);
        return step(BinkAction_Tick, elapsed);
    };
    const auto due = [&] {
        return step(s.has_frame && s.elapsed_ms >= s.time_ms
                        ? BinkAction_Draw : BinkAction_Wait);
    };

    switch (previous) {
    case BinkAction_Begin:
        return step((s.flags & 0x02u) ? BinkAction_Active : BinkAction_Idle);
    case BinkAction_Active:
        return s.has_sound ? step(BinkAction_Inspect) : tick();
    case BinkAction_Inspect:
        if (result == 0 || result == 4) return step(BinkAction_AudioError);
        if (result == 2 || result == 3) return step(BinkAction_Forget);
        return tick();
    case BinkAction_Forget:
        return tick();
    case BinkAction_AudioError:
    case BinkAction_RewindError:
        return step(BinkAction_Close);
    case BinkAction_Tick:
        if (!s.eof || s.elapsed_ms < s.end_ms) return due();
        if (!(s.flags & 0x04u)) return step(BinkAction_Close);
        return step(s.has_sound ? BinkAction_Stop : BinkAction_Rewind);
    case BinkAction_Stop:
        return step(BinkAction_Rewind);
    case BinkAction_Rewind:
        return step(result ? BinkAction_Reset : BinkAction_RewindError);
    case BinkAction_Reset:
        return step(BinkAction_ReadLoop);
    case BinkAction_ReadLoop:
        return step(result && s.has_frame ? BinkAction_StartSound : BinkAction_Close);
    case BinkAction_StartSound:
        return result ? due() : step(BinkAction_Close);
    case BinkAction_Draw:
        if (!result) return step(BinkAction_Close);
        return step(BinkAction_Advance, s.time_ms + s.duration_ms,
                    static_cast<std::uint32_t>(s.frame + 1u));
    case BinkAction_Advance:
        return step(BinkAction_ReadNext);
    case BinkAction_ReadNext:
        return step(result ? BinkAction_Wait : BinkAction_Close);
    default:
        return step(BinkAction_Idle);
    }
}
} // namespace bink_detail

inline bool binkPoll(std::uint8_t previous, std::uint8_t result,
                     BinkState state, BinkStep observed) {
    const auto expected = bink_detail::reference(previous, result, state);
    if (observed.action != expected.action || observed.value != expected.value ||
        observed.frame != expected.frame) return false;
    for (auto byte : observed.reserved)
        if (byte != 0) return false;
    return true;
}

} // namespace platform_calls
