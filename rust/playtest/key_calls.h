#ifndef KEY_CALLS_OBSERVER_HPP
#define KEY_CALLS_OBSERVER_HPP

#include <cstdint>
#include <cstring>

namespace key_calls {
static_assert(sizeof(Ja2InputKeyboard)==3080);

namespace detail {

inline int side(int32_t scan) {
    switch (scan) {
    case 225: return 0;
    case 229: return 1;
    case 224: return 2;
    case 228: return 3;
    case 226: return 4;
    case 230: return 5;
    default: return -1;
    }
}

inline int normalized(int32_t scan, uint8_t num) {

    if (scan >= 4 && scan <= 29) return 65 + scan - 4;
    if (scan >= 30 && scan <= 38) return 49 + scan - 30;
    if (scan >= 58 && scan <= 69) return 112 + scan - 58;
    const int bank = num ? 0 : 11;
    if (scan >= 89 && scan <= 97) return 225 + bank + scan - 89;

    switch (scan) {
    case 39: return 48;
    case 40: case 88: return 13;
    case 41: return 27;
    case 42: return 8;
    case 43: return 9;
    case 44: return 32;
    case 45: return 189;
    case 46: return 187;
    case 47: return 219;
    case 48: return 221;
    case 49: return 220;
    case 51: return 186;
    case 52: return 222;
    case 53: return 192;
    case 54: return 188;
    case 55: return 190;
    case 56: return 191;
    case 57: return 20;
    case 71: return 145;
    case 72: return 19;
    case 73: return 245;
    case 74: return 252;
    case 75: return 254;
    case 76: return 246;
    case 77: return 247;
    case 78: return 249;
    case 79: return 251;
    case 80: return 250;
    case 81: return 248;
    case 82: return 253;
    case 83: return 144;
    case 84: return 111;
    case 85: return 106;
    case 86: return 109;
    case 87: return 107;
    case 98: return 223 + bank;
    case 99: return 224 + bank;
    default: return -1;
    }
}

inline int binding(int key) {
    constexpr uint8_t navigation[] =
        {0x2d, 0x2e, 0x23, 0x28, 0x22, 0x25, 0x27, 0x24, 0x26, 0x21};
    constexpr uint8_t keypad_navigation[] =
        {0x23, 0x28, 0x22, 0x25, 0x0c, 0x27, 0x24, 0x26, 0x21};
    if (key >= 245 && key <= 254) return navigation[key - 245];
    if (key >= 225 && key <= 233) return 0x61 + key - 225;
    if (key >= 236 && key <= 244) return keypad_navigation[key - 236];
    switch (key) {
    case 223: return 0x60;
    case 224: return 0x6e;
    case 234: return 0x2d;
    case 235: return 0x2e;
    default: return key;
    }
}

}

struct Before {
    Before(const Ja2InputKeyboard* state, const uint8_t* keys, uint8_t num, uint8_t down)
        : valid_(state != nullptr && keys != nullptr && num <= 1 && down <= 1) {
        if (valid_) {
            std::memcpy(&state_, state, sizeof state_);
            std::memcpy(keys_, keys, sizeof keys_);
        }
    }

    bool matches(const Ja2InputKeyboard* state, const uint8_t* keys,
                        int32_t scan, uint8_t num, uint8_t down,
                        Ja2InputKeyAction got) const {
        if (!valid_ || !state || !keys || num > 1 || down > 1) return false;

        constexpr uint8_t key_down = 0x01, key_up = 0x02, key_repeat = 0x04;
        Ja2InputKeyboard expected = state_;
        uint8_t expected_keys[256];
        std::memcpy(expected_keys, keys_, sizeof expected_keys);
        Ja2InputKeyAction action{};

        if (scan >= 0 && scan < 512) {
            const int m = detail::side(scan);
            if (m >= 0) {
                expected.sides[m] = down;
                expected_keys[16] = expected.sides[0] || expected.sides[1];
                expected_keys[17] = expected.sides[2] || expected.sides[3];
                expected_keys[18] = expected.sides[4] || expected.sides[5];
                expected.modifiers = static_cast<uint16_t>(
                    expected_keys[16] | (expected_keys[17] << 1) |
                    (expected_keys[18] << 2));
                action.accepted = 1;
            } else {
                auto& held = expected.scans[scan];
                const int key = held == 0 ? detail::normalized(scan, num)
                              : held >= 1 && held <= 256 ? held - 1 : -1;
                if (key >= 0 && key < 256) {
                    action.accepted = 1;
                    auto& count = expected.counts[key];
                    auto& pressed = expected_keys[key];
                    if (down) {
                        action.event = pressed ? key_repeat : key_down;
                        if (!held) {
                            held = key + 1;
                            ++count;
                        }
                        pressed = 1;
                    } else if (held) {
                        held = 0;
                        if (count) --count;
                        if (!count) {
                            pressed = 0;
                            action.event = key_up;
                        }
                    }
                    if (action.event) {
                        action.translation = static_cast<uint16_t>(
                            key + ((expected.modifiers & 1u) ? 256 : 0));
                    }
                }
            }
        }

        return got.accepted == action.accepted && got.event == action.event &&
               got.translation == action.translation &&
               std::memcmp(state, &expected, sizeof expected) == 0 &&
               std::memcmp(keys, expected_keys, sizeof expected_keys) == 0;
    }

private:
    bool valid_;
    Ja2InputKeyboard state_{};
    uint8_t keys_[256]{};
};

inline bool bound(const Ja2InputKeyboard* state, uint8_t code,
                  uint8_t buttons, uint8_t got) {
    if (!state || got > 1) return false;


    switch (code) {
    case 0x01: return got == ((buttons & 0x01u) != 0);
    case 0x02: return got == ((buttons & 0x02u) != 0);
    case 0x04: return got == ((buttons & 0x04u) != 0);
    case 0x05: return got == ((buttons & 0x08u) != 0);
    case 0x06: return got == ((buttons & 0x10u) != 0);
    case 0x10: return got == (state->sides[0] || state->sides[1]);
    case 0x11: return got == (state->sides[2] || state->sides[3]);
    case 0x12: return got == (state->sides[4] || state->sides[5]);
    case 0xa0: case 0xa1: case 0xa2: case 0xa3: case 0xa4: case 0xa5:
        return got == (state->sides[code - 0xa0] != 0);
    default: break;
    }

    for (const int32_t held : state->scans) {
        if (held >= 1 && held <= 256 && detail::binding(held - 1) == code)
            return got == 1;
    }
    return got == 0;
}

}

#endif
