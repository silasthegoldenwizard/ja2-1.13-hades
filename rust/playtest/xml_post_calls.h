#pragma once
#include <cstdint>

namespace xml_post_calls {
constexpr bool valid(const Ja2XmlFaceInput& input, const Ja2XmlFaceRows& output) noexcept {
    const bool preserve = input.face0 || input.eyes_x || input.eyes_y || input.mouth_x || input.mouth_y;
    for (unsigned i = 0; i < 200; ++i) {
        const auto old = input.index[i];
        if (output.index[i] != (old || (!i && preserve) ? old : UINT16_MAX)) return false;
    }
    return true;
}

constexpr bool valid(const Ja2XmlArchiveInput& input, const Ja2XmlArchivePlan& output) noexcept {
    unsigned src = 0;
    for (unsigned i = 0; i < output.kept; ++i) {
        while (src < 255 && input.face_id[src] == -1) ++src;
        if (src == 255 || output.source[i] != src) return false;
        ++src;
    }
    for (; src < 255; ++src)
        if (input.face_id[src] != -1) return false;
    for (unsigned i = output.kept; i < 255; ++i)
        if (output.source[i] != 255) return false;
    return true;
}
}
