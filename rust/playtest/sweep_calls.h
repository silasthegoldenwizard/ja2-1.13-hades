#pragma once
#include <cstdint>

namespace sweep_calls {
using std::uint8_t;
using std::uint32_t;
using std::uint64_t;

inline bool vacancy(Ja2ButtonOccupancy occupied, uint32_t count,
                    uint8_t initialized, uint8_t closing, uint64_t generation,
                    Ja2ButtonVacancy r) noexcept {
    if (r.generation != generation) return false;
    if (initialized && !closing && generation != ~uint64_t{0} && count <= 400) {
        for (uint32_t i = 0; i < count; ++i)
            if (((occupied.bits[i / 64] >> (i % 64)) & 1u) == 0)
                return r.valid == 1 && r.index == static_cast<std::int32_t>(i)
                    && r.next == generation + 1;
    }
    return r.valid == 0 && r.index == -1 && r.next == generation;
}

extern "C" {
inline Ja2SweepMatch ja2_sweep_trace_find(uint32_t, uint32_t) noexcept;
inline void ja2_sweep_trace_retire(uint32_t) noexcept;
inline uint64_t ja2_sweep_trace_pending(uint32_t) noexcept;
inline void ja2_sweep_trace_unload(uint32_t) noexcept;
inline uint8_t ja2_sweep_trace_closing() noexcept;
inline uint32_t ja2_sweep_trace_count() noexcept;
inline void ja2_sweep_trace_skin(uint32_t) noexcept;
inline void ja2_sweep_trace_icon(uint32_t) noexcept;
inline uint8_t ja2_sweep_trace_remaining() noexcept;
}

class Trace {
    enum S { End, Bad, Busy, Scan, Ret, Auto, Mask, Pend, Close, Any,
             Count, Release, Skin, Icon, Rem };
    inline static thread_local Trace* active = nullptr;
    Trace* const prev;
    const Ja2SweepHost raw;
    const bool complete;
    S s = End;
    Ja2SweepResult e{};
    Ja2SweepMatch hit{};
    uint32_t i = 0, w = 0, lo = 0, want = 0;

    void enter(bool ok) noexcept { s = ok ? Busy : Bad; }
    void end(uint32_t status) noexcept { e.status = status; s = End; }
    void scan_next() noexcept { s = i < 400 ? Scan : Mask; }
    void word_next() noexcept { lo = 0; s = ++w < 4 ? Mask : Close; }
    static uint32_t low_bit(uint64_t x) noexcept {
        uint32_t n = 0;
        for (uint32_t k = 32; k; k >>= 1) {
            if ((x & ((uint64_t{1} << k) - 1)) == 0) {
                x >>= k;
                n += k;
            }
        }
        return n;
    }

    friend Ja2SweepMatch ja2_sweep_trace_find(uint32_t, uint32_t) noexcept;
    friend void ja2_sweep_trace_retire(uint32_t) noexcept;
    friend uint64_t ja2_sweep_trace_pending(uint32_t) noexcept;
    friend void ja2_sweep_trace_unload(uint32_t) noexcept;
    friend uint8_t ja2_sweep_trace_closing() noexcept;
    friend uint32_t ja2_sweep_trace_count() noexcept;
    friend void ja2_sweep_trace_skin(uint32_t) noexcept;
    friend void ja2_sweep_trace_icon(uint32_t) noexcept;
    friend uint8_t ja2_sweep_trace_remaining() noexcept;

public:
    Trace(uint32_t depth, uint8_t dispatch, Ja2SweepHost h) noexcept
        : prev(active), raw(h),
          complete(h.find && h.retire && h.pending && h.unload && h.closing
                   && h.count && h.skin && h.icon && h.remaining) {
        active = this;
        if (!depth && !dispatch) {
            if (complete) s = Scan;
            else end(4);
        }
    }
    ~Trace() noexcept { active = prev; }
    Trace(const Trace&) = delete;
    Trace& operator=(const Trace&) = delete;

    Ja2SweepHost host() noexcept {
        if (!complete) return raw;
        return {ja2_sweep_trace_find, ja2_sweep_trace_retire, ja2_sweep_trace_pending,
                ja2_sweep_trace_unload, ja2_sweep_trace_closing, ja2_sweep_trace_count,
                ja2_sweep_trace_skin, ja2_sweep_trace_icon, ja2_sweep_trace_remaining};
    }

