#pragma once
#include <cstdint>

namespace confine_calls {
class Trace {
    struct Record {
        std::uint8_t action;
        Ja2InputClip clip;
        Ja2ConfineReply reply;
    };

    Ja2ConfineRequest request_;
    void* context_;
    Ja2ConfineVisitor visit_;
    Record records_[6]{};
    unsigned count_ = 0;
    bool overflow_ = false;

    static Ja2ConfineReply forward(void* context, std::uint8_t action,
                                   Ja2InputClip clip) noexcept {
        auto& self = *static_cast<Trace*>(context);
        if (!self.visit_) return {};
        if (self.count_ == 6) {
            self.overflow_ = true;
            return self.visit_(self.context_, action, clip);
        }
        auto& record = self.records_[self.count_++];
        record.action = action;
        record.clip = clip;
        record.reply = self.visit_(self.context_, action, clip);
        return record.reply;
    }

    static bool equal(Ja2InputClip a, Ja2InputClip b) noexcept {
        return a.left == b.left && a.top == b.top &&
               a.right == b.right && a.bottom == b.bottom;
    }

    static std::int32_t clamp(std::int32_t edge, std::int32_t limit) noexcept {
        return edge < 0 ? 0 : (edge > limit ? limit : edge);
    }

public:
    Trace(Ja2ConfineRequest request, void* context,
          Ja2ConfineVisitor visit) noexcept
        : request_(request), context_(context), visit_(visit) {}

    void* context() noexcept { return this; }

    Ja2ConfineVisitor visitor() noexcept {
        return visit_ ? &forward : nullptr;
    }

    bool matches(std::uint32_t result) noexcept {
        if (overflow_) return false;
        unsigned pos = 0;
        const auto take = [&](std::uint8_t action, Ja2InputClip clip = {})
            noexcept -> const Ja2ConfineReply* {
            if (pos == count_) return nullptr;
            const auto& record = records_[pos];
            if (record.action != action || !equal(record.clip, clip))
                return nullptr;
            ++pos;
            return &record.reply;
        };
        const auto finish = [&](std::uint32_t expected) noexcept {
            return pos == count_ && result == expected;
        };

        if (!visit_) return finish(0);
        switch (request_.kind) {
        case 0:
        case 1: {
            if (!request_.active || request_.terminal ||
                !(request_.kind == 0 ? request_.supplied : request_.requested))
                return finish(0);
            const auto* info = take(0);
            if (!info) return false;
            if (!info->ok || info->width < 0 || info->height < 0 ||
                info->window_width <= 0 || info->window_height <= 0)
                return finish(0);
            Ja2InputClip clip{};
            clip.left = clamp(info->clip.left, info->width);
            clip.top = clamp(info->clip.top, info->height);
            clip.right = clamp(info->clip.right, info->width);
            clip.bottom = clamp(info->clip.bottom, info->height);
            if (clip.left >= clip.right || clip.top >= clip.bottom)
                return finish(0);
            const auto* computed = take(1, clip);
            if (!computed) return false;
            if (!computed->ok) return finish(0);
            if (!take(2) || !take(3)) return false;
            const auto* applied = take(4);
            if (!applied) return false;
            if (applied->ok) return finish(1);
            const auto* rolled_back = take(5);
            return rolled_back && finish(rolled_back->ok ? 0u : 2u);
        }
        case 2: {
            if (!request_.bound) return finish(2);
            const auto* owner = take(2);
            if (!owner) return false;
            if (!owner->ok) return finish(2);
            const auto* cleared = take(6);
            return cleared && finish(cleared->ok ? 2u : 0u);
        }
        case 3: {
            if (!request_.active || request_.terminal || !request_.bound)
                return finish(0);
            const auto* owner = take(2);
            if (!owner) return false;
            if (!request_.requested || !owner->ok) return finish(0);
            const auto* read = take(3);
            return read && finish(read->ok ? 3u : 0u);
        }
        default:
            return finish(0);
        }
    }
};
}
