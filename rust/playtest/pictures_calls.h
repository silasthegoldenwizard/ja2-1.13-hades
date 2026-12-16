#pragma once

#include <cstdint>

namespace pictures_calls {
namespace detail {

inline bool bit(const std::uint64_t (&words)[4], std::uint32_t index)
{
    return (words[index / 64] & (std::uint64_t{1} << (index % 64))) != 0;
}

inline void set(std::uint64_t (&words)[4], std::uint32_t index, bool value)
{
    const auto mask = std::uint64_t{1} << (index % 64);
    auto& word = words[index / 64];
    word = value ? word | mask : word & ~mask;
}

inline bool equal(const Ja2PictureLedger& a, const Ja2PictureLedger& b)
{
    for (unsigned i = 0; i < 4; ++i) {
        if (a.owned[i] != b.owned[i] || a.pending[i] != b.pending[i]) {
            return false;
        }
    }
    return true;
}

inline Ja2PictureAdded reference_add(
    Ja2PictureLedger ledger, Ja2PictureMask occupied, Ja2InputFrames frames,
    std::uint16_t count, std::uint8_t kind, const void* context, Ja2ReadFrame read)
{
    const Ja2PictureAdded failure{ledger, -1, 0, 0, 0};
    if (!read || count == 0 || kind > 2) {
        return failure;
    }

    const std::int32_t indices[]{
        frames.gray, frames.off, frames.off_hover, frames.on, frames.on_hover
    };
    std::int32_t width = 0;
    std::int32_t height = 0;
    for (const auto index : indices) {
        if (index == -1) {
            continue;
        }
        if (index < 0 || index >= count) {
            return failure;
        }
        const auto frame = read(context, static_cast<std::uint16_t>(index));
        const auto right = std::int32_t{frame.width} + frame.x;
        const auto bottom = std::int32_t{frame.height} + frame.y;
        if (frame.width == 0 || frame.height == 0 ||
            right < 1 || right > 32767 || bottom < 1 || bottom > 32767) {
            return failure;
        }
        if (right > width) {
            width = right;
        }
        if (bottom > height) {
            height = bottom;
        }
    }

    if (width == 0) {
        return failure;
    }
    const auto fallback = read(context, 0);
    if (fallback.width == 0 || fallback.height == 0) {
        return failure;
    }
    for (std::uint32_t slot = 0; slot < 256; ++slot) {
        if (!bit(occupied.bits, slot)) {
            set(ledger.owned, slot, kind == 0);
            return {ledger, static_cast<std::int32_t>(slot),
                    static_cast<std::uint32_t>(width),
                    static_cast<std::uint32_t>(height), kind};
        }
    }
    return failure;
}

inline Ja2PictureDropped reference_drop(
    Ja2PictureLedger ledger, std::uint32_t image, Ja2PictureMask related,
    std::uint32_t clients, Ja2ReadClient read)
{
    const Ja2PictureDropped unchanged{ledger, 0, -1};
    if (image >= 256 || !bit(related.bits, image) ||
        clients > 400 || (clients != 0 && !read)) {
        return unchanged;
    }

    bool pending = false;
    for (std::uint32_t i = 0; i < clients; ++i) {
        const auto client = read(i);
        if (client.present == 0 || (client.flags & (32u | 64u)) != 0 ||
            client.image != image) {
            continue;
        }
        if ((client.flags & 256u) == 0) {
            return unchanged;
        }
        pending = true;
    }

    if (pending) {
        set(ledger.pending, image, true);
        return {ledger, 1, -1};
    }

    const bool owned = bit(ledger.owned, image);
    set(ledger.pending, image, false);
    set(ledger.owned, image, false);
    if (!owned) {
        return {ledger, 2, -1};
    }
    for (std::uint32_t slot = 0; slot < 256; ++slot) {
        if (slot != image && bit(related.bits, slot)) {
            set(ledger.owned, slot, true);
            return {ledger, 3, static_cast<std::int32_t>(slot)};
        }
    }
    return {ledger, 4, -1};
}

}

inline bool add(
    Ja2PictureLedger ledger, Ja2PictureMask occupied, Ja2InputFrames frames,
    std::uint16_t count, std::uint8_t kind, const void* context, Ja2ReadFrame read,
    Ja2PictureAdded result)
{
    const auto expected =
        detail::reference_add(ledger, occupied, frames, count, kind, context, read);
    return detail::equal(expected.ledger, result.ledger) &&
           expected.slot == result.slot && expected.width == result.width &&
           expected.height == result.height && expected.flags == result.flags;
}

inline bool drop(
    Ja2PictureLedger ledger, std::uint32_t image, Ja2PictureMask related,
    std::uint32_t clients, Ja2ReadClient read, Ja2PictureDropped result)
{
    const auto expected = detail::reference_drop(ledger, image, related, clients, read);
    return detail::equal(expected.ledger, result.ledger) &&
           expected.action == result.action && expected.successor == result.successor;
}

inline bool swap(
    std::uint32_t flags, std::uint32_t old, std::uint32_t image, std::uint8_t valid,
    Ja2PictureSwap result)
{
    const bool accepted = valid != 0 && (flags & (32u | 64u)) == 0;
    const bool release = accepted && old != image && (flags & 128u) != 0;
    auto expected_flags = accepted ? flags | 1024u : flags;
    if (release) {
        expected_flags &= ~128u;
    }
    return result.flags == expected_flags &&
           result.image == (accepted ? image : old) &&
           result.accepted == static_cast<std::uint32_t>(accepted) &&
           result.release == static_cast<std::uint32_t>(release);
}

}
