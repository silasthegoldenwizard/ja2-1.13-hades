#pragma once

#include <cmath>
#include <cstring>
#include <stdint.h>
#include "ja2_platform.h"

namespace platform_calls {
inline bool smkOpen(uint8_t previous, uint8_t slot, int8_t status,
                    double micros, uint8_t auto_close, SmkOpenStep observed)
{
    const auto matches = [&](SmkOpenAction action, uint8_t index = 0,
                             double millis = 0.0, uint8_t automatic = 0) {
        if (observed.action != action || observed.slot != index ||
            observed.auto_close != automatic)
            return false;
        for (const auto byte : observed.reserved)
            if (byte != 0)
                return false;
        return std::memcmp(&observed.millis, &millis, sizeof millis) == 0 ||
               (std::isnan(observed.millis) && std::isnan(millis));
    };

    if (slot >= 4 &&
        ((previous >= SmkOpenAction_Check && previous <= SmkOpenAction_Start) ||
         previous == SmkOpenAction_NoTiming || previous == SmkOpenAction_NoVideo))
        return matches(SmkOpenAction_End);

    switch (previous) {
    case SmkOpenAction_Begin: return matches(SmkOpenAction_Check);
    case SmkOpenAction_Check:
        if (status != 0)
            return matches(SmkOpenAction_Read, slot);
        return slot == 3 ? matches(SmkOpenAction_Full)
                         : matches(SmkOpenAction_Check, slot + 1);
    case SmkOpenAction_Read:
        return status != 0 ? matches(SmkOpenAction_Open, slot)
                           : matches(SmkOpenAction_End);
    case SmkOpenAction_Open:
        return matches(status != 0 ? SmkOpenAction_Timing : SmkOpenAction_NoDecoder, slot);
    case SmkOpenAction_Timing:
        if (status < 0 || micros <= 0.0)
            return matches(SmkOpenAction_NoTiming, slot);
        return matches(SmkOpenAction_Decode, slot, micros / 1000.0);
    case SmkOpenAction_Decode: return matches(SmkOpenAction_Enable, slot);
    case SmkOpenAction_Enable:
        return matches(status < 0 ? SmkOpenAction_NoVideo : SmkOpenAction_First, slot);
    case SmkOpenAction_First: return matches(SmkOpenAction_Clock, slot);
    case SmkOpenAction_Clock: return matches(SmkOpenAction_Start, slot);
    case SmkOpenAction_Start: return matches(SmkOpenAction_Success, slot, 0.0, auto_close != 0);
    case SmkOpenAction_NoTiming:
    case SmkOpenAction_NoVideo: return matches(SmkOpenAction_Close, slot);
    default: return matches(SmkOpenAction_End);
    }
}

inline bool smkSlots(uint8_t previous, uint8_t slot, uint8_t value,
                     int8_t status, uint8_t auto_close, uint8_t any,
                     SmkSlotsStep observed)
{
    const auto matches = [&](SmkSlotsAction action, uint8_t index = 0,
                             uint8_t carried = 0) {
        return observed.action == action && observed.slot == index &&
               observed.any == carried && observed.reserved == 0;
    };

    if (slot >= 4 && previous >= SmkSlotsAction_Check && previous <= SmkSlotsAction_Release)
        return matches(SmkSlotsAction_End);

    const uint8_t carried = any != 0 || previous == SmkSlotsAction_Blit;
    const auto nextCheck = [&] {
        return slot == 3 ? matches(SmkSlotsAction_End, 0, carried)
                         : matches(SmkSlotsAction_Check, slot + 1, carried);
    };

    switch (previous) {
    case SmkSlotsAction_Poll: return matches(SmkSlotsAction_Check);
    case SmkSlotsAction_Init: return matches(SmkSlotsAction_Reset);
    case SmkSlotsAction_Shutdown: return matches(SmkSlotsAction_Release);
    case SmkSlotsAction_Check:
        return value != 0 ? matches(SmkSlotsAction_Advance, slot, carried) : nextCheck();
    case SmkSlotsAction_Advance:
        if (status == 0 || status == -1)
            return matches(auto_close != 0 ? SmkSlotsAction_Close : SmkSlotsAction_Stop,
                           slot, carried);
        return matches(SmkSlotsAction_Blit, slot, 1);
    case SmkSlotsAction_Blit:
    case SmkSlotsAction_Stop:
    case SmkSlotsAction_Close: return nextCheck();
    case SmkSlotsAction_Reset:
    case SmkSlotsAction_Release:
        if (slot == 3)
            return matches(SmkSlotsAction_End);
        return matches(previous == SmkSlotsAction_Reset ? SmkSlotsAction_Reset
                                                       : SmkSlotsAction_Release, slot + 1);
    default: return matches(SmkSlotsAction_End);
    }
}

inline bool smkClose(uint8_t previous, uint8_t track, uint32_t value,
                     SmkCloseStep observed)
{
    const auto matches = [&](SmkCloseAction action, uint8_t index = 0) {
        return observed.action == action && observed.track == index;
    };

    if (track >= 7 && previous >= SmkCloseAction_Check && previous <= SmkCloseAction_Clear)
        return matches(SmkCloseAction_End);

    switch (previous) {
    case SmkCloseAction_Begin:
        return matches(value != 0 ? SmkCloseAction_Check : SmkCloseAction_End);
    case SmkCloseAction_Check:
        return matches(value != 0xffffffffu ? SmkCloseAction_Stop : SmkCloseAction_Clear, track);
    case SmkCloseAction_Stop: return matches(SmkCloseAction_Clear, track);
    case SmkCloseAction_Clear:
        return track == 6 ? matches(SmkCloseAction_Decoder)
                          : matches(SmkCloseAction_Check, track + 1);
    default: return matches(SmkCloseAction_End);
    }
}

inline bool smkFrame(uint8_t previous, int8_t status, uint32_t now,
                     uint32_t start, uint32_t frame, uint32_t target,
                     SmkFrameStep observed)
{
    const auto matches = [&](SmkFrameAction action, uint32_t value = 0) {
        return observed.action == action && observed.value == value &&
               observed.reserved[0] == 0 && observed.reserved[1] == 0 &&
               observed.reserved[2] == 0;
    };

    if (previous == SmkFrameAction_Begin)
        return matches(SmkFrameAction_Time, now - start);
    if ((previous == SmkFrameAction_Time || previous == SmkFrameAction_Next) &&
        status != 0 && status != -1 && frame != target)
        return matches(SmkFrameAction_Next, frame + uint32_t{1});
    return matches(SmkFrameAction_End);
}
} // namespace platform_calls
