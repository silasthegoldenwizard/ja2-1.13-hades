#include "STCI.h"
#include "fixtures.h"
#include "himage.h"

#ifdef P710_TEST_RUST_STCI
#include "ja2_stci.h"
#endif

#include <zlib.h>

#include <array>
#include <cstdint>
#include <cstring>
#include <filesystem>
#include <fstream>
#include <iostream>
#include <stdexcept>
#include <string>
#include <vector>

namespace {
struct Case
{
    const char* name;
    bool accepted;
    UINT16 width;
    UINT16 height;
};

constexpr std::array<Case, 13> cases{{
    {"chunk_4095.sti", true, 4095, 1},
    {"chunk_4096.sti", true, 4096, 1},
    {"chunk_4097.sti", true, 4097, 1},
    {"dynamic_multiblock.sti", true, 257, 64},
    {"stored_multiblock.sti", true, 256, 257},
    {"bad_output_short.sti", false, 6, 1},
    {"bad_output_long.sti", false, 6, 1},
    {"bad_trailing_input.sti", false, 6, 1},
    {"bad_concatenated.sti", false, 6, 1},
    {"bad_dictionary.sti", false, 6, 1},
    {"bad_wrapper.sti", false, 6, 1},
    {"bad_checksum.sti", false, 4095, 1},
    {"bad_truncated.sti", false, 6, 1},
}};

constexpr std::array<UINT8, 8> app{{'Z', 'L', 'I', 'B', 0, 'A', 'P', 'P'}};
unsigned checks;

#ifdef P710_TEST_RUST_STCI
unsigned rustCalls, decodeCalls, initCalls, inflateCalls, endCalls;
bool rejectRust;
#endif

void check(bool value, const std::string& label)
{
    ++checks;
    if (!value) throw std::runtime_error(label);
}

void filename(image_type& image, const char* name)
{
    const auto length = std::strlen(name);
    check(length < sizeof(image.ImageFile), "fixture name fits image buffer");
    std::memset(image.ImageFile, 0, sizeof(image.ImageFile));
    std::memcpy(image.ImageFile, name, length);
}

std::vector<UINT8> expected(std::size_t size)
{
    std::vector<UINT8> bytes(size);
    for (std::size_t index = 0; index < size; ++index)
        bytes[index] = static_cast<UINT8>(index % 5 ? index % 97 : 0);
    return bytes;
}

bool empty(const image_type& image)
{
    return !(image.fFlags & (IMAGE_ALLDATA | IMAGE_COMPRESSED | IMAGE_TRLECOMPRESSED)) &&
           !image.pPalette && !image.pImageData && !image.pETRLEObject && !image.pAppData &&
           image.uiSizePixData == 0 && image.usNumberOfObjects == 0 && image.uiAppDataSize == 0;
}

void accepted(const Case& test, image_type& image)
{
    const auto outputSize = std::size_t(test.width) * test.height;
    check(image.usWidth == test.width && image.usHeight == test.height && image.ubBitDepth == 8,
          std::string(test.name) + " dimensions");
    check((image.fFlags & (IMAGE_BITMAPDATA | IMAGE_COMPRESSED | IMAGE_PALETTE)) ==
              (IMAGE_BITMAPDATA | IMAGE_COMPRESSED | IMAGE_PALETTE),
          std::string(test.name) + " ownership flags");
    check(image.pImageData && image.uiSizePixData && image.pPalette && !image.pETRLEObject,
          std::string(test.name) + " compressed representation");
    check(image.pAppData && image.uiAppDataSize == app.size() &&
              std::memcmp(image.pAppData, app.data(), app.size()) == 0,
          std::string(test.name) + " app section outside stream");
    std::vector<UINT8> actual(outputSize);
    uLongf actualSize = actual.size();
    check(uncompress(actual.data(), &actualSize, image.p8BPPData, image.uiSizePixData) == Z_OK &&
              actualSize == outputSize,
          std::string(test.name) + " independent decompression");
    const auto wanted = expected(outputSize);
    check(actual == wanted, std::string(test.name) + " exact output bytes");
#ifdef P710_TEST_RUST_STCI
    std::vector<UINT8> rust(outputSize, 0xa5);
    check(ja2_stci_decode_deflate(image.p8BPPData, image.uiSizePixData,
                                 rust.data(), rust.size()) == JA2_STCI_OK,
          std::string(test.name) + " Rust decompression");
    check(rust == wanted, std::string(test.name) + " exact Rust output bytes");
#endif
}

void paletteOnly()
{
    image_type image{};
    filename(image, "chunk_4095.sti");
    check(LoadSTCIFileToImage(&image, IMAGE_PALETTE), "palette-only zlib load");
    check(image.pPalette && (image.fFlags & IMAGE_PALETTE) && !image.pImageData &&
              !(image.fFlags & (IMAGE_BITMAPDATA | IMAGE_COMPRESSED)),
          "palette-only load still validates without publishing compressed bytes");
    filename(image, "bad_checksum.sti");
    std::array<UINT8, sizeof(image)> before{};
    std::array<UINT8, 256 * sizeof(*image.pPalette)> palette{};
    std::memcpy(before.data(), &image, before.size());
    std::memcpy(palette.data(), image.pPalette, palette.size());
    check(!LoadSTCIFileToImage(&image, IMAGE_PALETTE),
          "palette-only request rejects invalid stream");
    check(std::memcmp(before.data(), &image, before.size()) == 0 &&
              std::memcmp(palette.data(), image.pPalette, palette.size()) == 0,
          "failed palette-only stream preserves prior image and palette");
    ReleaseImageData(&image, IMAGE_ALLDATA);
}

void transactional()
{
    image_type image{};
    filename(image, "chunk_4095.sti");
    check(LoadSTCIFileToImage(&image, IMAGE_ALLDATA), "transaction source load");
    filename(image, "bad_output_long.sti");
    std::array<UINT8, sizeof(image)> before{};
    std::memcpy(before.data(), &image, before.size());
    const std::vector<UINT8> pixels(image.p8BPPData, image.p8BPPData + image.uiSizePixData);
    check(!LoadSTCIFileToImage(&image, IMAGE_ALLDATA), "transaction replacement rejected");
    check(std::memcmp(before.data(), &image, before.size()) == 0 &&
              std::memcmp(pixels.data(), image.pImageData, pixels.size()) == 0,
          "failed stream preserves prior image and compressed bytes");
    ReleaseImageData(&image, IMAGE_ALLDATA);
}

#ifdef P710_TEST_RUST_STCI
void injectedFailures()
{
    image_type image{};
    filename(image, "chunk_4096.sti");
    rejectRust = true;
    check(!LoadSTCIFileToImage(&image, IMAGE_ALLDATA) && empty(image),
          "Rust rejection is final without C++ retry");
    rejectRust = false;
}
#endif
}

