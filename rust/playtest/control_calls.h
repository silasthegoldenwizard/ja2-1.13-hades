#pragma once
#include <cstdint>

namespace control_calls {
using std::int16_t;
using std::uint8_t;
using std::uint16_t;
using std::uint32_t;

inline bool control(Ja2InputGuiState state, uint8_t hidden, uint8_t anchored,
                    uint8_t previous, uint8_t anchor_on, uint8_t op,
                    Ja2ButtonControl got) {
    constexpr uint32_t enabled = 1, clicked = 2, dirty = 1024;
    const bool was = (state.flags & enabled) != 0;
    const bool clear = op == 1 || op == 2 || op == 4;
    const auto set_on = [&](bool on) {
        state.flags = (state.flags & ~clicked) | (on ? clicked : 0u) | dirty;
    };
    uint32_t region = 0;
    switch (op) {
    case 0:
        state.flags |= enabled | dirty;
        break;
    case 1:
    case 2:
        if (anchored) set_on(anchor_on != 0);
        if (state.pressed) set_on(state.prepress != 0);
        state.pressed = 0;
        if (op == 1 && state.active) set_on(state.old != 0);
        state.active = 0;
        if (op == 1) {
            state.flags = (state.flags & ~enabled) | dirty;
        } else {
            hidden = 1;
            region = 2;
        }
        break;
    case 3:
        hidden = 0;
        state.flags |= dirty;
        region = 1;
        break;
    case 4:
        state.flags |= 0x100u;
        region = 3;
        break;
    }
    return got.state.flags == state.flags && got.state.old == state.old &&
           got.state.active == state.active && got.state.pressed == (state.pressed != 0) &&
           got.state.prepress == (state.prepress != 0) && got.hidden == (hidden != 0) &&
           got.was_enabled == was && got.clear_anchor == (clear && anchored) &&
           got.clear_previous == (clear && previous) && got.region == region;
}

inline bool paint(uint32_t flags, uint32_t previous, uint8_t op, Ja2ButtonPaint got) {
    constexpr uint32_t dirty = 1024, force = 0x4000;
    uint32_t draw = 0;
    switch (op) {
    case 0: flags |= dirty; break;
    case 1: flags &= ~dirty; break;
    case 2: flags |= force; break;
    case 3:
        if (flags & force) flags &= ~(force | dirty);
        else draw = ((flags ^ previous) & 3u) != 0 || (flags & dirty) != 0;
        break;
    case 4:
        previous = flags;
        flags &= ~dirty;
        break;
    }
    return got.flags == flags && got.previous == previous && got.draw == draw;
}

inline bool place(int16_t x, int16_t y, uint32_t width, uint32_t height,
                  int16_t priority, uint32_t kind, uint8_t movement, uint8_t click,
                  Ja2ButtonPlacement got) {
    if (x < 0 || y < 0 || width > static_cast<uint32_t>(32767 - x) ||
        height > static_cast<uint32_t>(32767 - y) || priority < -1 || priority > 127)
        return got.flags == 0 && got.right == 0 && got.bottom == 0 && got.valid == 0;
    const uint32_t flags = kind | 1025u | (movement ? 0x10u : 0u) | (click ? 8u : 0u);
    return got.flags == flags && got.right == static_cast<uint16_t>(x + width) &&
           got.bottom == static_cast<uint16_t>(y + height) && got.valid == 1;
}
}
