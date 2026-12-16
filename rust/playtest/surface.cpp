#include "native_surface.h"
#include "clip_state.h"
#include "shading.h"

#include <array>
#include <cstdint>
#include <cstdio>
#include <cstring>
#include <filesystem>
#include <stdexcept>
#include <vector>

#ifdef P710_COUNT_SURFACE
bool writeRustCalls();
#endif

namespace
{
std::FILE* outputFile = nullptr;

void check(bool ok, const char* message)
{
    if (!ok) throw std::runtime_error(message);
}

struct Surface
{
    UINT32 id = 0;
    HVSURFACE handle = nullptr;
    UINT32 pitch = 0;
    UINT32 width, height;
    UINT8 depth;

    Surface(UINT32 w, UINT32 h, UINT8 d) : width(w), height(h), depth(d)
    {
        VSURFACE_DESC description{};
        description.fCreateFlags = VSURFACE_CREATE_DEFAULT;
        description.usWidth = w;
        description.usHeight = h;
        description.ubBitDepth = d;
        check(AddVideoSurface(&description, &id) && GetVideoSurface(&handle, id), "surface");
        if (depth == 8)
        {
            std::array<SGPPaletteEntry, 256> entries{};
            std::array<UINT16, 256> colors{};
            for (unsigned i = 0; i < colors.size(); ++i)
                colors[i] = static_cast<UINT16>((i * 193u) ^ 0x71a1u);
            check(SetVideoSurfacePalette(handle, entries.data()) &&
                  SetVideoSurfacePalette16(handle, colors.data()), "palette");
        }
        check(SetVideoSurfaceTransparency(id, depth == 8 ? 3 : 0), "color key");
    }

    Surface(const Surface&) = delete;
    Surface& operator=(const Surface&) = delete;

    ~Surface() { DeleteVideoSurfaceFromIndex(id); }

    BYTE* lock()
    {
        UINT32 actual = 0;
        BYTE* data = LockVideoSurface(id, &actual);
        check(data && (!pitch || actual == pitch) && actual > width * (depth / 8), "lock/pitch");
        pitch = actual;
        return data;
    }

    std::vector<BYTE> snapshot(unsigned seed = 0)
    {
        BYTE* pixels = lock();
        if (seed)
        {
            for (unsigned y = 0; y < height; ++y)
            {
                auto* row = pixels + y * pitch;
                for (unsigned x = 0; x < width; ++x)
                {
                    const unsigned k = x + y * width;
                    const UINT16 word = (k + seed) % 7 == 0 ? (depth == 8 ? 3 : 0) :
                        static_cast<UINT16>(seed * 101u + k * 7937u);
                    if (depth == 8) row[x] = static_cast<BYTE>(word);
                    else std::memcpy(row + x * 2, &word, sizeof word);
                }
                std::memset(row + width * (depth / 8), (seed + y) & 255, pitch - width * (depth / 8));
            }
        }
        const std::vector<BYTE> result(pixels, pixels + pitch * height);
        UnLockVideoSurface(id);
        return result;
    }

