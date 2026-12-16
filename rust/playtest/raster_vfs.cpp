#include "image_probe.h"

namespace
{
Bytes imageBytes(HIMAGE image)
{
    check(image && image->usWidth == 3 && image->usHeight == 2, "image dimensions");
    const bool indexed = image->iFileLoader == PCX_FILE_READER;
    check(indexed || image->iFileLoader == TGA_FILE_READER, "image loader");
    check(indexed ? image->ubBitDepth == 8 : image->ubBitDepth == 16 || image->ubBitDepth == 24,
          "image depth");
    check(image->fFlags == (indexed ? IMAGE_ALLIMAGEDATA : IMAGE_BITMAPDATA) &&
          image->p8BPPData && image->uiSizePixData == 6u * (image->ubBitDepth / 8) &&
          !image->pAppData && image->uiAppDataSize == 0 &&
          !image->pETRLEObject && image->usNumberOfObjects == 0, "image metadata");
    Bytes bytes{image->ubBitDepth, static_cast<UINT8>(image->fFlags)};
    bytes.insert(bytes.end(), image->p8BPPData, image->p8BPPData + image->uiSizePixData);
    if (indexed)
    {
        check(image->pPalette && image->pui16BPPPalette, "missing palette");
        for (unsigned i = 0; i < 256; ++i)
        {
            const auto& entry = image->pPalette[i];
            const auto color = image->pui16BPPPalette[i];
            bytes.insert(bytes.end(), {entry.peRed, entry.peGreen, entry.peBlue, entry.peFlags,
                                      static_cast<UINT8>(color), static_cast<UINT8>(color >> 8)});
        }
    }
    else check(!image->pPalette && !image->pui16BPPPalette, "unexpected palette");
    return bytes;
}

UINT32 surface(const char* name, bool indexed = false)
{
    VSURFACE_DESC description{};
    if (name)
    {
        description.fCreateFlags = VSURFACE_CREATE_FROMFILE | VSURFACE_SYSTEM_MEM_USAGE;
        if (indexed) description.fCreateFlags |= VSURFACE_NATIVE_INDEXED8;
        check(std::strlen(name) < sizeof description.ImageFile, "surface name");
        std::strcpy(description.ImageFile, name);
    }
    else
    {
        description.fCreateFlags = VSURFACE_CREATE_DEFAULT;
        description.usWidth = 3;
        description.usHeight = 2;
        description.ubBitDepth = 16;
    }
    UINT32 id = 0xfedcba;
    const bool ok = AddVideoSurface(&description, &id);
    check(ok ? id != 0 && id != 0xfedcba : id == 0, "surface id");
    return id;
}

Bytes pixels(UINT32 id, UINT8 expected)
{
    UINT16 width = 0, height = 0;
    UINT8 bits = 0;
    check(GetVideoSurfaceDescription(id, &width, &height, &bits) &&
          width == 3 && height == 2 && bits == expected, "surface layout");
    UINT32 pitch = 0;
    BYTE* p = LockVideoSurface(id, &pitch);
    check(p && pitch == 16, "surface lock");
    const Bytes data(p, p + pitch * height);
    UnLockVideoSurface(id);
    return data;
}

void exercise(std::ofstream& out, const char* extension, bool pcx)
{
    char archive[] = "archive", mod[] = "mod";
    Image previous(nullptr, DestroyImage);
    Bytes original;
    unsigned rejected = 0;
    for (const char* stem : {"wahl", "defekt_mod", "defekt_slf"})
    {
        SGPFILENAME name{};
        check(std::snprintf(name, sizeof name, "Images\\%s.%s", stem, extension) > 0, "path");
        record(out, readFile(name, mod));
        record(out, readFile(name, archive));
        record(out, readFile(name, nullptr));

        Image image(CreateImage(name, IMAGE_ALLIMAGEDATA), DestroyImage);
        const UINT32 id = surface(name);
        check(bool(image) == bool(id), "different image and surface status");
        const bool first = std::strcmp(stem, "wahl") == 0;
        if (!image)
        {
            check(!first && previous && ++rejected == 1, "wrong number of rejections");
            std::strcpy(previous->ImageFile, name);
            std::array<unsigned char, sizeof(image_type)> snapshot{};
            std::memcpy(snapshot.data(), previous.get(), snapshot.size());
            check(!LoadImageData(previous.get(), IMAGE_ALLIMAGEDATA) &&
                  !std::memcmp(snapshot.data(), previous.get(), snapshot.size()) &&
                  imageBytes(previous.get()) == original, "invalid replacement changed image");
            record(out, {});
            continue;
        }
        record(out, imageBytes(image.get()));
        record(out, pixels(id, 16));
        if (first)
        {
            original = imageBytes(image.get());
            previous = std::move(image);
            const UINT32 src = pcx ? surface(name, true) : id;
            const UINT32 dst = surface(nullptr);
            check(src && dst, "copy surfaces");
            if (pcx) record(out, pixels(src, 8));
            check(BltVideoSurface(dst, src, 0, 0, 0, 0, nullptr), "managed copy");
            record(out, pixels(dst, 16));
            check(DeleteVideoSurfaceFromIndex(dst), "delete target");
            if (pcx) check(DeleteVideoSurfaceFromIndex(src), "delete indexed");
        }
        check(DeleteVideoSurfaceFromIndex(id), "delete surface");
    }
    check(rejected == 1, "missing invalid image");
}
}

int main(int argc, char** argv)
{
    try
    {
        const auto options = p710::ParseNativeOptions(argc, argv);
        std::filesystem::current_path(options.profile);
        p710::InitializeNativeVFS(options, {options.profile / "vfs_config.ini"});
        check(InitializeVideoSurfaceManager(), "surface manager");
        std::ofstream out;
        out.exceptions(std::ios::failbit | std::ios::badbit);
        out.open("Temp/raster.bin", std::ios::binary);
        exercise(out, "pcx", true);
        exercise(out, "tga", false);
        out.close();
        check(ShutdownVideoSurfaceManager(), "surface shutdown");
#ifdef P710_COUNT_IMAGE
        check(writeRustCalls(), "counters");
#endif
        fileman::CloseAll();
        vfs::Log::flushDeleteAll();
        vfs::CVirtualFileSystem::shutdownVFS();
        vfs::ObjectAllocator::clear();
        return 0;
    }
    catch (const std::exception& error)
    {
        std::fprintf(stderr, "%s\n", error.what());
        return 1;
    }
}
