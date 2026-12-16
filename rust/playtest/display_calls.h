#pragma once
#include <cstdint>

namespace display_calls {
extern "C" {
inline std::uint64_t display_trace_event(void*, std::uint8_t, std::int32_t,
    std::int32_t, std::int32_t, std::int32_t) noexcept;
}

class Trace {
    enum : int { bad = -1, done = 0 };
    Ja2DisplayHost original_;
    std::uint16_t width_, height_, left_, right_, y_, spacing_ = 0;
    std::uint64_t rows_ = 0;
    std::uint8_t index_ = 0, color_ = 0;
    int next_ = JA2_DISPLAY_CLIP;
    bool forwarding_ = false;

    bool step(std::uint8_t op, std::int32_t a, std::int32_t b,
              std::int32_t c, std::int32_t d, std::uint64_t r) noexcept {
        if (next_ <= done || op != next_ || r == JA2_DISPLAY_ERROR)
            return false;
        const auto args = [&](std::int32_t p = 0, std::int32_t q = 0,
                              std::int32_t s = 0, std::int32_t t = 0) noexcept {
            return a == p && b == q && c == s && d == t;
        };
        switch (op) {
        case JA2_DISPLAY_CLIP: {
            const auto top = std::int32_t{height_} - 114;
            next_ = JA2_DISPLAY_SETUP;
            return !r && args(std::int32_t{left_} + 17, top, right_, top + 101);
        }
        case JA2_DISPLAY_SETUP:
            if (!args() || (r >> 24)) return false;
            index_ = static_cast<std::uint8_t>(r);
            spacing_ = static_cast<std::uint16_t>(r >> 8);
            next_ = JA2_DISPLAY_BOUNDS;
            return true;
        case JA2_DISPLAY_BOUNDS: {
            const auto printed = static_cast<std::uint8_t>(rows_);
            if (!args(printed)) return false;
            const auto limit = static_cast<std::uint32_t>(r);
            const auto end = r >> 32;
            if (limit > INT32_MAX || printed >= limit) {
                next_ = JA2_DISPLAY_RESET;
                return end == 0;
            }
            if (end > 255) return false;
            next_ = index_ == end ? JA2_DISPLAY_RESET : JA2_DISPLAY_COLOR;
            return true;
        }
        case JA2_DISPLAY_COLOR:
            if (!args(index_)) return false;
            if (r == JA2_DISPLAY_EMPTY) {
                next_ = JA2_DISPLAY_RESET;
                return true;
            }
            if (r > 65535) return false;
            color_ = static_cast<std::uint8_t>(r);
            next_ = JA2_DISPLAY_DRAW;
            return true;
        case JA2_DISPLAY_DRAW: {
            const auto y = std::int32_t{y_} - (y_ >= 32768 ? 65536 : 0);
            if (r || !args(index_, std::int32_t{left_} + 20, y, color_))
                return false;
            y_ = static_cast<std::uint16_t>(std::uint32_t{y_} + spacing_);
            index_ = static_cast<std::uint8_t>(index_ + 1u);
            next_ = JA2_DISPLAY_BOUNDS;
            return true;
        }
        case JA2_DISPLAY_RESET:
            next_ = done;
            return !r && args(0, 0, width_, height_);
        default:
            return false;
        }
    }

    friend std::uint64_t display_trace_event(void*, std::uint8_t, std::int32_t,
        std::int32_t, std::int32_t, std::int32_t) noexcept;

public:
    Trace(std::uint16_t width, std::uint16_t height, std::int32_t interface_width,
          std::uint8_t wide, Ja2DisplayHost host) noexcept
        : original_(host), width_(width), height_(height),
          left_(wide ? 0 : static_cast<std::uint16_t>(
              (std::int64_t{width} - interface_width) / 2)),
          right_(wide ? 705 : static_cast<std::uint16_t>(
              std::int64_t{left_} + interface_width - 330)),
          y_(static_cast<std::uint16_t>(std::int32_t{height} - 103)) {}

    Trace(const Trace&) = delete;
    Trace& operator=(const Trace&) = delete;

    Ja2DisplayHost host() noexcept {
        if (!original_.context || !original_.event) return original_;
        return {this, &display_trace_event};
    }
    std::uint64_t rows() const noexcept { return rows_; }
    bool matches(std::uint16_t result) const noexcept {
        return !forwarding_ && next_ == done &&
               result == static_cast<std::uint8_t>(rows_) + 1u;
    }
};

extern "C" {
inline std::uint64_t display_trace_event(void* context, std::uint8_t op,
    std::int32_t a, std::int32_t b, std::int32_t c, std::int32_t d) noexcept {
    auto& view = *static_cast<Trace*>(context);
    if (!view.original_.event) {
        view.next_ = Trace::bad;
        return JA2_DISPLAY_ERROR;
    }
    if (op == JA2_DISPLAY_DRAW) ++view.rows_;
    const bool nested = view.forwarding_;
    if (nested) view.next_ = Trace::bad;
    view.forwarding_ = true;
    std::uint64_t reply = JA2_DISPLAY_ERROR;
    try {
        reply = view.original_.event(view.original_.context, op, a, b, c, d);
    } catch (...) {
        view.next_ = Trace::bad;
    }
    view.forwarding_ = nested;
    if (!view.step(op, a, b, c, d, reply)) view.next_ = Trace::bad;
    return reply;
}
}
}