    void verify(const std::vector<BYTE>& before, bool writable)
    {
        const auto after = snapshot();
        check(writable || after == before, "write to source or rejected target");
        for (unsigned y = 0; y < height; ++y)
        {
            const unsigned active = width * (depth / 8);
            const unsigned offset = pitch * y + active;
            check(!std::memcmp(before.data() + offset, after.data() + offset, pitch - active), "padding");
        }
        check(std::fwrite(after.data(), 1, after.size(), outputFile) == after.size(), "write");
    }
};

enum Operation { Fill, Copy, Stretch, Shade, Intensity, Image, Indexed, Half, Count };

bool apply(Operation op, Surface& dst, Surface& src, unsigned n)
{
    const INT32 x = INT32(n * 7 % 17) - 6, y = INT32(n * 5 % 13) - 4;
    SGPRect clip{INT32(n % 4), INT32(n % 3), 9 - INT32(n % 5), 8 - INT32(n % 4)};
    SetClippingRect(&clip);
    const UINT32 flags = ((n & 1) ? VS_BLT_USECOLORKEY : 0) | ((n & 2) ? VS_BLT_CLIPPED : 0);
    SGPRect input{INT32(n % 5) - 1, INT32(n % 3) - 1, 7 + INT32(n % 4), 5 + INT32(n % 4)};
    SGPRect output{x, y, x + 1 + INT32(n % 14), y + 1 + INT32(n % 9)};
    blt_vs_fx fx{};
    fx.SrcRect = input;
    switch (op)
    {
        case Fill:
            return ColorFillVideoSurfaceArea(dst.id, x, y, output.iRight, output.iBottom,
                                             static_cast<UINT16>(n * 17));
        case Copy:
            return BltVideoSurface(dst.id, src.id, 0, x, y,
                                   flags | ((n & 4) ? VS_BLT_SRCSUBRECT : 0), &fx);
        case Stretch:
            return BltStretchVideoSurface(dst.id, src.id, 0, 0, flags, &input, &output);
        case Shade: return ShadowVideoSurfaceRect(dst.id, x, y, output.iRight, output.iBottom);
        case Intensity:
            return ShadowVideoSurfaceRectUsingLowPercentTable(dst.id, x, y, output.iRight, output.iBottom);
        case Image:
        {
            ETRLEObject frame{};
            frame.usWidth = 1 + n % 6;
            frame.usHeight = 1 + n % 5;
            SGPVObject image{};
            image.pETRLEObject = &frame;
            image.usNumberOfObjects = 1;
            return ShadowVideoSurfaceImage(dst.id, &image, x, y);
        }
        case Indexed:
        case Half:
        {
            SGPRect area{INT32(n % 3), INT32(n % 2), 8, 6};
            BYTE* source = src.lock();
            auto* target = reinterpret_cast<UINT16*>(dst.lock());
            const auto operation = op == Indexed ? Blt8BPPDataSubTo16BPPBuffer :
                                                   Blt8BPPDataTo16BPPBufferHalfRect;
            const bool ok = operation(target, dst.pitch, src.handle, source, src.pitch, x, y, &area);
            UnLockVideoSurface(dst.id);
            UnLockVideoSurface(src.id);
            return ok;
        }
        default: throw std::runtime_error("unknown operation");
    }
}

void compare(Surface& dst, Surface& src)
{
    const bool aliased = dst.id == src.id;
    for (unsigned n = 0; n < 128; ++n)
    {
        for (unsigned op = 0; op < Count; ++op)
        {
            if (op >= Indexed && (src.depth != 8 || dst.depth != 16)) continue;
            const auto before = dst.snapshot(101 + n);
            const auto source = aliased ? before : src.snapshot(999 + n);
            const bool ok = apply(static_cast<Operation>(op), dst, src, n);
            if (src.depth == 16 && dst.depth == 16 &&
                ((op == Copy && n == 1) || (op == Stretch && n == 33)))
            {
                const unsigned column = (op == Copy ? 2 : 6) + (aliased ? 2 : 0);
                const unsigned row = op == Copy ? 1 : 6;
                const unsigned target = row * dst.pitch + column * 2;
                const unsigned sample = ((op == Copy ? 1 : 4) + (aliased ? 2 : 0)) * 2;
                const auto after = dst.snapshot();
                check(ok && source[sample] == 0 && source[sample + 1] == 0 &&
                      (before[target] || before[target + 1]) &&
                      !std::memcmp(&before[target], &after[target], 2), "RGB565 color key");
            }
            const BYTE prefix[] = {src.depth, dst.depth, BYTE(aliased), BYTE(n), BYTE(op), BYTE(ok)};
            check(std::fwrite(prefix, 1, sizeof prefix, outputFile) == sizeof prefix, "prefix");
            dst.verify(before, ok);
            if (!aliased) src.verify(source, false);
        }
    }
}
}

int main(int argc, char** argv)
{
    try
    {
        check(argc == 2, "output directory");
        std::filesystem::current_path(argv[1]);
        outputFile = std::fopen("surface.bin", "wbx");
        check(outputFile, "output");
        check(InitializeVideoSurfaceManager(), "init");
        BuildShadeTable();
        BuildIntensityTable();
        for (const UINT8 bits : {8, 16})
        {
            Surface target(11, 10, bits);
            Surface indexed(9, 7, 8), rgb(9, 7, 16);
            compare(target, indexed);
            compare(target, rgb);
            compare(target, target);
        }
        check(ShutdownVideoSurfaceManager(), "shutdown");
        check(std::fclose(outputFile) == 0, "close");
#ifdef P710_COUNT_SURFACE
        check(writeRustCalls(), "counters");
#endif
        return 0;
    }
    catch (const std::exception& error)
    {
        std::fprintf(stderr, "%s\n", error.what());
        return 1;
    }
}
