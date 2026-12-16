#ifndef JA2_INPUT_CALLS_OBSERVER_HPP
#define JA2_INPUT_CALLS_OBSERVER_HPP

#include <cstdint>
#include <cstring>

namespace input_calls {
namespace detail {

static_assert(sizeof(Ja2InputAtom) == 16);

inline Ja2InputRing model{};

inline uint16_t next(uint16_t index) {
    return static_cast<uint16_t>((index + 1u) & 255u);
}

inline bool is_mouse(uint16_t event) {
    switch (event) {
        case 0x0008: case 0x0010: case 0x0040:
        case 0x0080: case 0x0100: case 0x0200:
        case 0x0400: case 0x0800: case 0x1000:
        case 0x2000: case 0x4000: case 0x8000:
        case 0x8010: case 0x8020: case 0x8030:
        case 0x8040: case 0x8050: case 0x8060:
            return true;
        default:
            return false;
    }
}

inline bool same_ring(const Ja2InputRing& actual) {
    return actual.head == model.head &&
           actual.tail == model.tail &&
           actual.count == model.count &&
           std::memcmp(actual.cells, model.cells, sizeof model.cells) == 0;
}

}

inline bool queue(const Ja2InputRing* ring, Ja2InputAtom incoming,
                  uint32_t mask, uint8_t operation,
                  const Ja2InputQueue& observed) {
    if (!ring || operation > 7)
        return false;

    auto& m = detail::model;
    Ja2InputQueue expected{};

    switch (operation) {
        case 0:
            if (m.count < 256) {
                m.cells[m.tail] = incoming;
                m.tail = detail::next(m.tail);
                ++m.count;
                expected.success = 1;
            }
            break;

        case 1:
        case 2:
        case 3:
        case 4:
            if (m.count != 0) {
                const auto& front = m.cells[m.head];
                const bool match = operation == 1 ||
                    (operation == 4 ? detail::is_mouse(front.event)
                                    : (front.event & mask) != 0);

                expected.success = match;
                expected.copy = operation != 3 && (operation == 2 || match);
                if (expected.copy)
                    expected.atom = front;
                if (match && operation != 3) {
                    m.head = detail::next(m.head);
                    --m.count;
                }
            }
            break;

        case 5:
            m.head = m.tail = m.count = 0;
            expected.success = 1;
            break;

        case 6:
            expected.success = m.count == 0;
            break;

        case 7:
            expected.success = m.count < 256;
            break;
    }

    return detail::same_ring(*ring) &&
           observed.success == expected.success &&
           observed.copy == expected.copy &&
           std::memcmp(&observed.atom, &expected.atom, sizeof expected.atom) == 0;
}

inline bool pending(const Ja2InputRing* ring, const Ja2InputReleases& observed) {
    if (!ring || !detail::same_ring(*ring))
        return false;

    const auto& m = detail::model;
    if (observed.count != m.count)
        return false;

    auto slot = m.head;
    for (unsigned i = 0; i < 256; ++i) {
        uint16_t event = 0;
        uint32_t param = 0;
        if (i < m.count) {
            event = m.cells[slot].event;
            param = m.cells[slot].param;
            slot = detail::next(slot);
        }
        if (observed.events[i] != event || observed.params[i] != param)
            return false;
    }
    return true;
}

} // namespace input_calls

#endif
