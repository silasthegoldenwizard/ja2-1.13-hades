#include "ja2_blit.h"
#include "native_background.h"
#include "vobject_blitters.h"
#include "himage.h"
#include "../../stci/fixtures.h"
#include <algorithm>
#include <array>
#include <cstdlib>
#include <cstring>
#include <filesystem>
#include <fstream>
#include <iostream>
#include <memory>
#include <stdexcept>
#include <string>
#include <vector>

#ifdef P710_TEST_RUST_DISPATCH
// Only the integration test wraps the Rust symbol. The game has no counters.
static unsigned rustCalls = 0;
static bool forceRejection = false;
static bool invalidView = false;

static bool registeredView(const uint8_t *data, Ja2BlitRegion region) {
    sgp::BackgroundView view{};
    // The registry only looks up the address. It has no const overload.
    return sgp::BackgroundBufferView(const_cast<uint8_t *>(data), &view)
        && region.bytes == view.bytes && region.surface_pitch == view.pitch
        && region.surface_width == view.width && region.surface_height == view.height;
}

extern "C" decltype(ja2_blt16_to_16) __real_ja2_blt16_to_16;
extern "C" uint8_t __wrap_ja2_blt16_to_16(uint8_t *dst, Ja2BlitRegion dest,
    const uint8_t *src, Ja2BlitRegion source, uint32_t width, uint32_t height) {
    ++rustCalls;
    if (!registeredView(dst, dest) || !registeredView(src, source)) {
        invalidView = true;
        return 0;
    }
    if (forceRejection) return 0;
    return __real_ja2_blt16_to_16(dst, dest, src, source, width, height);
}
#endif

namespace {
unsigned cases = 0;

void check(bool ok, const char *label) {
    if (!ok) throw std::runtime_error(label);
}

struct Buffer {
    BYTE *storage;
    size_t size;
    size_t guard;
    bool registered = false;
};

struct Side {
    Buffer buffer;
    UINT32 pitch;
    INT32 x, y;
    size_t shift = 0;

    BYTE *data() const { return buffer.storage + buffer.guard + shift; }

