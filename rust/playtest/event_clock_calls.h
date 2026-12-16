#pragma once
#include <cstdint>

inline bool tickMismatch(const Ja2EventTick& observed, uint32_t now, uint32_t anchor, uint32_t processed, uint32_t slices, uint8_t previous, uint8_t resolution, uint32_t rate)
{
    uint32_t action = 0;
    uint32_t amount = 0;
    if (previous && resolution && rate) {
        uint32_t floor = uint32_t(uint64_t(now) - 1000u);
        if (floor > anchor) anchor = floor;
        uint32_t elapsed = uint32_t(uint64_t(now) - anchor);
        if (resolution == 1 && elapsed >= 1000u) {
            anchor = now;
            slices = processed = 0;
            action = 1;
        } else if (resolution > 1) {
            if (previous != resolution) {
                slices = uint32_t(uint64_t(slices) * resolution) / previous;
                processed = uint32_t(uint64_t(processed) * resolution) / previous;
                previous = resolution;
            }
            uint32_t period = 1000000u / resolution;
            uint32_t next = uint32_t(uint64_t(slices) + 1u);
            uint32_t threshold = uint32_t(uint64_t(period) * next) / 1000u;
            if (elapsed >= threshold) {
                slices = uint32_t(uint64_t(elapsed) * 1000u) / period;
                uint32_t target = uint32_t(uint64_t(rate) * slices) / resolution;
                amount = target > processed ? target - processed : 0;
                action = 2;
            }
        }
    }
    return observed.anchor != anchor || observed.processed != processed ||
           observed.slices != slices || observed.previous != previous ||
           observed.action != action || observed.amount != amount;
}

inline bool finishMismatch(const Ja2EventFinish& observed, uint32_t total, uint32_t slices, uint32_t rate, uint8_t resolution)
{
    uint32_t processed = total;
    uint32_t rollover = 0;
    if (rate && total >= rate) {
        rollover = 1;
        processed = total % rate;
        slices = resolution ? slices % resolution : 0;
    }
    return observed.processed != processed || observed.slices != slices ||
           observed.rollover != rollover;
}
