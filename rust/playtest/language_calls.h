#pragma once
#include <cstdint>
#include <cstring>

namespace language_calls {
inline bool valid(const Ja2XmlLanguageInput& input, Ja2XmlLanguage result) {
    constexpr const char* names[] = {"ENGLISH", "GERMAN", "RUSSIAN", "DUTCH", "POLISH", "FRENCH", "ITALIAN", "CHINESE"};
    if (input.length > 8) return false;
    for (unsigned i = 0; i < 8; ++i) {
        if (std::strlen(names[i]) != input.length) continue;
        unsigned n = 0;
        while (n < input.length && input.name[n] == input.alphabet[names[i][n] - 'A']) ++n;
        if (n == input.length) return result.known == 1 && result.tag == i;
    }
    return result.known == 0 && result.tag == 0;
}

inline bool valid(std::uint8_t tag, const Ja2XmlLocale& result) {
    constexpr char prefixes[][9] = {"", "German.", "Russian.", "Dutch.", "Polish.", "French.", "Italian.", "Chinese."};
    return tag < 8 && result.rows == (tag == 7 ? 6 : 9) &&
           std::memcmp(result.prefix, prefixes[tag], 9) == 0;
}
}
