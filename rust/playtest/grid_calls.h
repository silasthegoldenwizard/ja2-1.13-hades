#pragma once
#include <cstdint>
#include <cmath>

namespace grid_calls {
namespace detail {
inline constexpr std::int64_t signed_wrap(std::int64_t value, std::int64_t period) noexcept {
    auto residue = value % period;
    if (residue < 0) residue += period;
    return residue < period / 2 ? residue : residue - period;
}

inline constexpr std::int16_t narrow16(std::int64_t value) noexcept {
    return static_cast<std::int16_t>(signed_wrap(value, 65536));
}

inline constexpr std::int64_t magnitude(std::int64_t value) noexcept {
    return value < 0 ? -value : value;
}

inline bool blocked(std::int32_t old, std::int32_t proposed,
                    std::int32_t cols, std::int32_t rows) noexcept {
    if (cols <= 0) return true;
    const auto size = std::int64_t{cols} * rows;
    const auto bottom = size - cols;
    const auto right = cols - 1;
    const auto from = old % cols;
    if (from != 0 && from != right && old > cols && old < bottom) return false;
    if (proposed < 0) return true;
    const auto to = proposed % cols;
    return (from == 0 && to == right) || (from == right && to == 0) ||
           (old >= bottom && proposed >= size);
}

inline Ja2ScrollPoint coordinates(std::int32_t position, std::int32_t cols) noexcept {
    return {narrow16(position % cols), narrow16(position / cols)};
}

inline std::int16_t direction(std::int16_t origin, std::int16_t dest,
                              std::int32_t period) noexcept {
    const auto gap = magnitude(std::int64_t{dest} - origin);
    if (gap == 0) return 0;
    if (gap == period / 2) return 1;
    const bool reverse = narrow16(gap) > narrow16(period - gap);
    return (dest > origin) != reverse ? 1 : -1;
}
}

inline bool bounds(std::int32_t old, std::int32_t proposed, std::int32_t cols,
                   std::int32_t rows, std::int32_t observed) noexcept {
    return observed == static_cast<std::int32_t>(detail::blocked(old, proposed, cols, rows));
}

inline bool step(std::int32_t old, std::int16_t increment, std::int32_t cols,
                 std::int32_t rows, std::int32_t observed) noexcept {
    const auto proposed = static_cast<std::int32_t>(
        detail::signed_wrap(std::int64_t{old} + increment, std::int64_t{1} << 32));
    return observed == (detail::blocked(old, proposed, cols, rows) ? old : proposed);
}

inline bool index(std::uint8_t direction, std::uint8_t observed) noexcept {
    return observed == (direction < 8 ? direction : 0);
}

inline bool grid(std::int32_t position, std::int32_t cols, std::uint8_t kind,
                 std::uint8_t shared, Ja2ScrollPoint observed) noexcept {
    if (cols <= 0 || kind > 2) return observed.x == 0 && observed.y == 0;
    const auto cell = detail::coordinates(position, cols);
    if (kind == 0) return observed.x == cell.x && observed.y == cell.y;
    const auto offset = kind == 2 ? 5 : 0;
    const auto scaled_x = detail::narrow16(10 * std::int64_t{cell.x} + offset);
    const auto y = shared ? scaled_x : detail::narrow16(10 * std::int64_t{cell.y} + offset);
    const auto x = shared ? detail::narrow16(10 * std::int64_t{y} + offset) : scaled_x;
    return observed.x == x && observed.y == y;
}

inline bool distance(std::int32_t origin, std::int32_t dest, std::int32_t cols,
                     std::int32_t rows, std::uint8_t kind, std::int32_t observed) noexcept {
    if (cols <= 0 || kind > 4 || (kind != 0 && rows <= 0)) return observed == 0;
    if (kind == 0) {
        const auto a = detail::coordinates(origin, cols);
        const auto b = detail::coordinates(dest, cols);
        const auto dx = std::int64_t{b.x} - a.x;
        const auto dy = std::int64_t{b.y} - a.y;
        const auto whole = static_cast<std::int32_t>(std::sqrt(static_cast<double>(dx * dx + dy * dy)));
        return observed == whole * 10;
    }
    const auto dy = std::int64_t{origin / cols} - dest / cols;
    const auto dx = std::int64_t{origin % rows} - dest % rows;
    if (kind <= 2) {
        const std::int64_t x = detail::narrow16(dx);
        const std::int64_t y = detail::narrow16(dy);
        const auto square = x * x + y * y;
        const auto result = kind == 1
            ? static_cast<std::int64_t>(std::sqrt(static_cast<double>(square))) : square;
        return observed == detail::narrow16(result);
    }
    const auto x = detail::narrow16(detail::magnitude(dx));
    const auto y = detail::narrow16(detail::magnitude(dy));
    return observed == (kind == 3 ? (x > y ? x : y) : detail::narrow16(std::int64_t{x} + y));
}

inline bool turn(std::int16_t origin, std::int16_t dest, std::uint8_t extended,
                 std::int16_t observed) noexcept {
    return observed == detail::direction(origin, dest, extended ? 32 : 8);
}

inline bool turns(std::int8_t origin, std::int8_t dest, std::int8_t observed) noexcept {
    if (dest < 0 || dest > 7) return observed == 0;
    const int delta = detail::direction(origin, dest, 8);
    const int next = static_cast<int>(origin) + delta;
    const int first = next > 7 ? 0 : next < 0 ? 7 : next;
    return observed == (8 + delta * (static_cast<int>(dest) - first)) % 8;
}
}