    bool matches(Ja2SweepResult r) const noexcept {
        return s == End && e.status != 4 && r.status == e.status
            && r.retired == e.retired && r.automatic == e.automatic
            && r.pending == e.pending && r.released == e.released;
    }
};

inline Ja2SweepMatch ja2_sweep_trace_find(uint32_t start, uint32_t flags) noexcept {
    auto* t = Trace::active;
    const bool scan = t->s == Trace::Scan;
    t->enter((scan && start == t->i && flags == 256)
             || (t->s == Trace::Any && start == 0 && flags == 0));
    const auto m = t->raw.find(start, flags);
    if (t->s != Trace::Busy) return m;
    if (m.index == ~uint32_t{0}) {
        if (scan) t->s = Trace::Mask;
        else { t->i = 0; t->s = Trace::Count; }
    } else if (m.index >= 400 || (scan && (m.index < start || !(m.flags & 256)))) {
        t->end(4);
    } else if (!scan) {
        t->end(1);
    } else {
        t->hit = m;
        t->i = m.index + 1;
        t->s = Trace::Ret;
    }
    return m;
}

inline void ja2_sweep_trace_retire(uint32_t index) noexcept {
    auto* t = Trace::active;
    t->enter(t->s == Trace::Ret && index == t->hit.index);
    t->raw.retire(index);
    if (t->s != Trace::Busy) return;
    ++t->e.retired;
    if ((t->hit.flags & 128) && !(t->hit.flags & 32) && t->hit.image < 256) {
        t->want = t->hit.image;
        t->s = Trace::Auto;
    } else t->scan_next();
}

inline uint64_t ja2_sweep_trace_pending(uint32_t word) noexcept {
    auto* t = Trace::active;
    t->enter(t->s == Trace::Mask && word == t->w);
    const auto mask = t->raw.pending(word);
    if (t->s == Trace::Busy) {
        const auto eligible = mask & (~uint64_t{0} << t->lo);
        if (!eligible) t->word_next();
        else {
            t->want = 64 * word + Trace::low_bit(eligible);
            t->s = Trace::Pend;
        }
    }
    return mask;
}

inline void ja2_sweep_trace_unload(uint32_t index) noexcept {
    auto* t = Trace::active;
    const auto s = t->s;
    t->enter((s == Trace::Auto || s == Trace::Pend || s == Trace::Release)
             && index == t->want);
    t->raw.unload(index);
    if (t->s != Trace::Busy) return;
    if (s == Trace::Auto) {
        ++t->e.automatic;
        t->scan_next();
    } else if (s == Trace::Pend) {
        ++t->e.pending;
        if (index % 64 == 63) t->word_next();
        else { t->lo = index % 64 + 1; t->s = Trace::Mask; }
    } else {
        ++t->e.released;
        ++t->i;
        t->s = Trace::Count;
    }
}

inline uint8_t ja2_sweep_trace_closing() noexcept {
    auto* t = Trace::active;
    t->enter(t->s == Trace::Close);
    const auto v = t->raw.closing();
    if (t->s == Trace::Busy) { if (v) t->s = Trace::Any; else t->end(1); }
    return v;
}

inline uint32_t ja2_sweep_trace_count() noexcept {
    auto* t = Trace::active;
    t->enter(t->s == Trace::Count);
    const auto n = t->raw.count();
    if (t->s == Trace::Busy) {
        if (n > 256) t->end(4);
        else if (t->i < n) { t->want = t->i; t->s = Trace::Release; }
        else { t->i = 0; t->s = Trace::Skin; }
    }
    return n;
}

inline void ja2_sweep_trace_skin(uint32_t index) noexcept {
    auto* t = Trace::active;
    t->enter(t->s == Trace::Skin && index == t->i);
    t->raw.skin(index);
    if (t->s == Trace::Busy && ++t->i == 40) { t->i = 0; t->s = Trace::Icon; }
    else if (t->s == Trace::Busy) t->s = Trace::Skin;
}

inline void ja2_sweep_trace_icon(uint32_t index) noexcept {
    auto* t = Trace::active;
    t->enter(t->s == Trace::Icon && index == t->i);
    t->raw.icon(index);
    if (t->s == Trace::Busy) t->s = ++t->i == 40 ? Trace::Rem : Trace::Icon;
}

inline uint8_t ja2_sweep_trace_remaining() noexcept {
    auto* t = Trace::active;
    t->enter(t->s == Trace::Rem);
    const auto v = t->raw.remaining();
    if (t->s == Trace::Busy) t->end(v ? 3 : 2);
    return v;
}
}
