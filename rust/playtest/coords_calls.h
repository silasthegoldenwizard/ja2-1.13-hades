#pragma once
#include <cstdint>
#include <limits>
#include <cmath>

namespace coords_calls {
namespace detail {
template<class T>
inline bool fits_i32(T v) {
    return v >= static_cast<T>(std::numeric_limits<std::int32_t>::min()) &&
           v <= static_cast<T>(std::numeric_limits<std::int32_t>::max());
}

inline bool same(double observed, double expected) {
    return std::isfinite(observed) && observed == expected &&
           (expected != 0.0 || std::signbit(observed) == std::signbit(expected));
}

inline double clamp(double v, double lo, double hi) {
    return v < lo ? lo : hi < v ? hi : v;
}

inline std::int32_t point_coord(double v) {
    return static_cast<std::int32_t>(clamp(
        std::floor(v), std::numeric_limits<std::int16_t>::min(),
        std::numeric_limits<std::int16_t>::max()));
}
}

inline bool window(std::uint8_t kind, Ja2InputWindow info, std::uint8_t active,
                   std::uint8_t terminal, std::uint32_t x, std::uint32_t y,
                   Ja2InputWindowPlan observed) {
    Ja2InputWindowPlan expected{};
    const bool bound = info.id == info.bound;
    switch (kind) {
    case 0:
        if (info.width < 1 || info.width > 32768 ||
            info.height < 1 || info.height > 32768)
            break;
        if (active != 0) {
            if (bound && terminal == 0)
                expected.status = 2;
        } else {
            expected.status = 1;
            expected.center_x = static_cast<std::int16_t>(info.width / 2);
            expected.center_y = static_cast<std::int16_t>(info.height / 2);
        }
        break;
    case 1:
    case 2:
        if (bound && info.window_width > 0 && info.window_height > 0)
            expected.status = 1;
        break;
    case 3:
        if (bound && x < static_cast<std::uint32_t>(info.width) &&
            y < static_cast<std::uint32_t>(info.height)) {
            expected.status = 1;
            expected.x = static_cast<double>(x) + 0.5;
            expected.y = static_cast<double>(y) + 0.5;
        }
        break;
    default:
        break;
    }
    return observed.status == expected.status &&
           observed.center_x == expected.center_x && observed.center_y == expected.center_y &&
           detail::same(observed.x, expected.x) && detail::same(observed.y, expected.y);
}

inline bool project(std::uint8_t kind, Ja2WindowRect rect, double x, double y,
                    Ja2WindowProjection observed) {
    Ja2WindowProjection expected{};
    if (kind == 0 && std::isfinite(x) && std::isfinite(y)) {
        expected.x = x;
        expected.y = y;
        expected.ok = 1;
    } else if (kind == 2 ||
               (kind == 1 && std::isfinite(x) && std::isfinite(y) &&
                rect.width > 0 && rect.height > 0)) {
        const auto right = static_cast<std::int64_t>(rect.x) + rect.width;
        const auto bottom = static_cast<std::int64_t>(rect.y) + rect.height;
        if (detail::fits_i32(right) && detail::fits_i32(bottom)) {
            expected.ok = 1;
            if (kind == 2) {
                expected.x = rect.x;
                expected.y = rect.y;
                expected.right = static_cast<double>(right);
                expected.bottom = static_cast<double>(bottom);
            } else {
                expected.x = detail::clamp(x, rect.x, static_cast<double>(right - 1));
                expected.y = detail::clamp(y, rect.y, static_cast<double>(bottom - 1));
            }
        }
    }
    return observed.ok == expected.ok && observed.reserved == 0 &&
           detail::same(observed.x, expected.x) && detail::same(observed.y, expected.y) &&
           detail::same(observed.right, expected.right) &&
           detail::same(observed.bottom, expected.bottom);
}

inline bool logical(std::uint8_t kind, double left, double top, double right,
                    double bottom, Ja2LogicalCoords observed) {
    Ja2LogicalCoords expected{};
    if (kind == 0 && std::isfinite(left) && std::isfinite(top)) {
        expected.clip.left = detail::point_coord(left);
        expected.clip.top = detail::point_coord(top);
        expected.ok = 1;
    } else if (kind == 1 && std::isfinite(left) && std::isfinite(top) &&
               std::isfinite(right) && std::isfinite(bottom)) {
        const double l = std::floor(left), t = std::floor(top);
        const double r = std::ceil(right), b = std::ceil(bottom);
        if (detail::fits_i32(l) && detail::fits_i32(t) &&
            detail::fits_i32(r) && detail::fits_i32(b)) {
            expected.clip.left = static_cast<std::int32_t>(l);
            expected.clip.top = static_cast<std::int32_t>(t);
            expected.clip.right = static_cast<std::int32_t>(r);
            expected.clip.bottom = static_cast<std::int32_t>(b);
            expected.ok = 1;
        }
    }
    return observed.ok == expected.ok &&
           observed.clip.left == expected.clip.left && observed.clip.top == expected.clip.top &&
           observed.clip.right == expected.clip.right && observed.clip.bottom == expected.clip.bottom;
}
}
