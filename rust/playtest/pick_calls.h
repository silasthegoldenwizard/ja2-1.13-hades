#pragma once
#include <cstddef>
#include <cstdint>

namespace pick_calls {
inline bool search(std::size_t start, std::size_t count,
                   std::int16_t x, std::int16_t y, std::uint8_t mode,
                   Ja2InputReader read, Ja2InputPick got) {
    const auto matches = [&](std::size_t index, std::uint32_t cursor,
                             std::uint32_t action) {
        return got.index == index && got.cursor == cursor && got.action == action;
    };

    if (mode > 1 || !read || start >= count)
        return matches(count, 0, 0);

    for (std::size_t i = start; i < count; ++i) {
        const auto row = read(i);
        const bool hit = row.left <= x && x <= row.right &&
                         row.top <= y && y <= row.bottom;
        if (mode == 0) {
            if ((row.flags & 0x840u) && hit)
                return matches(i, 0, 1);
            continue;
        }
        if ((row.flags & 0x42u) != 0x42u || (i != start && !hit))
            continue;

        const auto value = static_cast<std::uint16_t>(row.cursor);
        if (value != 65534u)
            return matches(i, value, 3);
        if (i != start)
            return matches(i, 0, 2);
    }
    return matches(count, 0, 0);
}

inline bool notice(std::uint32_t flags, std::uint8_t phase,
                   std::uint8_t trigger, std::int32_t got) {
    if (!trigger || (flags & 0x44u) != 0x44u)
        return got == 0;
    switch (phase) {
        case 0: return got == 64;
        case 1: return got == 128;
        case 2: return got == 2;
        default: return got == 0;
    }
}

inline bool cursor(std::uint32_t flags, std::uint16_t previous,
                   std::uint16_t requested, Ja2InputCursor got) {
    constexpr std::uint32_t set_cursor = 2u;
    const bool set = requested != 65534u;
    const std::uint32_t next = set ? flags | set_cursor : flags & ~set_cursor;
    const auto changed = static_cast<std::uint8_t>(next != flags || previous != requested);
    const auto apply = static_cast<std::uint8_t>(changed && set && (flags & 1u));
    return got.flags == next && got.changed == changed &&
           got.apply == apply && got.cursor == requested;
}
}
