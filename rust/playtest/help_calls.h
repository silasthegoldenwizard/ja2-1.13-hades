#pragma once
#include <cstdint>

namespace help_calls {

inline bool control(std::uint8_t op, std::int16_t delay, std::uint8_t show,
                    std::int16_t requested, Ja2InputHelp got) {
    bool visible = show != 0;
    std::uint8_t effect = 0;
    switch (op) {
        case 0: effect = 1; break;
        case 1: effect = 2; break;
        case 2: delay = requested < 0 ? 0 : requested; break;
        case 3:
            effect = visible ? 0 : 2;
            visible = true;
            break;
        case 4:
            visible = false;
            effect = 2;
            break;
        case 5: visible = true; break;
        default: break;
    }
    return got.mask == ~std::uint32_t{0x780} && got.rect == -1 &&
           got.delay == delay && got.show == static_cast<std::uint8_t>(visible) &&
           got.effect == effect;
}

inline bool frame(std::uint64_t now, std::uint64_t previous, std::uint32_t flags,
                  std::int16_t timer, std::uint16_t buttons, std::uint8_t show,
                  std::uint8_t highlights, std::uint8_t text, Ja2InputHelpFrame got) {
    const bool eligible = show != 0 && highlights != 0 && text != 0 &&
                          (flags & 1u) != 0 && (flags & 0x840u) != 0 && buttons == 0;
    const bool write = eligible && timer > 0;
    const bool draw = eligible && timer <= 0;
    if (write) {
        const std::uint64_t elapsed = now >= previous ? now - previous : 0;
        const auto remaining = static_cast<std::uint64_t>(timer);
        timer = elapsed >= remaining ? 0 : static_cast<std::int16_t>(remaining - elapsed);
    }
    return got.mask == ~std::uint32_t{0x780} && got.rect == -1 &&
           got.timer == timer && got.write_timer == static_cast<std::uint8_t>(write) &&
           got.draw == static_cast<std::uint8_t>(draw);
}

}
