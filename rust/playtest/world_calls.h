#ifndef WORLD_CALLS_H
#define WORLD_CALLS_H

#include <array>
#include <cstddef>
#include <cstdint>

namespace world_calls {

using std::int16_t;
using std::int32_t;
using std::uint8_t;
using std::uint16_t;
using std::uint32_t;

namespace detail {

constexpr int16_t wrap(int32_t value) noexcept {
    const auto bits = static_cast<uint16_t>(value);
    return static_cast<int16_t>(bits < 0x8000
        ? int32_t{bits} : int32_t{bits} - 0x10000);
}

constexpr bool same(Ja2ScrollPoint a, Ja2ScrollPoint b) noexcept {
    return a.x == b.x && a.y == b.y;
}

constexpr Ja2ScrollPoint to_cell(int16_t x, int16_t y) noexcept {
    const int32_t twice_y = 2 * int32_t{y};
    return {wrap((int32_t{x} + twice_y + 2) / 4),
            wrap((twice_y - int32_t{x} + 2) / 4)};
}

enum Direction : uint32_t {
    none = 0, up = 1, down = 2, right = 4, left = 8,
    up_left = 0x20, up_right = 0x40,
    down_left = 0x80, down_right = 0x200
};

struct Rule {
    Direction direction, first, second;
};

inline constexpr std::array<Rule, 8> rules{{
    {left, left, none}, {right, right, none},
    {up, up, none}, {down, down, none},
    {up_left, up, left}, {up_right, up, right},
    {down_left, down, left}, {down_right, right, down}
}};

constexpr std::size_t max_events() noexcept {
    std::size_t count = 0;
    for (const auto& rule : rules)
        count += rule.second == none ? 2 : 3;
    return count;
}

extern "C" inline Ja2ScrollReply world_calls_trace_visit(
    void*, uint32_t, int16_t, int16_t, uint8_t) noexcept;

}

constexpr bool screen(int16_t x, int16_t y, Ja2ScrollPoint observed) noexcept {
    return detail::same({detail::wrap(2 * int32_t{x} - 2 * int32_t{y}),
                         detail::wrap(int32_t{x} + y)}, observed);
}

constexpr bool cell(int16_t x, int16_t y, Ja2ScrollPoint observed) noexcept {
    return detail::same(detail::to_cell(x, y), observed);
}

constexpr bool flags(uint32_t f, uint32_t observed) noexcept {
    using namespace detail;
    if ((f & left) && (f & up))
        f = up_left;
    else if ((f & right) && (f & up))
        f = up_right;
    else if ((f & left) && (f & down))
        f = down_left;
    else if ((f & right) && (f & down))
        f = down_right;
    return f == observed;
}

constexpr bool queue(Ja2ScrollPending pending, uint32_t direction,
                     int16_t step_x, int16_t step_y,
                     Ja2ScrollPending observed) noexcept {
    const bool active = pending.render != 0;
    return observed.direction == (active ? pending.direction | direction : direction)
        && observed.x == detail::wrap(int32_t{step_x} + (active ? pending.x : 0))
        && observed.y == detail::wrap(int32_t{step_y} + (active ? pending.y : 0))
        && observed.start == static_cast<uint8_t>(!active)
        && observed.render == 1 && observed.reserved == 0;
}

class Trace {
public:
    Trace(uint32_t flags, int16_t step_x, int16_t step_y,
          Ja2ScrollPoint center, uint8_t check, void* context,
          Ja2ScrollVisitor visit) noexcept
        : flags_(flags), step_x_(step_x), step_y_(step_y), center_(center),
          check_(check), context_(context), visit_(visit) {}

    Trace(const Trace&) = delete;
    Trace& operator=(const Trace&) = delete;

    void* context() noexcept { return context_ ? this : nullptr; }

    Ja2ScrollVisitor visitor() const noexcept {
        return visit_ ? &detail::world_calls_trace_visit : nullptr;
    }

    bool matches(Ja2ScrollReply observed) const noexcept {
        using namespace detail;
        if (!context_ || !visit_ || overflow_ || observed.ok != 1)
            return false;

        std::size_t next = 0;
        auto center = center_;
        Ja2ScrollPoint target{};
        bool good = false;

        const auto consume = [&](uint32_t action, int16_t x, int16_t y)
            noexcept -> const Ja2ScrollReply* {
            if (next == size_)
                return nullptr;
            const auto& e = events_[next++];
            if (e.action != action || e.x != x || e.y != y
                || e.check != check_ || e.reply.ok != 1)
                return nullptr;
            center = {e.reply.x, e.reply.y};
            return &e.reply;
        };

        const auto set_target = [&](uint32_t axes) noexcept {
            const auto x = (axes & left) ? wrap(-int32_t{step_x_})
                         : (axes & right) ? step_x_ : int16_t{0};
            const auto y = (axes & up) ? wrap(-int32_t{step_y_})
                         : (axes & down) ? step_y_ : int16_t{0};
            const auto delta = to_cell(x, y);
            target = {wrap(int32_t{center.x} + delta.x),
                      wrap(int32_t{center.y} + delta.y)};
        };

        const auto probe = [&](Direction axis) noexcept {
            set_target(axis);
            return consume(0, target.x, target.y);
        };

        const auto enqueue = [&](Direction direction) noexcept {
            return check_ != 0 || consume(direction, step_x_, step_y_) != nullptr;
        };

        for (const auto& rule : rules) {
            if (!(flags_ & rule.direction))
                continue;

            const auto* first = probe(rule.first);
            if (!first)
                return false;
            const bool first_ok = first->accepted != 0;

            if (rule.second == none) {
                good = good || first_ok;
                if (!enqueue(rule.direction))
                    return false;
                continue;
            }

            const auto* second = probe(rule.second);
            if (!second)
                return false;
            const bool second_ok = second->accepted != 0;
            if (!first_ok && !second_ok)
                continue;

            const uint32_t axes = (first_ok ? rule.first : none)
                                | (second_ok ? rule.second : none);
            set_target(axes);
            good = true;
            const auto action = first_ok && second_ok ? rule.direction
                              : first_ok ? rule.first : rule.second;
            if (!enqueue(action))
                return false;
        }

        return next == size_ && same(target, {observed.x, observed.y})
            && observed.accepted == static_cast<uint8_t>(good);
    }

private:
    friend Ja2ScrollReply detail::world_calls_trace_visit(
        void*, uint32_t, int16_t, int16_t, uint8_t) noexcept;

    struct Event {
        uint32_t action;
        int16_t x, y;
        uint8_t check;
        Ja2ScrollReply reply;
    };

    Ja2ScrollReply forward(uint32_t action, int16_t x, int16_t y,
                           uint8_t check) noexcept {
        Event* event = nullptr;
        if (size_ < events_.size()) {
            event = &events_[size_++];
            *event = {action, x, y, check, {}};
        } else {
            overflow_ = true;
        }
        const auto reply = visit_(context_, action, x, y, check);
        if (event)
            event->reply = reply;
        return reply;
    }

    uint32_t flags_;
    int16_t step_x_, step_y_;
    Ja2ScrollPoint center_;
    uint8_t check_;
    void* context_;
    Ja2ScrollVisitor visit_;
    std::array<Event, detail::max_events()> events_{};
    std::size_t size_ = 0;
    bool overflow_ = false;
};

namespace detail {

extern "C" inline Ja2ScrollReply world_calls_trace_visit(
    void* context, uint32_t action, int16_t x, int16_t y, uint8_t check) noexcept {
    return context ? static_cast<Trace*>(context)->forward(action, x, y, check)
                   : Ja2ScrollReply{};
}

}

}

#endif
