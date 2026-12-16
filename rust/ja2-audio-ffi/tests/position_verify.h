#pragma once
#include "ja2_audio.h"
#include <cstdint>

namespace position_check {
inline bool slots(std::uint32_t operation, std::uint32_t count, std::uint32_t occupied, Ja2AudioSlots result) {
    std::int32_t index = -1;
    unsigned enabled = 0;
    if (count <= 10) {
        if (operation == 0) {
            unsigned i = 0;
            while (i < count && (occupied & (1u << i))) ++i;
            if (i < 10) {
                index = static_cast<std::int32_t>(i);
                if (i == count) ++count;
            }
        } else if (operation == 1) {
            for (unsigned i = count; i; --i) {
                if (occupied & (1u << (i - 1))) {
                    count = i;
                    break;
                }
            }
        } else if (operation == 2) enabled = 1;
    }
    return result.count == count && result.index == index && result.enabled == enabled;
}

inline bool emitter(std::uint32_t operation, Ja2AudioEmitter state, std::int32_t value, Ja2AudioEmitterStep result) {
    unsigned action = 0;
    std::int32_t output = 0;
    if (operation == 0) {
        action = 1;
        output = !state.enabled;
    } else if (state.allocated) {
        if (operation == 1) {
            action = state.id == UINT32_MAX ? 2 : 3;
            if (action == 3) output = static_cast<std::int32_t>(state.id);
        } else if (operation == 2) {
            action = 4;
            output = value;
        } else if (operation == 3 && state.inactive) {
            action = state.track == 5001 ? 5 : 6;
            if (action == 6) output = static_cast<std::int32_t>(state.track);
        } else if (state.id != UINT32_MAX && !state.inactive) {
            if (operation == 4) action = 7;
            if (operation == 5) {
                action = 8;
                output = static_cast<std::int8_t>(value);
                if ((state.flags & 1) && state.hidden && output > 10) output = 10;
                if ((state.flags & 2) && output < 5) output = 5;
            }
        }
    }
    return result.action == action && result.value == output;
}
}
