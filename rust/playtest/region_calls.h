#pragma once
#include <cstdint>

namespace region_calls {
using std::int32_t;
using std::uint8_t;
using std::uint16_t;

inline bool plan(Ja2InputPointer p, Ja2RegionTarget target,
                 Ja2InputAction action, Ja2RegionPlan got) {
    const bool allowed = !target.clicked || target.clicked_id == target.id;
    const bool click = (action.mask & 3u) != 0;
    const bool reset_help = action.mask != 0 && target.fast_help != 0;
    const bool release = !allowed && click && action.direction < 0;
    const unsigned effect = allowed && click
        ? (action.direction > 0 ? 1u : action.direction < 0 ? 2u : 0u)
        : 0u;
    const auto dx = static_cast<uint16_t>(static_cast<int32_t>(p.x) - target.left);
    const auto dy = static_cast<uint16_t>(static_cast<int32_t>(p.y) - target.top);
    return got.reason == action.reason &&
           static_cast<uint16_t>(got.relative_x) == dx &&
           static_cast<uint16_t>(got.relative_y) == dy &&
           got.buttons == (allowed ? p.buttons : 0) &&
           got.wheel == (allowed ? p.wheel : 0) &&
           got.allowed == allowed && got.reset_help == reset_help &&
           got.release_if_enabled == release && got.effect == effect;
}

inline bool button(Ja2RegionPlan plan, uint8_t enabled, uint8_t button_flag,
                   uint8_t callback, Ja2RegionButton got) {
    const bool dispatch = plan.allowed && enabled && button_flag && callback;
    return got.reason == (dispatch ? plan.reason : 0) &&
           got.effect == (dispatch && plan.effect <= 2u ? plan.effect : 0u);
}
} // namespace region_calls
