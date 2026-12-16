#pragma once
#include "ja2_audio.h"
#include <cstdint>

namespace media_check {
inline bool read(std::uint32_t size, std::uint32_t position, std::uint64_t total,
                 std::int32_t requested, std::uint8_t dest, Ja2MediaRead got)
{
    const unsigned status = requested <= 0 || !dest ? 1u : position >= size ? 2u : 0u;
    std::uint32_t count = 0, first = 0, following = 0;
    if (!status) {
        count = static_cast<std::uint32_t>(requested);
        if (count > size - position) count = size - position;
        first = position > INT32_MAX ? INT32_MAX : position;
        following = position - first;
    }
    return got.status == status && !got.reserved && got.position == position + count &&
           got.total == total + count && got.count == count &&
           got.first == first && got.following == following;
}

inline bool seek(std::uint32_t size, std::uint32_t position, std::int64_t offset,
                 std::int32_t whence, Ja2MediaSeek got)
{
    if (whence & 0x10000)
        return got.status == 2 && got.position == position && got.value == size;
    const auto origin = whence & ~0x20000;
    const std::int64_t base = origin == 1 ? position : origin == 2 ? size : 0u;
    if (origin < 0 || origin > 2 || offset > size - base || offset < -base)
        return got.status == 1 && got.position == position && got.value == 0;
    return got.status == 0 && got.value == base + offset && got.position == base + offset;
}
}
