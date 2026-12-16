#pragma once
#include <cstdint>

namespace flow_calls {
inline Ja2GuiFlow expected(std::uint8_t phase, std::uint32_t flags,
                           std::uint32_t reason, std::uint8_t sound,
                           std::uint8_t anchored, std::uint8_t click,
                           std::uint8_t moving, std::uint8_t stop,
                           std::uint8_t invoke) noexcept {
    constexpr std::uint32_t enabled = 1, click_cb = 8, move_cb = 16,
                            allow_disabled = 512, dirty = 1024,
                            disabled_cb = 0x80000000u;
    constexpr std::uint32_t left_down = 4, left_up = 8, right_down = 16,
                            lost = 64, gain = 128;
    Ja2GuiFlow r{flags, reason, 0, 255, 0, 0};
    if (phase == 0) {
        if (reason & (lost | gain)) {
            if (flags & enabled) r.flags |= dirty;
            if (sound && !anchored) {
                r.action = 1;
                r.next = 1;
                if (flags & enabled) r.sound = (reason & gain) ? 4 : 8;
                else r.sound = (reason & gain) ? 32 : 64;
                return r;
            }
        }
        phase = 1;
    }
    if (phase == 1) {
        r.action = 2;
        r.next = 2;
        return r;
    }
    if (phase == 2) {
        if ((flags & enabled) && (flags & move_cb) && moving) r.action = 3;
        return r;
    }
    if (phase == 3) {
        if (flags & enabled) {
            r.action = 4;
            r.next = 4;
            return r;
        }
        if (sound && (reason & (left_down | right_down))) {
            r.action = 1;
            r.next = 5;
            r.sound = 16;
            return r;
        }
        phase = 5;
    }
    if (phase == 5) {
        if ((flags & allow_disabled) && (flags & click_cb) && click) {
            r.action = 5;
            r.reason |= disabled_cb;
        }
        return r;
    }
    if (phase == 4) {
        if (stop) return r;
        if (invoke && click) {
            r.action = 5;
            r.next = 6;
            return r;
        }
        phase = 6;
    }
    if (phase == 6 && sound) {
        r.action = 6;
        r.next = 7;
    } else if (phase == 6 || phase == 7) {
        r.action = 7;
        r.flags |= dirty;
        if (reason & left_up) r.clear = 1;
    } else {
        r.action = 8;
    }
    return r;
}

inline Ja2GuiRelease released(std::uint32_t flags, std::uint8_t live,
                              std::uint8_t anchored, Ja2AnchorArea area,
                              std::int16_t x, std::int16_t y) noexcept {
    Ja2GuiRelease r{flags, 0, 0, {0, 0}};
    if (!live) return r;
    r.previous = 1;
    if (x < area.left || x > area.right || y < area.top || y > area.bottom) {
        r.restore = 1;
        r.flags |= 1024u;
        if (anchored) r.flags |= 2u;
        else r.flags &= ~std::uint32_t{2};
    }
    return r;
}

inline bool same(Ja2GuiFlow a, Ja2GuiFlow b) {
    return a.flags == b.flags && a.reason == b.reason && a.action == b.action &&
           a.next == b.next && a.sound == b.sound && a.clear == b.clear;
}
inline bool same(Ja2GuiRelease a, Ja2GuiRelease b) {
    return a.flags == b.flags && a.previous == b.previous &&
           a.restore == b.restore && a.reserved[0] == b.reserved[0] &&
           a.reserved[1] == b.reserved[1];
}
}
