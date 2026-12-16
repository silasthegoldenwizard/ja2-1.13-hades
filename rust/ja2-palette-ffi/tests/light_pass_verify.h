#pragma once

#include <cstdint>

namespace light_pass_check {
namespace detail {
inline constexpr std::uint32_t active = 0x0001u;
inline constexpr std::uint32_t on     = 0x0002u;
inline constexpr std::uint32_t erase  = 0x0008u;
inline constexpr std::uint32_t redraw = 0x0010u;

inline constexpr std::uint8_t render_all = 0, pre = 1, post = 2;
inline constexpr std::uint8_t erase_dirty = 1, draw_dirty = 2;

inline constexpr std::int32_t edge(std::int16_t origin,
                                   std::int16_t offset) noexcept
{
    const auto sum = std::int32_t{origin} + std::int32_t{offset};
    // Die Summe liegt in [-65536, 65534]. Eine Korrektur genügt.
    return sum > 32767 ? sum - 65536 : sum < -32768 ? sum + 65536 : sum;
}
} // namespace detail

inline bool valid(Ja2LightPassInput input, Ja2LightPassResult observed) noexcept
{
    using namespace detail;

    if (input.reserved[0] || input.reserved[1] || input.reserved[2])
        return false;

    Ja2LightPassResult expected{};
    expected.ok = 1;
    expected.flags = input.flags;
    const bool lit = (input.flags & (active | on)) == (active | on);

    if (input.op == render_all) {
        if (input.cols || input.rows || input.x || input.y ||
            input.door_x || input.door_y || input.left || input.top ||
            input.right || input.bottom)
            return false;

        expected.flags &= ~erase;
        expected.copy_position = 1;
        expected.matched = 1;
        if (lit) {
            expected.effect = draw_dirty;
            expected.after_set = erase;
        }
    } else {
        if (input.op != pre && input.op != post)
            return false;
        if (!(input.flags & (input.op == pre ? active : redraw)))
            return false;

        const bool hit =
            input.door_x >= edge(input.x, input.left) &&
            input.door_x <= edge(input.x, input.right) &&
            input.door_y >= edge(input.y, input.top) &&
            input.door_y <= edge(input.y, input.bottom);
        const bool below_limits =
            std::int32_t{input.x} < input.cols &&
            std::int32_t{input.y} < input.rows;

        if (hit && input.op == pre && (input.flags & erase)) {
            expected.matched = 1;
            if (below_limits) {
                expected.effect = erase_dirty;
                expected.after_clear = erase;
                expected.after_set = redraw;
            } else {
                expected.flags = (input.flags & ~erase) | redraw;
            }
        } else if (hit && input.op == post) {
            expected.flags &= ~redraw;
            if (lit && below_limits) {
                expected.effect = draw_dirty;
                expected.after_set = erase;
                expected.matched = 1;
            }
        }
    }

    return observed.flags == expected.flags &&
           observed.after_clear == expected.after_clear &&
           observed.after_set == expected.after_set &&
           observed.effect == expected.effect &&
           observed.copy_position == expected.copy_position &&
           observed.matched == expected.matched &&
           observed.ok == expected.ok;
}
} // namespace light_pass_check
