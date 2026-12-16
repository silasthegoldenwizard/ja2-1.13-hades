#include "himage.h"

#include <array>
#include <cstdio>
#include <cstdlib>

#ifdef P710_RUST_PALETTE
#include "ja2_palette.h"
#endif

namespace {
bool reject;
unsigned rejected, calls;
constexpr auto bytes = 256 * sizeof(UINT16);
std::array<SGPPaletteEntry, 256> entries;

bool valid(UINT16 value)
{
    auto* a = Create16BPPPalette(entries.data());
    auto* b = Create16BPPPaletteShaded(entries.data(), 256, 256, 256, 0);
    bool ok = a && b && a != b;
    for (unsigned i = 0; ok && i < entries.size(); ++i)
        ok = a[i] == value && b[i] == value;
    std::free(a);
    std::free(b);
    ConfigureRGB565ImageFormat();
    return ok;
}
}

extern "C" void* __real_malloc(std::size_t);
extern "C" void* __wrap_malloc(std::size_t size)
{
    if (reject && size == bytes) {
        ++rejected;
        return nullptr;
    }
    return __real_malloc(size);
}

extern "C" void* __real_calloc(std::size_t, std::size_t);
extern "C" void* __wrap_calloc(std::size_t n, std::size_t size)
{
    if (reject && n * size == bytes) {
        ++rejected;
        return nullptr;
    }
    return __real_calloc(n, size);
}

#ifdef P710_RUST_PALETTE
static Ja2PaletteWords inspect(const Ja2PaletteColors& input, UINT16 marker)
{
    ++calls;
    Ja2PaletteWords output{};
    for (unsigned i = 0; i < entries.size(); ++i) {
        const auto expected = i | ((255 - i) << 8) | (((i * 73) & 255) << 16);
        if (input.values[i] != expected) std::abort();
        output.values[i] = static_cast<UINT16>(marker | i);
    }
    return output;
}

extern "C" Ja2PaletteWords ja2_palette_rgb565_palette(Ja2PaletteColors input)
{
    return inspect(input, 0x5500);
}

extern "C" Ja2PaletteWords ja2_palette_rgb565_shaded_palette(
    Ja2PaletteColors input, UINT32 red, UINT32 green, UINT32 blue, UINT8 mono)
{
    if (red != 0xffffffffu || green != 0x80000000u || blue != 7 || mono != 2) std::abort();
    return inspect(input, 0xaa00);
}
#endif

int main()
{
    ConfigureRGB565ImageFormat();
    for (unsigned i = 0; i < entries.size(); ++i)
        entries[i] = {17, 34, 51, static_cast<UINT8>(i)};
    reject = true;
    auto* a = Create16BPPPalette(entries.data());
    auto* b = Create16BPPPaletteShaded(entries.data(), 256, 256, 256, 0);
    reject = false;
    if (a || b || rejected != 2 || calls) return 1;
    gusAlphaMask = 0x8000;
    if (!valid(0x9106)) return 2;
    gusRedMask = 0xe800;
    if (!valid(0x0106)) return 3;
    gusGreenMask = 0x06e0;
    if (!valid(0x1006)) return 4;
    gusBlueMask = 0x001b;
    if (!valid(0x1102)) return 5;
    gusRedShift = 7;
    if (!valid(0x0906)) return 6;
    gusGreenShift = 2;
    if (!valid(0x1086)) return 7;
    gusBlueShift = -2;
    if (!valid(0x110c) || calls) return 8;
#ifdef P710_RUST_PALETTE
    for (unsigned i = 0; i < entries.size(); ++i)
        entries[i] = {static_cast<UINT8>(i), static_cast<UINT8>(255 - i),
                      static_cast<UINT8>(i * 73), static_cast<UINT8>(i ^ 0xa5)};
    a = Create16BPPPalette(entries.data());
    b = Create16BPPPaletteShaded(entries.data(), 0xffffffffu, 0x80000000u, 7, 2);
    if (!a || !b || a == b || calls != 2) return 9;
    for (unsigned i = 0; i < entries.size(); ++i)
        if (a[i] != (0x5500 | i) || b[i] != (0xaa00 | i)) return 10;
    std::free(a);
    std::free(b);
#else
    if (!valid(0x1106)) return 9;
#endif
    std::puts("PASS: 2 allocation failures, 7 isolated format fallbacks and 2 standard palettes");
}