#ifdef P710_TEST_RUST_STCI
extern "C" uint32_t __real_ja2_stci_validate_deflate(const uint8_t*, size_t, uint32_t);
extern "C" uint32_t __wrap_ja2_stci_validate_deflate(
    const uint8_t* data, size_t stored, uint32_t original)
{
    ++rustCalls;
    return rejectRust ? JA2_STCI_INVALID :
                        __real_ja2_stci_validate_deflate(data, stored, original);
}

extern "C" uint32_t __real_ja2_stci_decode_deflate(
    const uint8_t*, size_t, uint8_t*, size_t);
extern "C" uint32_t __wrap_ja2_stci_decode_deflate(
    const uint8_t* input, size_t stored, uint8_t* output, size_t original)
{
    ++decodeCalls;
    return __real_ja2_stci_decode_deflate(input, stored, output, original);
}

extern "C" int __real_inflateInit_(z_streamp, const char*, int);
extern "C" int __wrap_inflateInit_(z_streamp stream, const char* version, int size)
{
    ++initCalls;
    return __real_inflateInit_(stream, version, size);
}

extern "C" int __real_inflate(z_streamp, int);
extern "C" int __wrap_inflate(z_streamp stream, int flush)
{
    ++inflateCalls;
    return __real_inflate(stream, flush);
}

extern "C" int __real_inflateEnd(z_streamp);
extern "C" int __wrap_inflateEnd(z_streamp stream)
{
    ++endCalls;
    return __real_inflateEnd(stream);
}
#endif

int main(int argc, char** argv)
{
    if (argc != 2) return 2;
    const auto root = std::filesystem::canonical(argv[1]);
    if (!std::filesystem::exists(root / "deflate_manifest.json") ||
        !mountInputs(vfs::Path(root.u8string()))) return 2;
    ConfigureRGB565ImageFormat();
    int status = 0;
    try
    {
        std::ofstream decisions(root / "deflate-decisions.tsv");
        check(bool(decisions), "open decision report");
        for (const auto& test : cases)
        {
            image_type image{};
            filename(image, test.name);
            std::array<UINT8, sizeof(image)> before{};
            std::memcpy(before.data(), &image, before.size());
            const bool loaded = LoadSTCIFileToImage(&image, IMAGE_ALLDATA) != FALSE;
            check(loaded == test.accepted, std::string(test.name) + " loader decision");
            decisions << test.name << '\t' << (loaded ? "ACCEPT" : "REJECT") << '\n';
            if (loaded) accepted(test, image);
            else check(std::memcmp(before.data(), &image, before.size()) == 0 && empty(image),
                       std::string(test.name) + " rejection is atomic");
            ReleaseImageData(&image, IMAGE_ALLDATA);
        }
        check(bool(decisions), "write decision report");
        paletteOnly();
        transactional();
#ifdef P710_TEST_RUST_STCI
        check(rustCalls == 17 && decodeCalls == 5 && initCalls == 0 && inflateCalls == 0 &&
                  endCalls == 0,
              "Rust validation and decoding avoid direct libz inflate entry points");
        injectedFailures();
        check(rustCalls == 18 && decodeCalls == 5 && initCalls == 0 && inflateCalls == 0 &&
                  endCalls == 0,
              "injected Rust rejection does not retry through libz");
#endif
        std::cout << "PASS: " << checks << " STCI DEFLATE checks";
#ifdef P710_TEST_RUST_STCI
        std::cout << ", " << rustCalls << " Rust validations, " << decodeCalls
                  << " Rust decodes, " << inflateCalls << " wrapped inflate calls";
#endif
        std::cout << '\n';
    }
    catch (const std::exception& error)
    {
        std::cerr << "FAIL after " << checks << " checks: " << error.what() << '\n';
        status = 1;
    }
    closeInputs();
    return status;
}
