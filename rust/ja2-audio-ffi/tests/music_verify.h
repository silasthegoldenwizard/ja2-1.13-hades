#pragma once
#include "ja2_audio.h"
#include <cstdint>
#include <cstring>

namespace music_check {
using U = std::uint32_t;
inline bool matches(Ja2AudioMusicState m, U event, U value, U context, const Ja2AudioMusicStep& observed) {
    U action = 0, argument = 0, result = 1;
    const auto byte = static_cast<std::uint8_t>(value);
    const auto next = [](std::int8_t n) -> std::int8_t { return n == 127 ? -128 : n + 1; };
    const bool playing = m.handle != UINT32_MAX;
    if (m.volume > 127) result = 0;
    else switch (event) {
        case 0:
            if (m.playing && playing) action = 1;
            break;
        case 1:
            m.handle = value;
            if (value != UINT32_MAX) { m.ended = 0; m.playing = 1; m.fade_in = 1; }
            else result = 0;
            break;
        case 2:
            m.playing = 0;
            m.handle = UINT32_MAX;
            break;
        case 3:
            m.ended = 1;
            m.handle = UINT32_MAX;
            break;
        case 4: {
            const U old = m.volume;
            m.volume = value > 127 ? 127 : value;
            result = playing;
            if (playing && !m.volume) { m.suppress = 1; action = 1; }
            else if (playing) { action = 2; argument = m.volume; }
            else if (m.volume && !old) action = 3;
            break;
        }
        case 5: {
            auto mode = byte;
            if (mode == 1) {
                if (m.previous == 6 || m.previous == 7) m.previous = 3;
                mode = m.previous;
            } else m.previous = m.old;
            if (context || m.old != mode) {
                m.mode = mode;
                m.victory = m.death = 0;
                if (playing) m.fade_out = 1;
                else action = 3;
            }
            if (action != 3) m.old = m.mode;
            break;
        }
        case 6: m.old = m.mode; break;
        case 7:
            if (m.mode < 2 || m.mode > 8) {
                if (playing) m.fade_out = 1;
            } else {
                m.speed = static_cast<std::int8_t>(m.volume);
                constexpr unsigned lists[] = {0, 0, 0, 2, 5, 6, 7, 8, 1};
                argument = lists[m.mode];
                if (m.creature && m.mode >= 3 && m.mode <= 5) argument = m.mode == 5 ? 10 : 9;
                action = argument == 5 || argument == 6 ? 5 : 4;
            }
            break;
        case 8:
            if (byte == 5 || byte == 6) { action = 4; argument = context ? byte : byte - 2; }
            break;
        case 9:
            if (byte == 7) {
                m.victory = next(m.victory);
                if (context) m.creature = 0;
            }
            if (byte == 8) m.death = next(m.death);
            break;
        case 10:
            if (playing) action = m.fade_in ? 6 : m.fade_out ? 7 : 0;
            break;
        case 11: {
            const auto current = static_cast<std::int32_t>(value);
            if (context) {
                const auto level = static_cast<std::int32_t>(value + U(m.speed));
                argument = level < static_cast<std::int32_t>(m.volume) ? U(level) : m.volume;
                action = 2;
            } else {
                const auto level = current > 0 ? static_cast<std::int32_t>(value - U(m.speed)) : 0;
                argument = level > 0 ? U(level) : 0;
                action = argument ? 2 : 8;
            }
            break;
        }
        case 12:
            if (context && value == m.volume) { m.fade_in = 0; m.speed = 1; }
            if (!context && value == 0) { m.fade_out = 0; m.speed = 1; }
            break;
        case 13:
            if (m.ended) {
                if (m.death == 1 && context) action = 9;
                else if (m.victory == 1) action = 10;
                else if (m.death == 1 || m.suppress) action = 11;
                else action = 3;
            }
            break;
        case 14: action = m.victory == 1 ? 10 : 11; break;
        case 15: m.ended = 0; m.suppress = 0; break;
        case 16: m.speed = static_cast<std::int8_t>(byte); break;
        case 17:
            if (m.creature != byte) { m.creature = byte; action = 12; argument = m.mode; }
            break;
        default: result = 0; break;
    }
    static_assert(sizeof m == 20);
    return observed.action == action && observed.argument == argument && observed.result == result &&
           !std::memcmp(&m, &observed.state, sizeof m);
}
}
