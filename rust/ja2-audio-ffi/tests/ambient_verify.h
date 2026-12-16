#pragma once

#include "ja2_audio.h"

#include <cstddef>
#include <cstdint>
#include <cstdio>
#include <cstring>
#include <type_traits>

namespace ambient_check {

static_assert(std::is_standard_layout_v<Ja2AudioAmbientFile> &&
              std::is_standard_layout_v<Ja2AudioAmbientWire> &&
              std::is_standard_layout_v<Ja2AudioAmbientRecord> &&
              std::is_standard_layout_v<Ja2AudioAmbientPeriod>);

static_assert(sizeof(Ja2AudioAmbientFile) == 16 && alignof(Ja2AudioAmbientFile) == 1 &&
              offsetof(Ja2AudioAmbientFile, bytes) == 0 &&
              std::is_same_v<decltype(Ja2AudioAmbientFile::bytes), std::uint8_t[16]>);
static_assert(sizeof(Ja2AudioAmbientWire) == 116 && alignof(Ja2AudioAmbientWire) == 1 &&
              offsetof(Ja2AudioAmbientWire, bytes) == 0 &&
              std::is_same_v<decltype(Ja2AudioAmbientWire::bytes), std::uint8_t[116]>);
static_assert(sizeof(Ja2AudioAmbientRecord) == 120 && alignof(Ja2AudioAmbientRecord) == 4 &&
              offsetof(Ja2AudioAmbientRecord, min_time) == 0 &&
              offsetof(Ja2AudioAmbientRecord, max_time) == 4 &&
              offsetof(Ja2AudioAmbientRecord, category) == 8 &&
              offsetof(Ja2AudioAmbientRecord, filename) == 9 &&
              offsetof(Ja2AudioAmbientRecord, padding) == 109 &&
              offsetof(Ja2AudioAmbientRecord, volume) == 112 &&
              offsetof(Ja2AudioAmbientRecord, ok) == 116);
static_assert(sizeof(Ja2AudioAmbientPeriod) == 8 && alignof(Ja2AudioAmbientPeriod) == 4 &&
              offsetof(Ja2AudioAmbientPeriod, start) == 0 &&
              offsetof(Ja2AudioAmbientPeriod, length) == 4 &&
              std::is_same_v<decltype(Ja2AudioAmbientPeriod::start), std::uint32_t> &&
              std::is_same_v<decltype(Ja2AudioAmbientPeriod::length), std::uint32_t>);

inline bool file(std::uint8_t id, const Ja2AudioAmbientFile& observed) noexcept {
    char expected[16]{};
    const int n = std::snprintf(expected, sizeof expected, "AMBIENT\\%u.bad", unsigned(id));
    return n >= 0 && n < 16 && std::memcmp(expected, observed.bytes, sizeof expected) == 0;
}

inline bool record(const Ja2AudioAmbientWire& raw, const Ja2AudioAmbientRecord& observed) noexcept {
    // Die ersten 116 Bytes haben das P710-Layout einschließlich der drei Füllbytes.
    constexpr char prefix[] = "AMBIENT\\";
    constexpr auto count = sizeof prefix - 1;
    const auto* name = raw.bytes + 9;
    const auto* end = static_cast<const std::uint8_t*>(std::memchr(name, 0, 100 - count));
    Ja2AudioAmbientRecord expected{};
    if (end) {
        std::memcpy(&expected, raw.bytes, sizeof raw.bytes);
        std::memcpy(expected.filename, prefix, count);
        std::memcpy(expected.filename + count, name, end - name + 1);
        expected.ok = 1;
    }
    return std::memcmp(&observed, &expected, sizeof expected) == 0;
}

inline bool period(std::uint8_t category, const Ja2AudioAmbientPeriod& observed) noexcept {
    constexpr std::uint32_t starts[] = {
        6 * 60 + 47, 7 * 60 + 5, 20 * 60 + 57, 21 * 60 + 15, 24 * 60 + 6 * 60 + 47
    };
    if (category >= 4) return observed.start == 0 && observed.length == 0;
    return observed.start == starts[category] &&
           observed.length == starts[category + 1] - starts[category];
}

} // namespace ambient_check
