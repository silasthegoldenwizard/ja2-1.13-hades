#pragma once
#include <cstdint>

namespace camera_calls {
namespace detail {
constexpr std::int16_t narrow(std::int32_t value) noexcept {
    const auto bits = static_cast<std::uint16_t>(value);
    return static_cast<std::int16_t>(bits < 32768 ? bits : bits - 65536);
}

constexpr Ja2ScrollPoint point(std::int32_t x, std::int32_t y) noexcept {
    return {narrow(x), narrow(y)};
}

constexpr bool equal(Ja2ScrollPoint a, Ja2ScrollPoint b) noexcept {
    return a.x == b.x && a.y == b.y;
}

constexpr Ja2ScrollPoint snap(Ja2ScrollPoint p) noexcept {
    return point(p.x / 10 * 10 + 5, p.y / 10 * 10 + 5);
}

constexpr Ja2ScrollPoint half_view(Ja2ScrollPoint start, Ja2ScrollPoint end) noexcept {
    return point((end.x - start.x) / 2, (end.y - start.y) / 2);
}

constexpr int direction(double angle, double quarter, int negative, int upper) noexcept {
    return angle < 0 ? negative : angle > quarter ? upper : 0;
}

constexpr std::int16_t quantize(std::int32_t render, std::int32_t offset,
                                std::int32_t half, std::int32_t step) noexcept {
    const std::int32_t adjusted = narrow(narrow(render + offset) - half);
    const std::int32_t steps = adjusted / step;
    return narrow(narrow(steps * step) + half);
}
}

constexpr bool geometry(Ja2ScrollPoint requested, Ja2ScrollPoint world,
                        Ja2ScrollPoint offset, Ja2ScrollPoint start,
                        Ja2ScrollPoint end, Ja2CameraFrame observed) noexcept {
    const auto center = detail::snap(requested);
    const auto dist = detail::point(center.x - world.x, center.y - world.y);
    const auto projected = detail::point(2 * (dist.x - dist.y), dist.x + dist.y);
    const auto shifted = detail::point(projected.x + offset.x, projected.y + offset.y);
    const auto screen = detail::point(shifted.x, shifted.y - 10);
    const auto half = detail::half_view(start, end);
    return detail::equal(observed.center, center) &&
           detail::equal(observed.screen, screen) &&
           detail::equal(observed.half, half) &&
           detail::equal(observed.tl, detail::point(screen.x - half.x, screen.y - half.y)) &&
           detail::equal(observed.br, detail::point(screen.x + half.x, screen.y + half.y));
}

constexpr bool dialog(std::uint8_t dialog, Ja2ScrollPoint tl, Ja2ScrollPoint br,
                      Ja2ScrollPoint size, std::uint8_t observed) noexcept {
    return observed == (dialog == 1 &&
        (std::int32_t{br.x} - tl.x > size.x || std::int32_t{br.y} - tl.y > size.y));
}

constexpr bool limits(Ja2CameraFrame frame, Ja2CameraAngles angles,
                      Ja2ScrollPoint origin, Ja2ScrollPoint opposite,
                      Ja2ScrollPoint cursor, std::uint16_t width, std::uint16_t height,
                      std::uint8_t force, std::uint8_t editor,
                      Ja2CameraChoice observed) noexcept {
    constexpr int up = 1, down = 2, right = 4, left = 8;
    const int out = detail::direction(angles.tl, angles.quarter, left, up) |
                    detail::direction(angles.tr, angles.quarter, right, up) |
                    detail::direction(angles.bl, angles.quarter, left, down) |
                    detail::direction(angles.br, angles.quarter, right, down);
    Ja2ScrollPoint corrections[4]{};
    int count = 0;
    int exits = 0;
    bool good = out == 0 || editor != 0;
    if (!good && force != 0) {
        const auto s = frame.screen;
        const auto h = frame.half;
        if (out & right)
            corrections[count++] = detail::point(opposite.x - h.x, s.y);
        if (out & up)
            corrections[count++] = detail::point(s.x, origin.y + h.y);
        if (out & down)
            corrections[count++] = detail::point(s.x, opposite.y - h.y - 50);
        if (out & left)
            corrections[count++] = detail::point(origin.x + h.x, s.y);
        good = count != 0;
    } else if (!good) {
        if ((out & right) && cursor.x >= std::int32_t{width} - 1) exits |= right;
        if ((out & left) && cursor.x == 0) exits |= left;
        if ((out & up) && cursor.y == 0) exits |= up;
        if ((out & down) && cursor.y >= std::int32_t{height} - 1) exits |= down;
    }
    if (observed.count != count || observed.exits != exits ||
        observed.good != good || observed.reserved != 0)
        return false;
    for (int i = 0; i < 4; ++i)
        if (!detail::equal(observed.corrections[i], corrections[i]))
            return false;
    return true;
}

constexpr bool correct(Ja2ScrollPoint render, Ja2ScrollPoint start, Ja2ScrollPoint end,
                       std::uint8_t step_x, std::uint8_t step_y,
                       Ja2ScrollPoint observed) noexcept {
    if (step_x == 0 || step_y == 0)
        return detail::equal(observed, {});
    const auto half = detail::half_view(start, end);
    return detail::equal(observed, {detail::quantize(render.x, 0, half.x, step_x),
                                    detail::quantize(render.y, 10, half.y, step_y)});
}

constexpr bool commit(Ja2CameraFrame frame, Ja2ScrollPoint candidate,
                      Ja2ScrollPoint origin, Ja2CameraCommit observed) noexcept {
    return detail::equal(observed.center, detail::snap(candidate)) &&
           detail::equal(observed.tl, detail::point(frame.tl.x - origin.x,
                                                    frame.tl.y - origin.y)) &&
           detail::equal(observed.br, detail::point(frame.br.x - origin.x,
                                                    frame.br.y - origin.y));
}
}
