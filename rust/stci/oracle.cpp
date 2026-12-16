// Test-only access to the actual, file-local header and frame readers.
// CreateImage also runs the full loader on the same file.
#include "STCI.cpp"
#include "etrle_blitters.h"
#include "fixtures.h"
#include <iostream>
#include <stdexcept>

static void printRun(void *, UINT32 row, UINT32 column, const UINT8 *indices, UINT32 count)
{
    std::cout << "run " << row << ' ' << column;
    for (UINT32 i = 0; i < count; ++i) std::cout << ' ' << unsigned(indices[i]);
    std::cout << '\n';
}

static void probeFrames(HWFILE file, const STCIHeader &h, const STCISections &s)
{
    STCIData data;
    data.pixels = static_cast<UINT8 *>(MemAlloc(h.uiStoredSize));
    if (!data.pixels || !ReadAt(file, s.pixels, data.pixels, h.uiStoredSize))
        throw std::runtime_error("cannot read stored pixel section");

    const char *problem = nullptr;
    // LoadSubimages reads each descriptor and validates its ETRLE stream.
    if (!LoadSubimages(file, h, s, data, problem)) {
        std::cout << "invalid " << problem << '\n';
        return;
    }
    for (UINT16 i = 0; i < h.Indexed.usNumberOfSubImages; ++i) {
        const auto &o = data.objects[i];
        std::cout << "frame " << o.uiDataOffset << ' ' << o.uiDataLength
                  << ' ' << o.sOffsetX << ' ' << o.sOffsetY << ' ' << o.usWidth << ' ' << o.usHeight << '\n';
        if (!o.usWidth || !o.usHeight) continue;
        const sgp::etrle::Sprite sprite{&o, data.pixels + o.uiDataOffset, o.uiDataLength, 0, 0};
        if (!sgp::etrle::ValidateEncoding(sprite)) throw std::runtime_error("invalid sprite");
        sgp::etrle::ForEachLiteralRun(sprite, printRun, nullptr);
    }
}

static void probe(char *name)
{
    STCIFile file(name);
    if (!file.value) throw std::runtime_error("FileMan failed to open fixture");
    STCIHeader h;
    STCISections s;
#ifdef P710_RUST_STCI
    const bool valid = ReadValidatedHeader(file.value, h, s);
#else
    const bool valid = ReadHeader(file.value, h) && ValidateHeader(h, FileGetSize(file.value), s);
#endif
    // This metadata query never validates the encoded stream.
    if (bool(IsSTCIETRLEFile(name)) != (valid && (h.fFlags & STCI_ETRLE_COMPRESSED)))
        throw std::runtime_error("inconsistent ETRLE type query");
    if (!valid) {
        std::cout << "invalid\n";
        return;
    }
    std::cout << h.uiOriginalSize << ' ' << h.uiStoredSize << ' ' << h.uiTransparentValue
              << ' ' << h.fFlags << ' ' << h.usWidth << ' ' << h.usHeight
              << ' ' << unsigned(h.ubDepth) << ' ' << h.uiAppDataSize
              << ' ' << s.palette << ' ' << s.subimages << ' ' << s.pixels << ' ' << s.app;
    if (h.fFlags & STCI_RGB) {
        const auto &c = h.RGB;
        std::cout << " rgb " << c.uiRedMask << ' ' << c.uiGreenMask << ' ' << c.uiBlueMask
                  << ' ' << c.uiAlphaMask << ' ' << unsigned(c.ubRedDepth) << ' ' << unsigned(c.ubGreenDepth)
                  << ' ' << unsigned(c.ubBlueDepth) << ' ' << unsigned(c.ubAlphaDepth);
    } else {
        const auto &c = h.Indexed;
        std::cout << " indexed " << c.uiNumberOfColours << ' ' << c.usNumberOfSubImages
                  << ' ' << unsigned(c.ubRedDepth) << ' ' << unsigned(c.ubGreenDepth) << ' ' << unsigned(c.ubBlueDepth);
    }
    std::cout << '\n';
    if (h.fFlags & STCI_ETRLE_COMPRESSED) probeFrames(file.value, h, s);
}

int main(int argc, char **argv)
{
    SGPFILENAME name{};
    if (argc != 3 || std::strlen(argv[2]) >= sizeof(name)) return 1;
    std::memcpy(name, argv[2], std::strlen(argv[2]) + 1);
    ConfigureRGB565ImageFormat();
    if (!mountInputs(vfs::Path(argv[1]))) return 1;
    probe(name);
    if (auto *image = CreateImage(name, IMAGE_ALLDATA, ImageFileType::DEFAULT)) {
        std::cout << "loaded " << image->usWidth << ' ' << image->usHeight
                  << ' ' << unsigned(image->ubBitDepth) << ' ' << image->uiSizePixData
                  << ' ' << image->uiAppDataSize << ' ' << image->usNumberOfObjects << '\n';
        DestroyImage(image);
    } else {
        std::cout << "rejected\n";
    }
    closeInputs();
}
