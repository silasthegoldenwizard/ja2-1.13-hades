#pragma once

#include <cstdint>
#include <algorithm>

namespace canvas_calls {

static_assert(sizeof(Ja2DrawRequest) == 24);
static_assert(sizeof(Ja2DrawReply) == 32);
static_assert(sizeof(Ja2ForcedState) == 8);

class Trace;
extern "C" inline Ja2DrawReply canvas_calls_visit(
    void* context, Ja2DrawRequest request) noexcept;

class Trace {
public:
    Trace(void* context, Ja2DrawVisitor visit) noexcept
        : original_context_(context), original_visit_(visit), done_(!visit) {}

    Trace(const Trace&) = delete;
    Trace& operator=(const Trace&) = delete;

    void* context() noexcept { return original_visit_ ? this : original_context_; }
    Ja2DrawVisitor visitor() const noexcept {
        return original_visit_ ? &canvas_calls_visit : nullptr;
    }

    bool matches(std::uint8_t raw) const noexcept {
        return valid_ && done_ && !active_ && raw == raw_;
    }

    unsigned bucket() const noexcept { return bucket_; }

private:
    friend Ja2DrawReply canvas_calls_visit(void*, Ja2DrawRequest) noexcept;

    static bool same(const Ja2DrawRequest& a, const Ja2DrawRequest& b) noexcept {
        return a.action == b.action && a.generic == b.generic &&
               a.frame == b.frame && a.width == b.width && a.height == b.height &&
               a.clip.left == b.clip.left && a.clip.top == b.clip.top &&
               a.clip.right == b.clip.right && a.clip.bottom == b.clip.bottom;
    }

    Ja2DrawReply forward(Ja2DrawRequest request) noexcept {
        if (done_ || active_ || !same(request, expected_)) valid_ = false;
        if (!original_visit_) return {};

        // Forward even a bad request. Only a valid sequence advances the observer.
        const bool was_active = active_;
        active_ = true;
        const Ja2DrawReply reply = original_visit_(original_context_, request);
        active_ = was_active;
        if (valid_) advance(reply);
        return reply;
    }

    void advance(const Ja2DrawReply& reply) noexcept {
        if (expected_.action == 9) {
            done_ = true;
            bucket_ = expected_.generic ? 3u : 2u;
            return;
        }
        if (!reply.result) {
            if (expected_.action == 0) bucket_ = 4;
            if (expected_.action == 1) bucket_ = 5;
            done_ = true;
            return;
        }

        switch (expected_.action) {
        case 0: // Open
            if (reply.flags & 64u) {
                done_ = true;
                raw_ = 1;
                bucket_ = 1;
                return;
            }
            expected_.generic = (reply.flags & 32u) ? 1 : 0;
            break;
        case 1: // Validate resource
            expected_.action = expected_.generic ? 3 : 2;
            return;
        case 2: // Frame and count
            if (reply.frame < 0 || reply.frame >= reply.count) {
                done_ = true;
                return;
            }
            expected_.frame = static_cast<std::uint16_t>(reply.frame);
            break;
        case 3: // Describe surface
            if (reply.depth != 16) {
                done_ = true;
                return;
            }
            expected_.width = reply.width;
            expected_.height = reply.height;
            break;
        case 4: { // Check the original edges before clipping.
            const auto& c = reply.clip;
            if (c.left > c.right || c.top > c.bottom) {
                done_ = true;
                return;
            }
            const std::int32_t w = expected_.width;
            const std::int32_t h = expected_.height;
            expected_.clip = {
                std::clamp<std::int32_t>(c.left, 0, w),
                std::clamp<std::int32_t>(c.top, 0, h),
                std::clamp<std::int32_t>(c.right, 0, w),
                std::clamp<std::int32_t>(c.bottom, 0, h)
            };
            break;
        }
        case 8: // Overlay supplies the raw return byte.
            raw_ = reply.result;
            break;
        default: // Base, icon, text
            break;
        }
        ++expected_.action;
    }

    void* original_context_;
    Ja2DrawVisitor original_visit_;
    Ja2DrawRequest expected_{};
    bool done_;
    bool active_ = false;
    bool valid_ = true;
    std::uint8_t raw_ = 0;
    unsigned bucket_ = 0;
};

extern "C" inline Ja2DrawReply canvas_calls_visit(
    void* context, Ja2DrawRequest request) noexcept {
    if (!context) return {};
    return static_cast<Trace*>(context)->forward(request);
}

inline bool forced(std::uint32_t flags, std::uint16_t held,
                   std::uint8_t pressed, Ja2ForcedState observed) noexcept {
    constexpr std::uint32_t left = 1u;
    const auto expected_held = (held & ~left) | (pressed ? left : 0u);
    return observed.flags == (flags | 1u) &&
           observed.held == expected_held && observed.reserved == 0;
}

}
