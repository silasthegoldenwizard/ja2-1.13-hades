#pragma once

#include <cstdint>

namespace paper_calls {
inline bool height(uint8_t mode, int32_t at, int32_t size, int32_t page, uint16_t height, int32_t actual)
{
    const int64_t end = static_cast<int64_t>(at) + height;
    const int64_t start = static_cast<int64_t>(page) * size;
    if (mode == 0) return actual == (end >= start + size);
    if (mode == 1) return actual == (end <= start);
    return mode == 2 && actual == end;
}

inline bool adjust(Ja2PaperCursor state, int32_t row, int32_t width, int32_t delta,
                   int32_t limit, Ja2PaperCursor actual)
{
    int64_t y = state.y;
    if (!state.pending && state.row == row) {
        state.width = static_cast<uint16_t>(width);
        y = delta != limit ? y + delta : y ? limit : 0;
    }
    return actual.page == state.page && actual.row == state.row && actual.y == y &&
           actual.width == state.width && actual.pending == state.pending;
}

inline bool measure(Ja2PaperCursor state, uint16_t height, int32_t limit, uint16_t base,
                    uint8_t strict, Ja2PaperCursor actual)
{
    const int64_t end = static_cast<int64_t>(state.y) + height;
    const bool consume = state.pending != 0;
    const bool advance = !consume && (strict ? end >= limit : end > limit);
    const bool retry = !consume && !advance;
    return actual.page == static_cast<int64_t>(state.page) + advance &&
           actual.row == static_cast<int64_t>(state.row) + consume &&
           actual.width == (retry ? state.width : base) && actual.pending == retry &&
           actual.y == (advance ? 0 : consume ? end : state.y);
}
}
