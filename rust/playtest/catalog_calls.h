#pragma once

#include <algorithm>
#include <cstdint>

inline bool catalog_event(Ja2CatalogState state, uint8_t kind, uint8_t tag,
                          uint32_t used, uint32_t length, const Ja2CatalogStep& result)
{
    if (kind > 2 || tag > 8 || state.stage > 3 || used > 500) return false;
    const bool active = state.depth <= state.limit;
    unsigned action = 0, code = 0, bytes = 0;
    if (kind == 1) {
        if (active) bytes = std::min(length, 500u - used);
    } else if (kind == 0) {
        ++state.depth;
        if (active) {
            action = 1;
            if ((!state.stage && tag == 1) || (state.stage == 1 && tag == 2) ||
                (state.stage == 2 && tag >= 3)) {
                if (tag == 1) state.next = 100;
                if (tag == 2) action = 2;
                ++state.stage;
                ++state.limit;
            }
        }
    } else {
        if (!state.depth) return false;
        --state.depth;
        if (active) {
            if (!state.stage || !state.limit) return false;
            if (state.stage == 3) action = tag;
            if (state.stage == 2) {
                action = 9;
                code = state.next++;
            }
            --state.stage;
            --state.limit;
        }
    }
    const auto& reported = result.state;
    return reported.depth == state.depth && reported.limit == state.limit &&
           reported.stage == state.stage && reported.next == state.next &&
           result.action == action && result.code == code && result.amount == bytes;
}
