#pragma once

#include <cstddef>
#include <cstdint>
#include <cwchar>

namespace imp_calls {

// The four English labels each fit one line. Only the immediately following
// font call may consume the result of a complete scan of that same text.
struct Line {
    enum class Phase { Empty, Scan, Measure, Complete, Aligned };
    Phase phase{};
    std::uint32_t codes[64]{};
    std::size_t length{}, position{};
    std::int32_t offset{};

    void step(std::size_t cursor, std::size_t remaining, std::uint32_t code, int limit,
              bool measured, unsigned action, std::size_t end, std::size_t next) {
        if (!cursor && !measured) {
            length = remaining;
            position = 0;
            phase = Phase::Scan;
        }
        if (limit == 95 && length && length <= 64 && remaining == length && cursor == position) {
            if (!measured && phase == Phase::Scan) {
                if (position < length && code && action == 1) {
                    codes[position] = code;
                    phase = Phase::Measure;
                    return;
                }
                if (position == length && !code && action == 3 && end == length && next == length) {
                    phase = Phase::Complete;
                    return;
                }
            } else if (measured && phase == Phase::Measure && position < length &&
                       code == codes[position] && action == 2) {
                ++position;
                phase = Phase::Scan;
                return;
            }
        }
        phase = Phase::Empty;
    }

    void align(int wrap, int pixels, int justification, std::int32_t dx) {
        const int gap = wrap - pixels;
        const int expected = justification == 1 ? gap : justification == 0 ? (gap + 1) / 2 : 0;
        phase = phase == Phase::Complete && wrap == 95 && dx == expected ? Phase::Aligned : Phase::Empty;
        offset = dx;
    }

    bool take(const wchar_t* text, int dx) {
        const bool ready = phase == Phase::Aligned;
        phase = Phase::Empty;
        if (!ready || !text || offset != dx || std::wcslen(text) != length) return false;
        for (std::size_t i = 0; i < length; ++i)
            if (static_cast<std::uint32_t>(text[i]) != codes[i]) return false;
        return true;
    }
};

inline thread_local Line line;
}
