#pragma once

#include <cstdint>
#include <vector>

namespace inbox_calls {
static std::vector<int32_t> messages;
static int32_t last = -1;

inline bool clear(int32_t result) {
    messages.clear();
    last = -1;
    return result == last;
}

inline bool add(int32_t id, int32_t result) {
    last = static_cast<int32_t>(messages.size() / 18);
    if (id != -1) messages.push_back(id);
    return result == last;
}

inline bool page(int32_t current, uint8_t hit, const Ja2InboxPage& result) {
    int32_t index = current;
    if (last == -1) index = -1;
    else if (current < 0 || current > last) index = hit ? last : 0;
    if (result.index != index) return false;
    for (unsigned row = 0; row < 18; ++row) {
        const auto offset = index < 0 ? messages.size() : std::size_t(index) * 18 + row;
        if (result.ids[row] != (offset < messages.size() ? messages[offset] : -1))
            return false;
    }
    return true;
}

inline bool step(int32_t current, uint8_t op, int32_t result) {
    if (op == 0 && current > last) current = last;
    else if (op == 1 && current < last) ++current;
    else if (op == 2 && current > 0) --current;
    return result == current;
}
}
