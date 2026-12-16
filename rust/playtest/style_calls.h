#pragma once
#include <algorithm>
#include <cstdint>

namespace style_calls {

static_assert(sizeof(Ja2GuiStyle) == 28);
static_assert(sizeof(Ja2GuiEdit) == 16);
static_assert(sizeof(Ja2GuiCreate) == 16);

inline bool matches(Ja2GuiStyle state, Ja2GuiEdit edit, Ja2GuiStyle observed)
{
    constexpr std::uint32_t dirty_flag = 1024u;
    bool dirty = edit.op >= 1 && edit.op <= 12;

    switch (edit.op) {
    case 0:
    case 2: {
        Ja2GuiStyle reset{};
        reset.flags = state.flags;
        reset.shadow = reset.down = reset.down_shadow = -1;
        reset.hover = reset.hover_shadow = reset.width = -1;
        reset.x = reset.y = -1;
        reset.shift = 1;
        reset.disabled = 1;
        if (edit.op == 2) {
            reset.multi = state.multi;
            reset.disabled = state.disabled;
        }
        state = reset;
        break;
    }
    case 1:
        break;
    case 3:
        dirty = edit.x >= 0 && edit.x <= 3;
        if (dirty) state.disabled = edit.x;
        break;
    case 4:
        dirty = edit.a == -1 || edit.a > 0;
        if (dirty) state.width = edit.a;
        break;
    case 5:
        dirty = edit.font <= 65535u;
        if (dirty) state.font = static_cast<std::uint16_t>(edit.font);
        break;
    case 6:
        state.multi = edit.value;
        break;
    case 7:
        state.fore = edit.a;
        state.shadow = edit.b;
        break;
    case 8:
        state.down = edit.a;
        state.down_shadow = edit.b;
        break;
    case 9:
        state.hover = edit.a;
        state.hover_shadow = edit.b;
        break;
    case 10:
        state.align = edit.x >= -1 && edit.x <= 1 ? edit.x : std::int8_t{0};
        break;
    case 11:
        state.x = edit.x;
        state.y = edit.y;
        state.shift = edit.value;
        break;
    case 12:
        state.sub_x = edit.x;
        state.sub_y = edit.y;
        state.shift = edit.value;
        break;
    case 13:
    case 14:
        if (edit.font > 65535u) break;
        state.font = static_cast<std::uint16_t>(edit.font);
        state.fore = edit.a;
        state.shadow = edit.b;
        if (edit.op == 14) {
            state.down = edit.c;
            state.down_shadow = edit.d;
            state.align = edit.x;
        }
        break;
    default:
        break;
    }

    if (dirty) state.flags |= dirty_flag;

    return observed.flags == state.flags &&
           observed.font == state.font &&
           observed.fore == state.fore &&
           observed.shadow == state.shadow &&
           observed.down == state.down &&
           observed.down_shadow == state.down_shadow &&
           observed.hover == state.hover &&
           observed.hover_shadow == state.hover_shadow &&
           observed.width == state.width &&
           observed.align == state.align &&
           observed.x == state.x && observed.y == state.y &&
           observed.sub_x == state.sub_x && observed.sub_y == state.sub_y &&
           observed.shift == state.shift &&
           observed.multi == state.multi &&
           observed.disabled == state.disabled;
}

inline bool created(std::uint8_t kind, std::uint32_t image, std::uint32_t flags,
                    std::uint32_t font, std::int16_t width, std::int16_t height,
                    Ja2GuiCreate observed)
{
    constexpr std::uint32_t allowed = 4u | 512u | 4096u | 8192u | 32768u;
    constexpr std::uint32_t no_image = 0xffff'ffffu;
    Ja2GuiCreate expected{};

    switch (kind) {
    case 0:
        if ((flags & ~allowed) || font > 65535u || (image > 39u && image != no_image)) break;
        expected = {
            image == no_image ? 0u : image,
            flags | 32u,
            static_cast<std::uint16_t>(std::max<int>(4, width)),
            static_cast<std::uint16_t>(std::max<int>(3, height)),
            1u
        };
        break;
    case 1:
        if (flags & ~allowed) break;
        expected = {image, flags, 0, 0, 1u};
        break;
    case 2:
        if ((flags & ~(allowed | 65536u)) || image > 0x7fff'ffffu || font > 65535u) break;
        expected = {image, flags, 0, 0, 1u};
        break;
    case 3:
        if (width < 0 || height < 0) break;
        expected = {no_image, 64u, static_cast<std::uint16_t>(width),
                    static_cast<std::uint16_t>(height), 1u};
        break;
    default:
        break;
    }

    return observed.image == expected.image &&
           observed.flags == expected.flags &&
           observed.width == expected.width &&
           observed.height == expected.height &&
           observed.valid == expected.valid;
}

} // namespace style_calls
