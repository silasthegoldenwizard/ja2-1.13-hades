#pragma once
#include <cstdint>

namespace iso_calls {
namespace detail {
constexpr std::int16_t wrap16(std::int64_t n) noexcept {
    const std::int32_t u = static_cast<std::uint16_t>(n);
    return static_cast<std::int16_t>(u < 32768 ? u : u - 65536);
}

constexpr std::int32_t wrap32(std::int64_t n) noexcept {
    const std::int64_t u = static_cast<std::uint32_t>(n);
    return static_cast<std::int32_t>(u < 2147483648LL ? u : u - 4294967296LL);
}

constexpr std::int32_t half(std::int16_t lo, std::int16_t hi) noexcept {
    return (std::int32_t{hi} - lo) / 2;
}

constexpr bool equal(Ja2ScrollPoint a, Ja2ScrollPoint b) noexcept {
    return a.x == b.x && a.y == b.y;
}

constexpr Ja2ScrollPoint project(std::int16_t x, std::int16_t y) noexcept {
    return {wrap16(2 * (std::int32_t{x} - y)), wrap16(std::int32_t{x} + y)};
}

constexpr Ja2IsoSample read(Ja2IsoView view, Ja2ScrollPoint screen,
                            std::uint8_t mode, std::uint8_t aliases) noexcept {
    if (mode >= 2) return {};
    const std::int32_t sx = wrap16(std::int32_t{screen.x} - half(view.start.x, view.end.x));
    const std::int32_t sy = wrap16(std::int32_t{screen.y} - half(view.start.y, view.end.y)
                                   + (mode == 1 ? 10 : 0));
    const Ja2ScrollPoint world{
        wrap16((sx + 2 * sy + 2) / 4 + view.center.x),
        wrap16((2 * sy - sx + 2) / 4 + view.center.y)
    };
    if (mode == 1 &&
        (world.x < 0 || world.y < 0 ||
         world.x >= std::int64_t{view.rows} * 10 ||
         world.y >= std::int64_t{view.cols} * 10)) return {};

    const Ja2ScrollPoint cell{wrap16(world.x / 10), wrap16(world.y / 10)};
    const auto rx = wrap16(world.x - 10 * ((aliases & 1) ? cell.y : cell.x));
    const auto ry = wrap16(world.y - 10 * ((aliases & 2) ? rx : cell.y));
    const auto grid = cell.y < 0 || cell.y >= view.rows || cell.x < 0 || cell.x >= view.cols
        ? -1 : wrap32(std::int64_t{cell.y} * view.cols + cell.x);
    return {world, cell, {rx, ry},
            {wrap16(cell.x * 10 + 5), wrap16(cell.y * 10 + 5)},
            grid, 1, 0, 0};
}
}

constexpr bool sample(Ja2IsoView view, Ja2ScrollPoint screen, std::uint8_t mode,
                      std::uint8_t aliases, Ja2IsoSample observed) noexcept {
    const auto e = detail::read(view, screen, mode, aliases);
    return detail::equal(e.world, observed.world) && detail::equal(e.cell, observed.cell)
        && detail::equal(e.rest, observed.rest) && detail::equal(e.center, observed.center)
        && e.grid == observed.grid && e.valid == observed.valid
        && e.reserved0 == observed.reserved0 && e.reserved1 == observed.reserved1;
}

constexpr bool map(Ja2IsoView view, Ja2ScrollPoint screen, std::uint8_t inside,
                   std::uint32_t frame, std::uint32_t old, std::int32_t cached,
                   std::uint32_t refresh, Ja2IsoCache observed) noexcept {
    if (observed.frame != frame || observed.reserved != 0) return false;
    if (old == frame && refresh == 0)
        return observed.position == cached && observed.valid == (cached != 0)
            && observed.hit == 1;
    const auto e = detail::read(view, screen, inside != 0 ? 1 : 2, 0);
    return observed.position == e.grid && observed.valid == e.valid && observed.hit == 0;
}

constexpr bool relative(Ja2ScrollPoint cell, Ja2ScrollPoint start, Ja2ScrollPoint end,
                        Ja2ScrollPoint center, std::uint8_t overlap,
                        Ja2ScrollPoint observed) noexcept {
    const auto p = detail::project(detail::wrap16(std::int32_t{cell.x} - center.x),
                                   detail::wrap16(std::int32_t{cell.y} - center.y));
    const auto x = detail::wrap16(p.x + detail::half(start.x, end.x));
    const auto y = detail::wrap16(p.y + detail::half(overlap == 1 ? x : start.y,
                                                     overlap == 2 ? x : end.y));
    return detail::equal({x, y}, observed);
}

constexpr bool absolute(std::int32_t x, std::int32_t y, Ja2ScrollPoint world,
                        Ja2ScrollPoint offset, Ja2ScrollPoint origin, std::uint8_t overlap,
                        Ja2ScrollPoint observed) noexcept {
    const auto p = detail::project(detail::wrap16(std::int64_t{x} * 10 - world.x),
                                   detail::wrap16(std::int64_t{y} * 10 - world.y));
    const auto sx = detail::wrap16(std::int32_t{p.x} + offset.x - origin.x);
    const auto sy = detail::wrap16(std::int32_t{p.y} + (overlap == 1 ? sx : offset.y)
                                    - (overlap == 2 ? sx : origin.y));
    return detail::equal({sx, sy}, observed);
}

constexpr bool inverse(Ja2ScrollPoint screen, Ja2ScrollPoint world, Ja2ScrollPoint offset,
                       Ja2ScrollPoint origin, Ja2IsoWide observed) noexcept {
    const std::int32_t sx = detail::wrap16(std::int32_t{screen.x} - offset.x + origin.x);
    const std::int32_t sy = detail::wrap16(std::int32_t{screen.y} - offset.y + origin.y);
    return observed.x == (sx + 2 * sy) / 4 + world.x
        && observed.y == (2 * sy - sx) / 4 + world.y;
}
}
