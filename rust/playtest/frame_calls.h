#pragma once
#include <cstddef>
#include <cstdint>
#include <cstring>
#include <limits>
#include <memory>
#include <new>

namespace frame_calls {
using std::size_t;
using std::uint32_t;
using std::int32_t;

namespace detail {
struct Span { std::uintptr_t first, end; };
inline bool span(const void* p, size_t n, Span& s) noexcept {
    const auto a = reinterpret_cast<std::uintptr_t>(p);
    if (!p || n > size_t(std::numeric_limits<std::ptrdiff_t>::max()) ||
        n > std::numeric_limits<std::uintptr_t>::max() - a) return false;
    s = {a, a + n};
    return true;
}
inline bool disjoint(Span a, Span b) noexcept {
    return a.end <= b.first || b.end <= a.first;
}
inline bool view(Ja2BackgroundView v, Span& s) noexcept {
    return v.width && v.width <= 65535 && v.height && v.height <= 65535 &&
           !(v.pitch & 1) && v.pitch >= 2 * v.width &&
           v.bytes >= size_t(v.height - 1) * v.pitch + 2 * v.width &&
           span(v.data, v.bytes, s);
}
inline thread_local std::uint64_t calls[4]{};
inline thread_local std::uintptr_t pending{};
inline thread_local size_t bytes{}, pitch{};
inline thread_local bool good = true;
inline bool fail() noexcept { return good = false; }
} // namespace detail

class Before {
    Ja2BackgroundView d_, s_;
    Ja2ScrollRect selected_[256];
    uint32_t kind_, count_ = 0;
    bool ready_ = false, sampled_ = false;
    std::unique_ptr<unsigned char[]> snapshot_;

    bool allocate(size_t n) noexcept {
        if (!n) return true;
        if (n > 16u * 1024u * 1024u) return false;
        snapshot_.reset(new (std::nothrow) unsigned char[n]);
        return bool(snapshot_);
    }
    size_t visible() const noexcept { return 2 * size_t(d_.width); }
    size_t padding(uint32_t y) const noexcept {
        return (y + 1 == d_.height ? d_.bytes - size_t(y) * d_.pitch : d_.pitch)
               - visible();
    }
    bool full() const noexcept { return kind_ == 1 || kind_ == 3; }

public:
    Before(uint32_t kind, Ja2BackgroundView destination, Ja2BackgroundView source,
           const Ja2ScrollRect* rects, uint32_t ordinary, uint32_t extended,
           uint32_t scrolling, int32_t viewport_bottom) noexcept
        : d_(destination), s_(source), kind_(kind) {
        using namespace detail;
        Span d, s, r;
        if (kind > 3 || !view(d_, d) || !view(s_, s) || !disjoint(d, s) ||
            d_.width != s_.width || d_.height != s_.height) return;
        if (kind == 0) {
            if (ordinary > 128 || extended > 128 || scrolling > 1 ||
                viewport_bottom < 0 || viewport_bottom > int32_t(d_.height)) return;
        } else if (ordinary != (kind == 2 ? 1u : 0u) ||
                   extended || scrolling || viewport_bottom) return;

        const auto total = ordinary + extended;
        if (total && (!span(rects, size_t(total) * sizeof(*rects), r) ||
                      r.first % alignof(Ja2ScrollRect) ||
                      !disjoint(r, d) || !disjoint(r, s))) return;
        // Nonempty metadata must refer to live, initialized objects.
        for (uint32_t i = 0; i < total; ++i) {
            const auto q = rects[i];
            if (q.left < 0 || q.top < 0 || q.left >= q.right || q.top >= q.bottom ||
                q.right > int32_t(d_.width) || q.bottom > int32_t(d_.height)) return;
            if (i < ordinary || !scrolling || q.bottom > viewport_bottom)
                selected_[count_++] = q;
        }
        const auto n = ++calls[kind];
        sampled_ = n <= 4 || !(n & (n - 1)) || scrolling || kind == 2;
        if (sampled_ && full()) {
            if (!allocate(d_.bytes - visible() * d_.height)) return;
            size_t off = 0;
            for (uint32_t y = 0; y < d_.height; ++y)
                if (const auto len = padding(y)) {
                    std::memcpy(snapshot_.get() + off,
                                d_.data + size_t(y) * d_.pitch + visible(), len);
                    off += len;
                }
        } else if (sampled_) {
            if (!allocate(d_.bytes)) return;
            std::memcpy(snapshot_.get(), d_.data, d_.bytes);
            for (uint32_t i = 0; i < count_; ++i) {
                const auto q = selected_[i];
                const auto x = 2 * size_t(q.left), len = 2 * size_t(q.right - q.left);
                for (auto y = q.top; y < q.bottom; ++y)
                    std::memcpy(snapshot_.get() + size_t(y) * d_.pitch + x,
                                s_.data + size_t(y) * s_.pitch + x, len);
            }
        }
        ready_ = true;
    }

    bool matches(uint32_t observed) noexcept {
        using namespace detail;
        if (!ready_) return fail();
        ready_ = false;
        if (observed != (full() ? 2u : 1u + count_)) return fail();
        if (full()) {
            size_t off = 0;
            const auto row_matches = [&](uint32_t y) noexcept {
                const auto* row = d_.data + size_t(y) * d_.pitch;
                if (std::memcmp(row, s_.data + size_t(y) * s_.pitch, visible()))
                    return false;
                if (sampled_)
                    if (const auto len = padding(y)) {
                        if (std::memcmp(row + visible(), snapshot_.get() + off, len))
                            return false;
                        off += len;
                    }
                return true;
            };
            if (sampled_) {
                for (uint32_t y = 0; y < d_.height; ++y)
                    if (!row_matches(y)) return fail();
            } else {
                const auto mid = d_.height / 2, last = d_.height - 1;
                if (!row_matches(0) || (mid && !row_matches(mid)) ||
                    (last != mid && !row_matches(last))) return fail();
            }
        } else if (sampled_) {
            if (std::memcmp(d_.data, snapshot_.get(), d_.bytes)) return fail();
        } else {
            for (uint32_t i = 0; i < count_; ++i) {
                const auto q = selected_[i];
                const auto x = 2 * size_t(q.left), len = 2 * size_t(q.right - q.left);
                for (auto y = q.top; y < q.bottom; ++y)
                    if (std::memcmp(d_.data + size_t(y) * d_.pitch + x,
                                    s_.data + size_t(y) * s_.pitch + x, len))
                        return fail();
            }
        }
        if (kind_ == 3) {
            if (pending) return fail();
            pending = reinterpret_cast<std::uintptr_t>(d_.data);
            bytes = d_.bytes;
            pitch = d_.pitch;
        }
        return true;
    }
};

inline bool present(const void* pixels, size_t bytes, size_t pitch) noexcept {
    const auto address = detail::pending;
    detail::pending = 0;
    return (address && address == reinterpret_cast<std::uintptr_t>(pixels) &&
            bytes == detail::bytes && pitch == detail::pitch) || detail::fail();
}

inline bool complete() noexcept { return detail::good && !detail::pending; }
} // namespace frame_calls
