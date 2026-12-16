#pragma once

#include <stdint.h>
#include "ja2_platform.h"

namespace platform_calls {
inline bool smkAudio(uint8_t previous, uint8_t track, uint8_t mask,
                     int8_t status, uint64_t length, SmkAudioStep observed)
{
    const auto matches = [&](SmkAudioAction action, uint8_t expectedTrack = 0,
                             uint32_t expectedSize = 0) {
        return observed.action == action && observed.track == expectedTrack &&
               observed.size == expectedSize && observed.reserved == 0;
    };

    const auto active = [&](unsigned first, SmkAudioAction action,
                            SmkAudioAction fallback, uint32_t size = 0) {
        for (unsigned i = first; i < 7; ++i) {
            if ((mask & (1u << i)) != 0)
                return matches(action, static_cast<uint8_t>(i), size);
        }
        return matches(fallback);
    };

    switch (previous) {
    case SmkAudioAction_Begin:
        return matches(SmkAudioAction_Info);
    case SmkAudioAction_Info:
        return matches(status < 0 || mask == 0 ? SmkAudioAction_End
                                               : SmkAudioAction_Enable);
    case SmkAudioAction_Enable:
        return status < 0 ? matches(SmkAudioAction_End)
                          : active(0, SmkAudioAction_Reserve, SmkAudioAction_First, 44);
    case SmkAudioAction_First:
    case SmkAudioAction_Next:
        if (status == 0)
            return matches(SmkAudioAction_Finish, 0);
        if (status == -1)
            return matches(SmkAudioAction_Error);
        return active(0, SmkAudioAction_Size, SmkAudioAction_Next);
    case SmkAudioAction_Error:
        return matches(SmkAudioAction_Finish, 0);
    case SmkAudioAction_Start:
        return matches(SmkAudioAction_Inspect, 0);
    case SmkAudioAction_End:
        return matches(SmkAudioAction_End);
    default:
        break;
    }

    if (track >= 7)
        return matches(SmkAudioAction_End);

    const auto nextTrack = [&](SmkAudioAction action) {
        return track == 6 ? matches(SmkAudioAction_End)
                          : matches(action, static_cast<uint8_t>(track + 1u));
    };

    switch (previous) {
    case SmkAudioAction_Reserve:
        return active(track + 1u, SmkAudioAction_Reserve, SmkAudioAction_First, 44);
    case SmkAudioAction_Size:
        if (length != 0)
            return matches(SmkAudioAction_Read, track);
        [[fallthrough]];
    case SmkAudioAction_Read:
        return active(track + 1u, SmkAudioAction_Size, SmkAudioAction_Next);
    case SmkAudioAction_Finish:
        return length <= 44
            ? matches(SmkAudioAction_Clear, track)
            : matches(SmkAudioAction_Write, track, static_cast<uint32_t>(length - 44u));
    case SmkAudioAction_Clear:
    case SmkAudioAction_Write:
        return nextTrack(SmkAudioAction_Finish);
    case SmkAudioAction_Inspect:
        if (length != 0)
            return matches(SmkAudioAction_Play, track, static_cast<uint32_t>(length));
        [[fallthrough]];
    case SmkAudioAction_Play:
        return nextTrack(SmkAudioAction_Inspect);
    default:
        return matches(SmkAudioAction_End);
    }
}

inline bool smkWav(uint32_t pcm_size, uint8_t channels, uint8_t bit_depth,
                   uint32_t rate, const SmkWav& observed)
{
    uint8_t expected[44] = {
        'R', 'I', 'F', 'F', 0, 0, 0, 0,
        'W', 'A', 'V', 'E', 'f', 'm', 't', ' ',
        16, 0, 0, 0, 1, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 'd', 'a', 't', 'a',
        0, 0, 0, 0
    };

    const auto put = [&](unsigned offset, unsigned count, uint64_t value) {
        for (unsigned i = 0; i < count; ++i) {
            expected[offset + i] = static_cast<uint8_t>(value);
            value >>= 8;
        }
    };

    const unsigned align = channels * (bit_depth / 8u);
    put(4, 4, uint64_t{pcm_size} + 36u);
    put(22, 2, channels);
    put(24, 4, rate);
    put(28, 4, uint64_t{rate} * align);
    put(32, 2, align);
    put(34, 2, bit_depth);
    put(40, 4, pcm_size);

    for (unsigned i = 0; i < 44; ++i) {
        if (observed.bytes[i] != expected[i])
            return false;
    }
    return true;
}
} // namespace platform_calls
