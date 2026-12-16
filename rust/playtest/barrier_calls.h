#pragma once

#include <cfenv>
#include <cmath>
#include <cstdint>
#include <cstdlib>

namespace barrier_calls {
inline bool check(Ja2InputClip clip, Ja2CursorGeometry area, Ja2InputBarrier got) {
#if defined(__clang__)
#pragma STDC FENV_ACCESS ON
#endif
    const auto& a = area;
    if (!got.status || clip.left < 0 || clip.top < 0 ||
        clip.left >= clip.right || clip.top >= clip.bottom ||
        clip.right > a.width || clip.bottom > a.height ||
        a.width <= 0 || a.height <= 0 ||
        a.window_width <= 0 || a.window_height <= 0 ||
        a.pixel_width <= 0 || a.pixel_height <= 0 ||
        a.content_width <= 0 || a.content_height <= 0 ||
        a.x < 0 || a.y < 0 ||
        a.x > a.pixel_width - a.content_width ||
        a.y > a.pixel_height - a.content_height)
        return false;

    std::fenv_t saved;
    if (std::feholdexcept(&saved) != 0 || std::fesetenv(FE_DFL_ENV) != 0)
        std::abort();

    const auto edge = [](int pos, int logical, int offset, int content,
                         int window, int pixels, bool near) {
#if defined(__clang__)
#pragma STDC FENV_ACCESS ON
#endif
        const auto base = std::int64_t(offset) * logical + std::int64_t(pos) * content;
        const long double numerator = static_cast<long double>(base) * window;
        const long double denominator = static_cast<long double>(logical) * pixels;
        long double (*volatile round_edge)(long double) = near ? ::ceill : ::floorl;
        return static_cast<std::int64_t>(round_edge(numerator / denominator));
    };

    const auto x = edge(clip.left, a.width, a.x, a.content_width, a.window_width, a.pixel_width, true);
    const auto y = edge(clip.top, a.height, a.y, a.content_height, a.window_height, a.pixel_height, true);
    const auto w = edge(clip.right, a.width, a.x, a.content_width, a.window_width, a.pixel_width, false) - x;
    const auto h = edge(clip.bottom, a.height, a.y, a.content_height, a.window_height, a.pixel_height, false) - y;
    const std::uint32_t inexact = std::fetestexcept(FE_INEXACT) != 0;
    if (std::fesetenv(&saved) != 0)
        std::abort();

    return got.inexact == inexact &&
           (w <= 0 || h <= 0
                ? got.status == 1 && !got.x && !got.y && !got.width && !got.height
                : got.status == 2 && got.x == x && got.y == y &&
                  got.width == w && got.height == h);
}
}
