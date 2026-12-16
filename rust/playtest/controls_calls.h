#pragma once

#include <cstdint>

namespace controls_calls {
inline bool sort(uint8_t key, uint8_t upward, int32_t reason, const Ja2SortAction& action)
{
    if (key > 3 || (reason & 9) != 8)
        return action.key == 255 && action.upward == upward && !action.early;
    return action.key == key && action.upward == (key == 3 ? upward : !upward) &&
           action.early == (key == 0 || key == 2);
}

inline uint8_t pointer(uint8_t kind, int32_t reason, uint8_t display)
{
    if ((reason & 1) || (display && kind < 2)) return 0;
    switch (kind) {
        case 0: return (reason & 8) ? 1 : (reason & 32) ? 2 : 0;
        case 1: return reason == 2 ? 3 : reason == 64 ? 4 : 0;
        case 2: return (reason & 8) ? 5 : (reason & 32) ? 2 : 0;
        case 3: return (reason & 8) ? 2 : 0;
        default: return 0;
    }
}

inline bool button(uint8_t policy, uint8_t enabled, uint8_t pressed, int32_t reason, const Ja2MailPress& result)
{
    bool fire = false;
    if (enabled && policy <= 2) {
        if ((reason & 4) || (policy == 1 && (reason & 16))) pressed = 1;
        else if ((reason & 8) || (policy == 1 && (reason & 32))) {
            fire = pressed || policy == 2;
            pressed = 0;
        }
    }
    return result.pressed == pressed && result.fire == fire;
}

inline bool page(int32_t current, int32_t total, uint8_t last, uint8_t forward, const Ja2MailTurn& result)
{
    if (!forward) return result.page == current - (current > 0) && result.repaint == 1;
    const auto remaining = int64_t(total) - current - 1;
    return result.page == current + (!last && remaining > 1) && result.repaint == (remaining > 0);
}
}
