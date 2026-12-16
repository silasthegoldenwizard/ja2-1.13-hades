#pragma once
#include <cstdint>
#include <cstddef>

namespace registry_calls {
inline bool registration(std::uint16_t next_id, std::int8_t priority,
                         std::uint16_t cursor, std::uint8_t movement,
                         std::uint8_t button, std::size_t count,
                         Ja2MemberReader read, Ja2InputRegistration got) {
    Ja2InputRegistration want{count, 0, 0, 0, next_id, -1};
    if (next_id != 0 && (count == 0 || read != nullptr)) {
        auto candidate = next_id;
        for (unsigned attempt = 0; attempt < 65535; ++attempt) {
            std::size_t i = 0;
            for (; i < count; ++i)
                if (read(i).id == candidate) break;
            const auto successor = static_cast<std::uint16_t>(
                candidate == 65535 ? 1 : candidate + 1);
            if (i == count) {
                want.id = candidate;
                want.next_id = successor;
                want.priority = priority == -1 ? 31 : (priority < 0 ? 0 : priority);
                want.flags = 0x50u | (movement ? 4u : 0u) |
                             (button ? 8u : 0u) | (cursor != 65534 ? 2u : 0u);
                for (std::size_t row = 0; row < count; ++row) {
                    if (read(row).priority <= want.priority) {
                        want.index = row;
                        break;
                    }
                }
                break;
            }
            candidate = successor;
        }
    }
    return got.index == want.index && got.flags == want.flags &&
           got.priority == want.priority && got.id == want.id &&
           got.next_id == want.next_id && got.rect == want.rect;
}

inline bool mutation(Ja2InputArea area, std::uint32_t flags,
                     std::int8_t priority, std::uint8_t op,
                     std::int8_t requested, std::uint8_t current,
                     Ja2InputMutation got) {
    Ja2InputMutation want{flags, area.left, area.top, area.right, area.bottom,
                          priority, 0, 0};
    switch (op) {
    case 0: want.flags |= 0x40u; break;
    case 1: want.flags &= ~0x40u; break;
    case 2:
        if (requested) want.flags |= 0x800u;
        else want.flags &= ~0x800u;
        break;
    case 3: want.priority = requested == -1 ? 31 : requested; break;
    case 4:
    case 5: {
        const std::int32_t dx = op == 4 ? std::int32_t(area.x) - area.left : area.x;
        const std::int32_t dy = op == 4 ? std::int32_t(area.y) - area.top : area.y;
        const std::int32_t left = area.left + dx, right = area.right + dx;
        const std::int32_t top = area.top + dy, bottom = area.bottom + dy;
        const auto fits = [](std::int32_t v) { return v >= -32768 && v <= 32767; };
        if (fits(left) && fits(top) && fits(right) && fits(bottom)) {
            want.left = static_cast<std::int16_t>(left);
            want.top = static_cast<std::int16_t>(top);
            want.right = static_cast<std::int16_t>(right);
            want.bottom = static_cast<std::int16_t>(bottom);
        }
        break;
    }
    default: break;
    }
    want.changed = want.flags != flags || want.priority != priority ||
                   want.left != area.left || want.top != area.top ||
                   want.right != area.right || want.bottom != area.bottom;
    want.reset = want.changed && current && (op == 1 || op == 2 || op == 4 || op == 5);
    return got.flags == want.flags && got.left == want.left &&
           got.top == want.top && got.right == want.right &&
           got.bottom == want.bottom && got.priority == want.priority &&
           got.changed == want.changed && got.reset == want.reset;
}
}
