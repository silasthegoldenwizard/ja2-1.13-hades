#pragma once

#include <cstdint>

namespace envelope_calls {
inline bool row(int16_t x, int16_t y, uint8_t index, int32_t hover, uint8_t read,
                uint8_t version, uint32_t date, const Ja2EnvelopeRow& r)
{
    const int top = y + 94 + 19 * index;
    unsigned sender = 0;
    switch (version) {
        case 0: case 4: case 5: case 6: case 7: case 18: sender = 1; break;
        case 1: case 2: case 3: sender = 2; break;
    }
    return index < 18 && r.icon_x == x + 128 && r.icon_y == top + 2 && r.icon == !read &&
           r.subject_x == x + 286 && r.sender_x == x + 176 && r.date_x == x + 539 &&
           r.clip_top == uint16_t(top) && r.text_y == uint16_t(top + 4) &&
           r.day == int32_t(date) / (24 * 60) && r.bold == !read && r.sender == sender &&
           r.ink == (index == hover ? 203 : read ? 0 : 163);
}
}
