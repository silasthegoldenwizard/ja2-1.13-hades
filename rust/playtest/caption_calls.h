#pragma once
#include <cstdint>
#include <cstddef>

namespace caption_calls {

inline bool ink(std::uint32_t flags, std::uint8_t hover,
                Ja2CaptionColors colors, Ja2CaptionInk r) {
    const bool hot = (flags & 1u) != 0 && hover != 0;
    const bool down = (flags & 2u) != 0;
    const auto override_color = [hot, down](std::int16_t h, std::int16_t d) {
        return hot && h != -1 ? h : down ? d : std::int16_t{-1};
    };
    const auto fore = override_color(colors.hover_fore, colors.down_fore);
    const auto shadow = override_color(colors.hover_shadow, colors.down_shadow);
    const bool change_fore = fore != -1;
    const bool change_shadow = shadow != -1;
    const bool rgb = !change_shadow && (flags & 65536u) != 0;

    return r.fore == (change_fore ? fore : colors.fore) &&
           r.shadow == (change_shadow ? shadow : colors.shadow) &&
           r.change_fore == change_fore && r.change_shadow == change_shadow &&
           r.rgb == rgb && r.rgb_shadow == (rgb && colors.shadow < 1);
}

inline bool wrap(Ja2WrapScan state, std::size_t remaining, std::uint32_t code,
                 std::int16_t limit, std::uint8_t measured, std::int16_t advance,
                 Ja2WrapStep r) {
    const auto cursor = state.cursor;
    if (remaining == 0 || cursor > remaining ||
        (state.space != 0 && state.space >= cursor) ||
        ((cursor == remaining) != (code == 0))) {
        return false;
    }

    std::size_t end = 0, next = 0;
    std::uint8_t action;
    if (code == 0) {
        action = 3;
        end = next = cursor;
    } else if (code == 177 || code == 10) {
        action = 3;
        end = cursor;
        next = cursor + 1;
    } else if (measured == 0) {
        action = 1;
    } else {
        const auto sum = static_cast<std::int64_t>(state.used) + advance;
        if (sum < INT32_MIN) return false;

        const auto space = code == 32 && cursor != 0 ? cursor : state.space;
        if (sum > limit && cursor != 0) {
            action = 3;
            end = space != 0 ? space : cursor;
            next = space != 0 ? space + 1 : cursor;
        } else {
            if (sum > INT32_MAX) return false;
            action = 2;
            state.cursor = cursor + 1;
            state.space = space;
            state.used = static_cast<std::int32_t>(sum);
        }
    }

    return r.action == action && r.end == end && r.next == next &&
           r.scan.cursor == state.cursor && r.scan.space == state.space &&
           r.scan.used == state.used;
}

}