    Ja2BlitRegion region() const {
        sgp::BackgroundView view{};
        const bool owned = sgp::BackgroundBufferView(data(), &view);
        const size_t available = buffer.size - 2 * buffer.guard - shift;
        return {owned ? view.bytes : available, pitch, x, y, view.pitch, view.width, view.height};
    }
};

// The standalone test compares C++ and Rust directly. The integration test
// checks the engine's routing against the same independent expected image.
void compare(const char *label, Side dst, Side src, UINT32 w, UINT32 h, bool accepted) {
    ++cases;
    auto d = dst.buffer;
    auto s = src.buffer;
    const std::vector<BYTE> before(d.storage, d.storage + d.size);
    const std::vector<BYTE> input(s.storage, s.storage + s.size);
    auto expected = before;
    if (accepted && w && h) {
        for (size_t row = 0; row < h; ++row) {
            const size_t to = d.guard + dst.shift + (size_t(dst.y) + row) * dst.pitch + 2 * size_t(dst.x);
            const size_t from = s.guard + src.shift + (size_t(src.y) + row) * src.pitch + 2 * size_t(src.x);
            check(to + 2*w <= d.size - d.guard && from + 2*w <= s.size - s.guard, "fixture bounds");
            std::memcpy(expected.data() + to, input.data() + from, 2*w);
        }
    }
    const auto verify = [&] {
        check(std::equal(expected.begin(), expected.end(), d.storage), label);
        if (d.storage != s.storage)
            check(std::equal(input.begin(), input.end(), s.storage), label);
    };
#ifdef P710_TEST_RUST_DISPATCH
    const unsigned beforeCalls = rustCalls;
    const bool bounded = d.registered && !dst.shift && s.registered && !src.shift;
#endif
    const auto native = Blt16BPPTo16BPP(reinterpret_cast<UINT16 *>(dst.data()), dst.pitch,
        reinterpret_cast<UINT16 *>(src.data()), src.pitch, dst.x, dst.y, src.x, src.y, w, h);
    check(native == accepted, label);
    verify();
    std::copy(before.begin(), before.end(), d.storage);
#ifdef P710_TEST_RUST_DISPATCH
    check(!invalidView && rustCalls == beforeCalls + unsigned(bounded), label);
#else
    const auto rust = ja2_blt16_to_16(dst.data(), dst.region(), src.data(), src.region(), w, h);
    check(rust == native, label);
    verify();
    std::copy(before.begin(), before.end(), d.storage);
#endif
}

constexpr UINT32 colorSide = 256;
constexpr UINT32 colorCount = colorSide * colorSide;
constexpr size_t guardWords = 8;

std::vector<UINT16> loadGuardedColors() {
    struct Inputs {
        std::string root = "/tmp/p710-rgb565-XXXXXX";
        Inputs() { check(::mkdtemp(root.data()), "RGB565 temporary directory"); }
        ~Inputs() {
            closeInputs();
            std::error_code error;
            std::filesystem::remove_all(root, error);
        }
    } inputs;

    // Keep the wire fixture independent of STCIHeader packing and both decoders.
    constexpr BYTE header[64] = {
        'S','T','C','I', 0,0,2,0, 0,0,2,0, 0,0,0,0,
        4,0,0,0, 0,1, 0,1,
        0,0xf8,0,0, 0xe0,7,0,0, 0x1f,0,0,0, 0,0,0,0,
        5,6,5,0, 16
    };
    SGPFILENAME name = "all565.sti";
    std::ofstream file(std::filesystem::path(inputs.root) / name, std::ios::binary);
    file.write(reinterpret_cast<const char *>(header), sizeof(header));
    for (unsigned y = 0; y < colorSide; ++y) {
        for (unsigned x = 0; x < colorSide; ++x) {
            file.put(static_cast<char>(x));
            file.put(static_cast<char>(y));
        }
    }
    file.close();
    check(file.good(), "write RGB565 fixture");

    ConfigureRGB565ImageFormat();
    check(mountInputs(vfs::Path(inputs.root)), "mount RGB565 fixture");
    std::unique_ptr<image_type, decltype(&DestroyImage)> image(
        CreateImage(name, IMAGE_ALLDATA, ImageFileType::DEFAULT), DestroyImage);
    check(image && image->pImageData && image->usWidth == colorSide && image->usHeight == colorSide
          && image->ubBitDepth == 16 && image->uiSizePixData == 2 * colorCount, "load RGB565 image");
    std::vector<UINT16> pixels(colorCount + 2 * guardWords, 0xaaaa);
    std::memcpy(pixels.data() + guardWords, image->pImageData, image->uiSizePixData);
    for (unsigned i = 0; i < colorCount; ++i) {
        if (pixels[guardWords + i] != i)
            throw std::runtime_error("RGB565 pixel " + std::to_string(i));
    }
    return pixels;
}

void compareAllColors() {
    constexpr UINT32 padded = colorSide + 3;
    auto source = loadGuardedColors();
    std::vector<UINT16> target(padded * colorSide + 2 * guardWords, 0x5555);
    const Buffer s{reinterpret_cast<BYTE *>(source.data()), 2 * source.size(), 2 * guardWords};
    const Buffer d{reinterpret_cast<BYTE *>(target.data()), 2 * target.size(), 2 * guardWords};
    compare("RGB565 guarded", {d,2*padded,1,0}, {s,2*colorSide,0,0}, colorSide, colorSide, true);

    using Owned = std::unique_ptr<INT16, decltype(&sgp::FreeBackgroundBuffer)>;
    Owned src(sgp::AllocateBackgroundBuffer(colorSide, colorSide), sgp::FreeBackgroundBuffer);
    Owned dst(sgp::AllocateBackgroundBuffer(padded, colorSide), sgp::FreeBackgroundBuffer);
    sgp::BackgroundView from{}, to{};
    check(src && dst && sgp::OwnedBackgroundBufferView(src.get(), &from)
          && sgp::OwnedBackgroundBufferView(dst.get(), &to)
          && from.pitch == 2 * colorSide && to.pitch == 2 * padded
          && from.bytes == from.pitch * colorSide && to.bytes == to.pitch * colorSide,
          "RGB565 registered buffers");
    std::memcpy(from.data, source.data() + guardWords, from.bytes);
    std::memset(to.data, 0xa5, to.bytes);
    const Side input{{from.data,from.bytes,0,true},from.pitch,0,0};
    const Buffer output{to.data,to.bytes,0,true};
    compare("RGB565 padded", {output,to.pitch,1,0}, input, colorSide, colorSide, true);
    compare("RGB565 exact edge", {output,to.pitch,3,0}, input, colorSide, colorSide, true);
    compare("RGB565 past edge", {output,to.pitch,4,0}, input, colorSide, colorSide, false);
}

void run() {
    // Eight guard words on both sides, four rows of six and five words.
    std::array<UINT16, 40> target{};
    std::array<UINT16, 36> source{};
    target.fill(0x5a5a);
    source.fill(0xabcd);
    for (unsigned i = 0; i < 20; ++i) source[8+i] = UINT16(i * 0x0731);
    source[9] = 0xffff;
    const Buffer d{reinterpret_cast<BYTE *>(target.data()), sizeof(target), 16};
    const Buffer s{reinterpret_cast<BYTE *>(source.data()), sizeof(source), 16};
    const Side out{d, 12, 0, 0}, in{s, 10, 0, 0};

    compare("different pitches", {d,12,1,1}, in, 3, 2, true);
    compare("last pixel", {d,12,5,3}, {s,10,4,3}, 1, 1, true);
    compare("full source", out, in, 5, 4, true);
    compare("offset source", out, {s,10,2,1}, 3, 3, true);
    compare("zero width", {d,12,6,0}, in, 0, 4, true);
    compare("zero height", out, in, 5, 0, true);
    compare("zero pitch and area", {d,0,0,0}, in, 0, 0, true);
    compare("empty invalid origin", out, {s,10,-1,0}, 0, 0, false);
    compare("negative y", {d,12,0,-1}, in, 1, 1, false);
    compare("destination row overflow", {d,12,5,0}, in, 2, 1, false);
    compare("source row overflow", out, {s,10,4,0}, 2, 1, false);
    compare("oversized width", out, in, UINT32_MAX, 1, false);
    compare("zero pitch", {d,0,0,0}, in, 1, 1, false);
    compare("odd destination pitch", {d,11,0,0}, in, 1, 1, false);
    compare("odd source pitch", out, {s,9,0,0}, 1, 1, false);
    compare("unaligned destination", {d,12,0,0,1}, in, 1, 1, false);
    compare("unaligned source", out, {s,10,0,0,1}, 1, 1, false);

    compare("self", in, in, 1, 1, false);
    compare("empty self", in, in, 0, 0, true);
    compare("partial alias", {s,10,1,0}, in, 2, 1, false);
    compare("different bases overlap", in, {s,10,0,0,2}, 2, 1, false);
    compare("pitch gaps overlap", {s,10,4,0}, in, 1, 2, false);
    compare("adjacent spans", {s,10,2,0}, in, 2, 1, true);
    compare("separate rows", in, {s,10,0,2}, 3, 2, true);

    check(InitializeVideoSurfaceManager(), "surface manager");
    VSURFACE_DESC desc{};
    desc.fCreateFlags = VSURFACE_CREATE_DEFAULT;
    desc.usWidth = 8;
    desc.usHeight = 4;
    desc.ubBitDepth = 16;
    UINT32 id = 0, pitch = 0;
    check(AddVideoSurface(&desc, &id), "allocate surface");
    auto *pixels = LockVideoSurface(id, &pitch);
    sgp::BackgroundView view{};
    check(pixels && sgp::BackgroundBufferView(pixels, &view) && pitch > 16, "locked surface");
    const Buffer surface{pixels, view.bytes, 0, true};
    std::memset(pixels, 0x5a, view.bytes);
    compare("native padded copy", {surface,pitch,1,1}, {s,8,0,0}, 3, 2, true);
    compare("native last row", {surface,pitch,5,3}, in, 3, 1, true);
    compare("native padding", {surface,pitch,7,0}, in, 3, 1, false);
    compare("native height", {surface,pitch,0,4}, in, 1, 1, false);
    compare("native pitch", {surface,pitch-2,0,0}, in, 1, 1, false);
    compare("native source padding", out, {surface,pitch,8,0}, 1, 1, false);
    compare("native source height", out, {surface,pitch,0,4}, 1, 1, false);
    compare("native source pitch", out, {surface,pitch+2,0,0}, 1, 1, false);
    compare("native source", out, {surface,pitch,6,2}, 2, 2, true);
    compare("native empty", {surface,pitch,0,0}, in, 0, 0, true);
    compare("native overlap", {surface,pitch,1,0}, {surface,pitch,0,0}, 2, 1, false);

    auto *snapshot = sgp::AllocateBackgroundBuffer(5, 4);
    check(snapshot && sgp::OwnedBackgroundBufferView(snapshot, &view) && view.bytes == 40,
        "owned snapshot");
    const Buffer saved{view.data, view.bytes, 0, true};
    std::memcpy(saved.storage, in.data(), saved.size);
    const Side screen{surface,pitch,0,0}, background{saved,10,0,0};
    compare("save to owned", background, {surface,pitch,3,0}, 5, 4, true);
    compare("restore from owned", {surface,pitch,2,1}, {saved,10,1,1}, 4, 3, true);
    compare("owned last pixel", {surface,pitch,7,3}, {saved,10,4,3}, 1, 1, true);
    compare("owned wrong destination pitch", {surface,pitch-2,0,0}, background, 1, 1, false);
    compare("owned wrong source pitch", screen, {saved,12,0,0}, 1, 1, false);
    compare("owned width excludes padding", {surface,pitch,7,0}, background, 2, 1, false);
    compare("owned source padding", background, {surface,pitch,8,0}, 1, 1, false);
    compare("owned destination height", {surface,pitch,0,3}, background, 2, 2, false);
    compare("owned source height", screen, {saved,10,0,3}, 2, 2, false);
    compare("owned negative origin", screen, {saved,10,-1,0}, 1, 1, false);
    compare("owned huge height", screen, background, 1, UINT32_MAX, false);
    compare("owned empty at end", {surface,pitch,0,4}, background, 1, 0, true);
    compare("owned empty past end", {surface,pitch,1,4}, background, 1, 0, false);
    compare("owned empty self", background, background, 0, 4, true);
    compare("owned adjacent spans", {saved,10,2,0}, background, 2, 1, true);
    compare("owned pitch gaps overlap", {saved,10,4,0}, background, 1, 2, false);
    compare("interior source fallback", screen, {saved,10,0,0,2}, 2, 2, true);
    compare("interior destination fallback", {surface,pitch,0,0,2}, background, 2, 2, true);
#ifdef P710_TEST_RUST_DISPATCH
    // A real C++ retry of this valid operation would overwrite the target.
    forceRejection = true;
    compare("no retry on rejection", screen, background, 2, 2, false);
    forceRejection = false;
#endif
    check(sgp::FreeBackgroundBuffer(snapshot), "release snapshot");
    UnLockVideoSurface(id);
    check(DeleteVideoSurfaceFromIndex(id), "release surface");

    UINT32 ids[4]{};
    for (auto &reserved : ids) check(AddVideoSurface(&desc, &reserved), "reserved surface");
    check(sgp::BindReservedVideoSurfaces(ids), "bind reserved surfaces");
    auto *frame = sgp::LockBackgroundSurface(FRAME_BUFFER, &pitch);
    check(frame && sgp::BackgroundBufferView(frame, &view), "frame lock");
    const Buffer fb{frame, view.bytes, 0, true};
    auto *depth = InitZBuffer(pitch, 4);
    check(depth && sgp::OwnedZBufferView(depth, &view), "owned depth buffer");
    const Buffer z{view.data, view.bytes, 0, true};
    std::memset(z.storage, 0xbc, z.size);
    compare("depth to frame", {fb,pitch,0,0}, {z,pitch,0,0}, 8, 4, true);
    compare("frame to depth", {z,pitch,2,1}, {fb,pitch,1,2}, 4, 2, true);
    UINT32 secondPitch = 0;
    auto *other = LockVideoSurface(BACKBUFFER, &secondPitch);
    check(other && sgp::BackgroundBufferView(other, &view), "second surface lock");
    const Buffer second{other, view.bytes, 0, true};
    std::memset(other, 0x37, view.bytes);
    compare("two locked surfaces", {fb,pitch,1,1}, {second,secondPitch,2,0}, 6, 3, true);
    UnLockVideoSurface(BACKBUFFER);
    sgp::UnlockBackgroundSurface(FRAME_BUFFER);
    check(ShutdownZBuffer(depth) && sgp::ReleaseReservedVideoSurfaces(), "release reserved");
    check(ShutdownVideoSurfaceManager(), "shutdown surfaces");
    compareAllColors();
}
}

int main() {
    try {
        run();
#ifdef P710_TEST_RUST_DISPATCH
        std::cout << cases << " RGB565 dispatch checks passed, " << rustCalls
                  << " Rust calls (one forced rejection), " << cases - rustCalls << " C++ calls\n";
#else
        std::cout << cases << " RGB565 comparisons passed\n";
#endif
        return 0;
    } catch (const std::exception &error) {
        std::cerr << "case " << cases << ": " << error.what() << '\n';
        return 1;
    }
}
