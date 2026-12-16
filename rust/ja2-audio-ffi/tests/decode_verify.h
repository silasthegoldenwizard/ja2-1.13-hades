#pragma once
#include "ja2_audio.h"

#include <cmath>
#include <cstddef>
#include <cstdint>
#include <limits>

namespace decode_check {
using U = std::uint32_t;
using I = std::int32_t;
using Z = std::size_t;

inline bool frame(I samples, I rate, I channels, I format, U flags,
                  I input_rate, I input_format, U result) {
    U expected = 0;
    if (samples >= 1 && samples <= 32768 && rate >= 8000 && rate <= 192000 &&
        channels >= 1 && channels <= 8 && flags <= 3 && !(flags & 1u)) {
        if (!(flags & 2u)) expected = 1;
        else if (rate == input_rate && format == input_format) expected = 2;
        else expected = 3;
    }
    return result == expected;
}

inline bool limit(I required, U drain, U result) {
    U expected = 0;
    if (drain <= 1) {
        const I n = drain == 1 && required < 128 ? 128 : required;
        if (n > 0 && n <= 65536) expected = static_cast<U>(n);
    }
    return result == expected;
}

inline bool pcm(const float* data, Z samples, Z frames, U result) {
    if (!data || samples < 2 || samples > 131072 || samples % 2 != 0 ||
        frames > samples / 2) return result == 0;

    const auto address = reinterpret_cast<std::uintptr_t>(data);
    const auto end = std::numeric_limits<std::uintptr_t>::max();
    if (address % alignof(float) != 0 || samples * sizeof(float) > end - address)
        return result == 0;

    for (Z i = 0; i < frames * 2; ++i)
        if (!std::isfinite(data[i])) return result == 0;
    return result == (frames == 0 ? 2u : 1u);
}

inline bool step(U previous, U status, U flags, U work, I packet_bytes,
                 I packet_stream, I stream, Ja2AudioDecodeStep result) {
    U action = 23;
    U next_work = work;
    if (previous <= 11 && status <= 3 && flags <= 127) {
        // 0 markiert hier den Übergang zum nächsten Schleifendurchlauf.
        action = 0;
        switch (previous) {
        case 1:
            if (status == 0) action = 2;
            else if (status == 1) action = 3;
            else if (status == 3) action = 16;
            else if (flags & 1u) action = 4;
            else if (!(flags & 2u)) action = 8;
            else if (!(flags & 4u)) action = 6;
            else action = 18;
            break;
        case 2:
            if (status != 0) action = 13;
            else if (flags & 32u) action = 12;
            break;
        case 4:
            action = status == 0 ? 5 : 17;
            break;
        case 6:
            action = status <= 1 ? 7 : 19;
            break;
        case 8:
            if (status == 1) action = 9;
            else if (status != 0) action = 20;
            else {
                const bool audio = packet_stream == stream;
                const I maximum = (audio ? 2 : 32) * 1024 * 1024;
                if (packet_bytes < 0 || packet_bytes > maximum || (flags & 64u))
                    action = 21;
                else
                    action = audio ? 11 : 10;
            }
            break;
        default:
            break;
        }
        if (action == 0) {
            if (work >= 65536) action = 22;
            else {
                ++next_work;
                if (!(flags & 8u)) action = 1;
                else action = (flags & 16u) ? 15 : 14;
            }
        }
    }
    return result.action == action && result.work == next_work;
}

inline bool read(U capacity, U written, Z position, Z frames, U flags,
                 Ja2AudioReadStep result) {
    U action;
    U count = 0;
    if (flags > 15 || written > capacity || position > frames || frames > 65536) {
        action = 8;
    } else {
        const bool eof = (flags & 4u) && position == frames;
        if (flags & 8u) action = eof ? 7 : 6;
        else if (flags & 1u) action = 0;
        else if (!(flags & 2u) || capacity == 0 || capacity > 16384) action = 1;
        else if (eof) action = 5;
        else if (written == capacity) action = 4;
        else if (position == frames) action = 2;
        else {
            action = 3;
            const Z left = frames - position;
            const U room = capacity - written;
            count = left < room ? static_cast<U>(left) : room;
        }
    }
    return result.action == action && result.count == count;
}
}
