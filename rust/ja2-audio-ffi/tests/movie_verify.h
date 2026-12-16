#pragma once
#include "ja2_audio.h"

#include <cstdint>
#include <limits>

namespace movie_check {
using std::int32_t;
using std::int64_t;
using std::uint32_t;
using std::uint64_t;

inline bool layout(int32_t width, int32_t height, Ja2MovieLayout result) {
    uint32_t pitch = 0, bytes = 0;
    if (width >= 1 && width <= 4096 && height >= 1 && height <= 4096 &&
        width * height <= 4096 * 2160) {
        pitch = (static_cast<uint32_t>(width) + 31) / 32 * 64;
        bytes = pitch * static_cast<uint32_t>(height);
    }
    return result.pitch == pitch && result.bytes == bytes;
}

inline bool cadence(int32_t num, int32_t den, uint32_t result) {
    if (num <= 0 || den <= 0 || static_cast<int64_t>(num) * 10 < den ||
        num > static_cast<int64_t>(den) * 1000) return result == 0;
    const auto divisor = static_cast<uint64_t>(num);
    const uint64_t scaled = 1000u * static_cast<uint64_t>(den);
    const uint64_t rounded = scaled / divisor + (2 * (scaled % divisor) >= divisor);
    return result == rounded;
}

namespace detail {
inline Ja2MovieTime clock(Ja2MovieClock in) {
    constexpr auto missing = std::numeric_limits<int64_t>::min();
    constexpr auto maxPts = std::numeric_limits<int64_t>::max();
    constexpr uint64_t maxTime = std::numeric_limits<uint32_t>::max();
    auto first = in.first;
    const auto action = [&first](uint32_t code) -> Ja2MovieTime {
        return {first, 0, 0, 0, code, 0};
    };

    if (in.previous > 2 || in.reserved != 0) return action(7);

    uint64_t at = in.next;
    uint64_t duration = in.default_ms;
    if (in.previous == 2) {
        at = in.at;
        if (in.ms > 0) duration = static_cast<uint64_t>(in.ms);
    } else {
        if (in.previous == 1) {
            if (in.ms < 0 || static_cast<uint64_t>(in.ms) < in.last) return action(4);
            at = static_cast<uint64_t>(in.ms);
        } else if (in.pts != missing) {
            if (first == missing) first = in.pts;
            if (in.pts < first || (first < 0 && in.pts > maxPts + first)) return action(3);
            return {first, in.pts - first, 0, 0, 1, 0};
        }
        if (in.duration > 0) return {first, in.duration, at, 0, 2, 0};
    }

    if (at > maxTime || duration > 10000 || duration > maxTime - at) return action(5);
    return {first, 0, at, duration, 6, 0};
}
} // namespace detail

inline bool time(Ja2MovieClock input, Ja2MovieTime result) {
    const auto want = detail::clock(input);
    return result.first == want.first && result.scale == want.scale &&
           result.at == want.at && result.duration == want.duration &&
           result.action == want.action && result.reserved == want.reserved;
}

inline bool step(uint32_t previous, uint32_t status, uint32_t flags, uint32_t work,
                 int32_t packet_bytes, int32_t packet_stream, int32_t stream,
                 Ja2MovieStep result) {
    const auto next = [&]() -> Ja2MovieStep {
        const auto keep = [work](uint32_t action) -> Ja2MovieStep { return {action, work}; };
        const auto receive = [work]() -> Ja2MovieStep {
            return work >= 65536u ? Ja2MovieStep{17, work} : Ja2MovieStep{1, work + 1};
        };
        if (flags > 31 || status > 3) return keep(18);
        switch (previous) {
        case 0:
            if (flags & 1u) return keep(4);
            if (flags & 2u) return keep(5);
            return receive();
        case 1:
            switch (status) {
            case 0: return keep(2);
            case 1: return keep(3);
            case 2:
                if (!(flags & 4u)) return keep(10);
                return keep((flags & 8u) ? 7u : 8u);
            default: return keep(6);
            }
        case 8:
            return status <= 1 ? receive() : keep(9);
        case 10:
            if (status == 1) return keep(11);
            if (status != 0) return keep(12);
            if (packet_bytes < 0 || packet_bytes > 32 * 1024 * 1024 || (flags & 16u))
                return keep(13);
            return keep(packet_stream == stream ? 15u : 14u);
        case 11:
        case 14:
            return receive();
        case 15:
            return status == 0 ? receive() : keep(16);
        default:
            return keep(18);
        }
    }();
    return result.action == next.action && result.work == next.work;
}
} // namespace movie_check
