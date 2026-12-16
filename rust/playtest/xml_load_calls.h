#pragma once
#include <cstdint>

namespace xml_load_calls {
namespace detail {
constexpr bool valid_tags(std::uint8_t schema, std::uint8_t phase,
                          std::uint8_t status) noexcept {
    return schema < 13 && phase < 13 &&
           status <= (phase == 1 ? 2 :
                      phase == 3 || phase == 4 || phase == 9 || phase == 12 ? 1 : 0);
}
}

constexpr bool valid(std::uint8_t schema, std::uint8_t localized,
                     std::uint8_t phase, std::uint8_t status,
                     std::uint32_t size, Ja2XmlLoadStep observed) noexcept {
    Ja2XmlLoadStep expected{};
    expected.action = 13;
    const bool fits = size <= 0x7fffffffU;
    const bool requires_fit = phase == 3 || phase == 4 || phase == 5 ||
                              phase == 7 || phase == 8;
    if (detail::valid_tags(schema, phase, status) && (fits || !requires_fit)) {
        switch (phase) {
        case 0: expected.action = 1; break;
        case 1:
            if (status == 0) {
                if (schema <= 4 || schema == 7 || schema == 9 || schema == 11)
                    expected.result = localized;
            } else {
                expected.action = status == 1 ? 6 : 2;
            }
            break;
        case 2:
            expected.action = fits ? 3 : 6;
            if (fits) expected.value = size + 1U;
            break;
        case 3:
            expected.action = status == 0 ? 6 : 4;
            if (status == 1) expected.value = size;
            break;
        case 4:
            expected.action = status == 0 ? 6 : 5;
            if (status == 1) expected.value = size;
            break;
        case 5: expected.action = 7; break;
        case 6: break;
        case 7: expected.action = 8; break;
        case 8: expected.action = 9; expected.value = size; break;
        case 9: expected.action = status == 0 ? 10 : 11; break;
        case 10: break;
        case 11: expected.action = 12; break;
        case 12: expected.result = status; break;
        }
    }
    return observed.value == expected.value && observed.action == expected.action &&
           observed.result == expected.result && observed.reserved == expected.reserved;
}

constexpr unsigned bucket(std::uint8_t schema, std::uint8_t phase,
                          std::uint8_t status) noexcept {
    if (!detail::valid_tags(schema, phase, status)) return 31;
    switch (phase) {
    case 0: return schema;
    case 1: return 13U + status;
    case 2: return 16;
    case 3: return 17U + status;
    case 4: return 19U + status;
    case 5: return 21;
    case 6: return 22;
    case 7: return 23;
    case 8: return 24;
    case 9: return 25U + status;
    case 10: return 27;
    case 11: return 28;
    case 12: return 29U + status;
    default: return 31;
    }
}
}
