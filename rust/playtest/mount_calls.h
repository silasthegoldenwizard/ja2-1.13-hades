#pragma once
#include <string_view>

namespace mount_calls {
inline bool step(unsigned phase, unsigned writable, unsigned result, unsigned more, Ja2IniMount observed) {
    constexpr unsigned actions[8][8] = {
        {10, 1, 0, 0, 0, 0, 0, 0},
        {11, 11, 2, 1, 0, 0, 0, 0},
        {12, 3, 0, 0, 0, 0, 0, 0},
        {5, 0, 104, 0, 105, 0, 113, 0},
        {14, 6, 0, 0, 114, 106, 0, 0},
        {107, 6, 3, 6, 108, 106, 103, 106},
        {0, 0, 0, 0, 108, 103, 0, 0},
        {0, 0, 0, 0, 115, 0, 109, 0}
    };
    if (phase >= 8 || writable > 1 || result > 1 || more > 1) return false;
    const auto code = actions[phase][4 * writable + 2 * result + more];
    return code && observed.action == code % 100 && observed.writable == code / 100;
}

inline bool path(const uint8_t* data, size_t length, uint32_t observed) {
    if (!length) return observed == 0;
    if (!data) return false;
    const std::string_view name(reinterpret_cast<const char*>(data), length);
    if (name.front() == '/' || name.front() == '\\' || name.find(':') != name.npos)
        return observed == 1;
    for (size_t i = 0; i < length;) {
        const auto end = name.find_first_of("/\\", i);
        if (name.substr(i, end - i) == "..") return observed == 2;
        if (end == name.npos) break;
        i = end + 1;
    }
    return observed == 0;
}
}
