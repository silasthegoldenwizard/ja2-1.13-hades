#pragma once
#include <cerrno>
#include <cstddef>
#include <cstdint>
#include <cstring>
#include <stdexcept>
#include <string>

static_assert(sizeof(Ja2IniTokens) == 512 && offsetof(Ja2IniTokens, bytes) == 0);
static_assert(sizeof(Ja2IniWords) == 1036 && offsetof(Ja2IniWords, values) == 0);
static_assert(offsetof(Ja2IniWords, count) == 1024 &&
              offsetof(Ja2IniWords, report) == 1028 &&
              offsetof(Ja2IniWords, status) == 1032);
static_assert(sizeof(int) == sizeof(uint32_t) && sizeof(float) == sizeof(uint32_t));

inline bool iniNumbersMatch(int incoming, const Ja2IniTokens& tokens, std::size_t length, uint8_t kind,
                            const Ja2IniWords& observed) {
    struct RestoreErrno { int saved; ~RestoreErrno() { errno = saved; } };
    const RestoreErrno restore{errno};
    Ja2IniWords expected{};
    int expectedErrno = incoming;
    if (length == 0 || length > sizeof(tokens.bytes) || kind > 1 ||
        tokens.bytes[length - 1] != 0) {
        expected.status = 1;
    } else {
        const auto* p = tokens.bytes;
        const auto* end = p + length;
        while (p != end) {
            const auto* z = static_cast<const uint8_t*>(
                std::memchr(p, 0, static_cast<std::size_t>(end - p)));
            if (!z || expected.count >= 256) return false;
            const std::string token(reinterpret_cast<const char*>(p), static_cast<std::size_t>(z - p));
            errno = expectedErrno;
            try {
                uint32_t& word = expected.values[expected.count];
                if (kind == 0) {
                    const int value = std::stoi(token, nullptr, 10);
                    std::memcpy(&word, &value, sizeof(word));
                } else {
                    const float value = std::stof(token);
                    std::memcpy(&word, &value, sizeof(word));
                }
                ++expected.count;
            } catch (const std::invalid_argument&) {
                expected.report = 1;
            } catch (const std::out_of_range&) {
                expected.report = 1;
            }
            expectedErrno = errno;
            if (expected.report != 0) break;
            p = z + 1;
        }
    }
    return restore.saved == expectedErrno && !observed.status && !expected.status &&
           observed.count == expected.count && observed.report == expected.report &&
           std::memcmp(observed.values, expected.values, sizeof(expected.values)) == 0;
}
