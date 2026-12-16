#pragma once
#include <cstdint>

namespace parts_calls {

inline bool icon(std::uint8_t kind, std::uint32_t flags, std::int32_t icon,
                 std::int32_t frame, std::int8_t x, std::int8_t y,
                 Ja2GuiIconPlan observed) noexcept {
    Ja2GuiIconPlan expected{};
    expected.flags = flags;

    if (kind == 0) {
        if (icon >= 0 && icon < 40 && frame >= 0 && frame <= 32767) {
            expected.icon = icon;
            expected.frame = static_cast<std::int16_t>(frame);
            expected.source = 2;
            expected.attach = 1;
        }
    } else if (kind == 1) {
        const bool generic = (flags & 32u) != 0;
        if (icon == -1) {
            expected.flags |= 1024u;
            expected.icon = -1;
            expected.frame = -1;
            expected.source = 1;
        } else if (icon >= 0 && (!generic || icon < 40) &&
                   frame >= 0 && frame <= 65535) {
            expected.icon = icon;
            expected.source = generic ? 2 : 3;
            if (frame <= 32767) {
                expected.flags |= 1024u;
                expected.frame = static_cast<std::int16_t>(frame);
                expected.x = x;
                expected.y = y;
                expected.attach = 1;
                expected.shift = 1;
            }
        }
    }

    return observed.flags == expected.flags && observed.icon == expected.icon &&
           observed.frame == expected.frame && observed.x == expected.x &&
           observed.y == expected.y && observed.source == expected.source &&
           observed.attach == expected.attach && observed.shift == expected.shift &&
           observed.reserved == expected.reserved;
}

class Trace {
    struct Call {
        std::uint8_t action;
        std::uint16_t frame;
        Ja2PartReply reply;
    };

    static constexpr unsigned capacity = 7;
    Ja2PartInput input_;
    void* original_context_;
    Ja2PartVisitor original_visit_;
    Call calls_[capacity]{};
    unsigned count_ = 0;

    static Ja2PartReply forward(void* context, std::uint8_t action,
                                std::uint16_t frame) noexcept {
        auto& self = *static_cast<Trace*>(context);
        Call* call = nullptr;
        if (self.count_ < capacity)
            call = &self.calls_[self.count_++];
        else
            self.count_ = capacity + 1; // Saturate, but still forward every call.

        const auto reply = self.original_visit_(self.original_context_, action, frame);
        if (call)
            *call = {action, frame, reply};
        return reply;
    }

public:
    Trace(Ja2PartInput input, void* context, Ja2PartVisitor visit) noexcept
        : input_(input), original_context_(context), original_visit_(visit) {}

    Trace(const Trace&) = delete;
    Trace& operator=(const Trace&) = delete;

    void* context() noexcept {
        return original_visit_ ? this : original_context_;
    }

    Ja2PartVisitor visitor() noexcept {
        return original_visit_ ? &forward : nullptr;
    }

    bool matches(std::int32_t observed) noexcept {
        if (count_ > capacity)
            return false;

        unsigned used = 0;
        bool correct = true;
        const auto take = [&](std::uint8_t action, std::uint16_t frame) noexcept {
            if (used < count_) {
                const auto& call = calls_[used++];
                if (call.action == action && call.frame == frame)
                    return call.reply;
            }
            correct = false;
            return Ja2PartReply{};
        };

        const auto expected = [&]() noexcept -> std::int32_t {
            const auto& in = input_;
            if (in.kind > 3)
                return -1;

            if (in.kind >= 2) {
                if (!original_visit_ || in.index < 0 || in.index >= 40 ||
                    !in.valid || in.referenced)
                    return 0;
                return take(in.kind == 2 ? 8 : 9,
                            static_cast<std::uint16_t>(in.index)).ok != 0;
            }

            if (!original_visit_ || !in.initialized || in.closing)
                return -1;

            std::int32_t slot = 0;
            while (slot < 40 && (in.occupied & (std::uint64_t{1} << slot)))
                ++slot;
            if (slot == 40)
                return -1;

            if (in.kind == 1)
                return take(7, 0).ok ? slot : -1;

            if (in.index < 0 || (in.names & 0x0au) != 0x0au)
                return -1;
            for (std::uint8_t action = 0; action < 6; ++action) {
                if (!(in.names & (1u << action)))
                    continue;
                const auto reply = take(action, action == 5
                    ? static_cast<std::uint16_t>(in.index) : 0);
                if (!reply.ok || (action == 5 && (reply.step_x <= 0 || reply.step_y <= 0)))
                    return -1;
            }
            return take(6, 8).ok ? slot : -1;
        }();

        return correct && used == count_ && observed == expected;
    }
};

} // namespace parts_calls
