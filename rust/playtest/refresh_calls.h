#pragma once
#include <cstdint>

namespace refresh_calls {
namespace detail {
using A = Ja2RefreshAction;

// Plain, forced, then scrolling with zero, one, or two strips.
inline constexpr A paths[][13] = {
    {A::Ja2RefreshStart, A::Ja2RefreshAcquire, A::Ja2RefreshUpdates,
     A::Ja2RefreshPrimary, A::Ja2RefreshPresent, A::Ja2RefreshCommit},
    {A::Ja2RefreshStart, A::Ja2RefreshInvalidate, A::Ja2RefreshAcquire,
     A::Ja2RefreshUpdates, A::Ja2RefreshPrimary, A::Ja2RefreshPresent,
     A::Ja2RefreshCommit},
    {A::Ja2RefreshStart, A::Ja2RefreshAcquire, A::Ja2RefreshPlan,
     A::Ja2RefreshBegin, A::Ja2RefreshReopen, A::Ja2RefreshUpdates,
     A::Ja2RefreshApply, A::Ja2RefreshFinish, A::Ja2RefreshPrimary,
     A::Ja2RefreshPresent, A::Ja2RefreshCommit},
    {A::Ja2RefreshStart, A::Ja2RefreshAcquire, A::Ja2RefreshPlan,
     A::Ja2RefreshBegin, A::Ja2RefreshReopen, A::Ja2RefreshUpdates,
     A::Ja2RefreshApply, A::Ja2RefreshFirst, A::Ja2RefreshFinish,
     A::Ja2RefreshPrimary, A::Ja2RefreshPresent, A::Ja2RefreshCommit},
    {A::Ja2RefreshStart, A::Ja2RefreshAcquire, A::Ja2RefreshPlan,
     A::Ja2RefreshBegin, A::Ja2RefreshReopen, A::Ja2RefreshUpdates,
     A::Ja2RefreshApply, A::Ja2RefreshFirst, A::Ja2RefreshSecond,
     A::Ja2RefreshFinish, A::Ja2RefreshPrimary, A::Ja2RefreshPresent,
     A::Ja2RefreshCommit},
};

struct State {
    std::uint32_t path{}, index{}, flags{}, strips{};
    bool event{}, committed{}, failed{};

    A phase() const noexcept { return paths[path][index]; }
    bool reject() noexcept {
        failed = true;
        return false;
    }
};

inline thread_local State state{};
} // namespace detail

inline bool transition(std::uint32_t phase, std::uint32_t flags,
                       std::uint32_t success, std::uint32_t strips,
                       Ja2RefreshAction observed) noexcept {
    using A = detail::A;
    auto& s = detail::state;
    if (s.failed) return false;
    if (phase > 12u || flags > 7u || success != 1u || strips > 2u)
        return s.reject();

    if (s.index == 0u) {
        const bool scroll = (flags & 3u) == 1u;
        if (scroll && (flags & 4u) == 0u) return s.reject();
        s.path = (flags & 2u) != 0u ? 1u : (scroll ? 2u : 0u);
        s.flags = flags;
        s.strips = 0u;
    }

    const A expected = s.phase();
    if (phase != static_cast<std::uint32_t>(expected) || flags != s.flags)
        return s.reject();
    const bool needs_event =
        expected == A::Ja2RefreshUpdates || expected == A::Ja2RefreshFirst ||
        expected == A::Ja2RefreshSecond || expected == A::Ja2RefreshPrimary ||
        expected == A::Ja2RefreshPresent;
    if (s.event != needs_event) return s.reject();

    if (expected == A::Ja2RefreshPlan) {
        s.strips = strips;
        s.path = 2u + strips;
    } else if (strips != s.strips) {
        return s.reject();
    }

    const A next = detail::paths[s.path][s.index + 1u];
    if (observed != next) return s.reject();
    s.event = false;
    if (next == A::Ja2RefreshCommit) {
        s.index = 0u;
        s.committed = true;
    } else {
        ++s.index;
    }
    return true;
}

inline bool transfer(std::uint32_t kind, std::uint32_t scrolling) noexcept {
    using A = detail::A;
    auto& s = detail::state;
    if (s.failed) return false;
    if (s.event) return s.reject();

    const A phase = s.phase();
    bool valid = false;
    if (phase == A::Ja2RefreshUpdates) {
        const bool forced = (s.flags & 2u) != 0u;
        const std::uint32_t effective = (s.flags & 3u) == 1u ? 1u : 0u;
        valid = (kind == 1u && scrolling == 0u) ||
                (kind == 0u && !forced && scrolling == effective);
    } else if (phase == A::Ja2RefreshFirst || phase == A::Ja2RefreshSecond) {
        valid = kind == 2u && scrolling == 0u;
    } else if (phase == A::Ja2RefreshPrimary) {
        valid = kind == 3u && scrolling == 0u;
    }
    if (!valid) return s.reject();
    s.event = true;
    return true;
}

inline bool presented() noexcept {
    auto& s = detail::state;
    if (s.failed) return false;
    if (s.event || s.phase() != detail::A::Ja2RefreshPresent) return s.reject();
    s.event = true;
    return true;
}

inline bool complete() noexcept {
    auto& s = detail::state;
    if (s.failed) return false;
    if (s.index != 0u || !s.committed) return s.reject();
    return true;
}
} // namespace refresh_calls
