#include "image_probe.h"
#include "vobject.h"

namespace
{
std::ofstream out;
unsigned images, rejections, surfaces, objects;
std::string location;

template<typename T>
void append(Bytes& bytes, const T& value)
{
    const auto* start = reinterpret_cast<const UINT8*>(&value);
    bytes.insert(bytes.end(), start, start + sizeof value);
}

void copy(Bytes& bytes, const void* pointer, std::size_t count)
{
    check(bool(pointer) == bool(count) && count <= 4096, "section length");
    if (count)
    {
        const auto* start = static_cast<const UINT8*>(pointer);
        bytes.insert(bytes.end(), start, start + count);
    }
}

void frames(Bytes& bytes, const ETRLEObject* frame, UINT16 count, UINT32 limit)
{
    check(count <= 3 && bool(count) == bool(frame), "frame count");
    for (unsigned i = 0; i < count; ++i)
    {
        const auto& f = frame[i];
        check(f.uiDataOffset <= limit && f.uiDataLength <= limit - f.uiDataOffset, "frame range");
        append(bytes, f.uiDataOffset);
        append(bytes, f.uiDataLength);
        append(bytes, f.sOffsetX);
        append(bytes, f.sOffsetY);
        append(bytes, f.usWidth);
        append(bytes, f.usHeight);
    }
}

Bytes imageBytes(HIMAGE image)
{
    check(image && std::memchr(image->ImageFile, 0, sizeof image->ImageFile), "image name");
    Bytes data;
    copy(data, image->ImageFile, std::strlen(image->ImageFile) + 1);
    append(data, image->iFileLoader);
    append(data, image->usWidth);
    append(data, image->usHeight);
    append(data, image->ubBitDepth);
    append(data, image->fFlags);
    append(data, image->usNumberOfObjects);
    append(data, image->uiSizePixData);
    append(data, image->uiAppDataSize);
    check(bool(image->pPalette) == bool(image->fFlags & IMAGE_PALETTE), "palette status");
    if (image->pPalette) copy(data, image->pPalette, sizeof(SGPPaletteEntry) * 256);
    check(!image->pui16BPPPalette, "unexpected secondary palette");
    copy(data, image->pImageData, image->uiSizePixData);
    frames(data, image->pETRLEObject, image->usNumberOfObjects, image->uiSizePixData);
    copy(data, image->pAppData, image->uiAppDataSize);
    return data;
}

void image(const std::string& path, unsigned reader, ImageFileType::TestOrder order, UINT16 mask, bool implicit = false)
{
    location = path + " image " + std::to_string(order) + " mask " + std::to_string(mask);
    SGPFILENAME name{};
    check(path.size() < sizeof name, "long filename");
    std::strcpy(name, path.c_str());
    Image result(implicit ? CreateImage(name, mask) : CreateImage(name, mask, order), DestroyImage);
    if (!reader)
    {
        check(!result, "unexpected valid image");
        record(out, {});
        ++rejections;
        return;
    }
    check(result && result->iFileLoader == reader, "unexpected image loader");
    record(out, imageBytes(result.get()));
    ++images;
}

void unchanged(const std::string& broken, const char* extension)
{
    location = broken + " unchanged";
    SGPFILENAME name{};
    std::snprintf(name, sizeof name, "Images\\wahl.%s", extension);
    Image previous(CreateImage(name, IMAGE_ALLDATA), DestroyImage);
    check(bool(previous), "old image");
    check(broken.size() < sizeof previous->ImageFile, "replacement path");
    std::strcpy(previous->ImageFile, broken.c_str());
    const auto original = imageBytes(previous.get());
    std::array<unsigned char, sizeof(image_type)> snapshot{};
    std::memcpy(snapshot.data(), previous.get(), snapshot.size());
    check(!LoadImageData(previous.get(), IMAGE_ALLDATA) &&
          !std::memcmp(snapshot.data(), previous.get(), snapshot.size()) &&
          imageBytes(previous.get()) == original, "invalid replacement changed image");
    record(out, original);
}

void surface(const std::string& path, UINT32 extra, bool success)
{
    location = path + " surface";
    VSURFACE_DESC description{};
    description.fCreateFlags = VSURFACE_CREATE_FROMFILE | VSURFACE_SYSTEM_MEM_USAGE | extra;
    check(path.size() < sizeof description.ImageFile, "surface name");
    std::strcpy(description.ImageFile, path.c_str());
    UINT32 id = 0xfedcba;
    check(bool(AddVideoSurface(&description, &id)) == success, "surface result");
    if (!success)
    {
        check(id == 0, "failed surface id");
        record(out, {});
        return;
    }
    UINT16 width = 0, height = 0;
    UINT8 bits = 0;
    check(id && id != 0xfedcba && GetVideoSurfaceDescription(id, &width, &height, &bits) &&
          width == 4 && height == 2 && bits == 16, "surface layout");
    UINT32 pitch = 0;
    BYTE* p = LockVideoSurface(id, &pitch);
    check(p && pitch == 16, "surface lock");
    record(out, Bytes(p, p + pitch * height));
    UnLockVideoSurface(id);
    check(DeleteVideoSurfaceFromIndex(id), "delete surface");
    ++surfaces;
}

void object(const std::string& path, UINT32 extra, bool success)
{
    location = path + " object";
    VOBJECT_DESC description{};
    description.fCreateFlags = VOBJECT_CREATE_FROMFILE | extra;
    check(path.size() < sizeof description.ImageFile, "object name");
    std::strcpy(description.ImageFile, path.c_str());
    UINT32 id = 0xfedcba;
    check(bool(AddStandardVideoObject(&description, &id)) == success, "object result");
    if (!success)
    {
        check(id == 0xfedcba, "failed object id");
        record(out, {});
        return;
    }
    HVOBJECT value = nullptr;
    check(id != 0xfedcba && GetVideoObject(&value, id) && value, "get object");
    Bytes data{value->ubBitDepth};
    check(std::memchr(value->ImageFile, 0, sizeof value->ImageFile), "object filename");
    copy(data, value->ImageFile, std::strlen(value->ImageFile) + 1);
    if (value->ubBitDepth == 8)
    {
        check(value->pPaletteEntry && value->usNumberOfObjects, "indexed object");
        copy(data, value->pPaletteEntry, sizeof(SGPPaletteEntry) * 256);
        check(value->p16BPPPalette && value->pShadeCurrent == value->p16BPPPalette, "active palette");
        copy(data, value->p16BPPPalette, sizeof(UINT16) * 256);
        copy(data, value->pPixData, value->uiSizePixData);
        frames(data, value->pETRLEObject, value->usNumberOfObjects, value->uiSizePixData);
    }
    else
    {
        check((value->ubBitDepth == 16 || value->ubBitDepth == 32) &&
              value->usNumberOf16BPPObjects == 1 && value->p16BPPObject, "truecolor object");
        const auto& frame = value->p16BPPObject[0];
        check(frame.usWidth == 4 && frame.usHeight == 2, "truecolor dimensions");
        append(data, frame.sOffsetX);
        append(data, frame.sOffsetY);
        copy(data, frame.p16BPPData, 8 * value->ubBitDepth / 8);
    }
    record(out, data);
    check(DeleteVideoObjectFromIndex(id), "delete object");
    ++objects;
}

void exercise()
{
    using namespace ImageFileType;
    const std::string choice = "Images\\wahl.sti";
    char active[] = "Images\\wahl.png", mod[] = "mod", archive[] = "archive";
    auto loose = readFile(active, mod);
    auto packed = readFile(active, archive);
    auto selected = readFile(active, nullptr);
    check(loose != packed && (loose == selected || packed == selected), "profile selection");
    bool winnerMod = selected == loose;
    for (const char* extension : {"sti", "png", "jpc.7z"})
    {
        SGPFILENAME path{};
        std::snprintf(path, sizeof path, "Images\\wahl.%s", extension);
        record(out, readFile(path, mod));
        record(out, readFile(path, archive));
        record(out, readFile(path, nullptr));
    }
    image(choice, STCI_FILE_READER, DEFAULT, IMAGE_ALLDATA);
    image(choice, JPC_FILE_READER, JPC_FALLBACK, IMAGE_ALLDATA, true);
    for (UINT16 mask = 0; mask <= IMAGE_ALLDATA; mask += 4)
    {
        image(choice, PNG_FILE_READER, PNG, mask);
        image(choice, JPC_FILE_READER, JPC, mask);
        image("Images\\rgb.png", PNG_FILE_READER, DEFAULT, mask);
        image("Images\\alpha.png", PNG_FILE_READER, DEFAULT, mask);
        image("Images\\einzel.jpc.7z", JPC_FILE_READER, DEFAULT, mask);
        image("Images\\rgb.jpc.7z", JPC_FILE_READER, DEFAULT, mask);
        image("Images\\alpha.jpc.7z", JPC_FILE_READER, DEFAULT, mask);
    }
    image("Images\\ohne.sti", 0, PNG, IMAGE_ALLDATA);
    image("Images\\ohne.sti", 0, JPC, IMAGE_ALLDATA);
    image("Images\\ohne.sti", STCI_FILE_READER, PNG_FALLBACK, IMAGE_ALLDATA);
    image("Images\\ohne.sti", STCI_FILE_READER, JPC_FALLBACK, IMAGE_ALLDATA);
    for (const auto flag : {VOBJECT_CREATE_FROMPNG, VOBJECT_CREATE_FROMJPC})
        object("Images\\ohne.sti", flag, false);
    for (const auto flag : {VOBJECT_CREATE_FROMPNG_FALLBACK, VOBJECT_CREATE_FROMJPC_FALLBACK})
        object("Images\\ohne.sti", flag, true);
    for (const auto flag : {VSURFACE_CREATE_FROMPNG, VSURFACE_CREATE_FROMJPC})
        surface("Images\\ohne.sti", flag, false);
    for (const auto flag : {VSURFACE_CREATE_FROMPNG_FALLBACK, VSURFACE_CREATE_FROMJPC_FALLBACK})
        surface("Images\\ohne.sti", flag, true);
    surface(choice, VSURFACE_CREATE_FROMPNG, true);
    surface(choice, VSURFACE_CREATE_FROMJPC, false);
    object(choice, VOBJECT_CREATE_FROMPNG, true);
    object(choice, VOBJECT_CREATE_FROMJPC, true);
    for (const auto* name : {"rgb.png", "alpha.png", "einzel.jpc.7z", "rgb.jpc.7z", "alpha.jpc.7z"})
    {
        const auto path = std::string("Images\\") + name;
        surface(path, 0, true);
        object(path, 0, true);
    }
    for (const char* layer : {"mod", "archive"})
    {
        const auto alternate = std::string("Images\\nur_") + layer + ".sti";
        image(alternate, PNG_FILE_READER, PNG_FALLBACK, IMAGE_ALLDATA);
        image(alternate, JPC_FILE_READER, JPC_FALLBACK, IMAGE_ALLDATA);
        surface(alternate, VSURFACE_CREATE_FROMJPC, true);
        const auto stem = std::string("Images\\defekt_") + layer;
        const auto name = stem + ".sti";
        const bool valid = (std::strcmp(layer, "mod") == 0) != winnerMod;
        image(name, STCI_FILE_READER, DEFAULT, IMAGE_ALLDATA);
        for (auto mask : {0, IMAGE_ALLDATA})
        {
            image(name, valid ? PNG_FILE_READER : 0, PNG_FALLBACK, mask);
            image(name, valid ? JPC_FILE_READER : 0, JPC_FALLBACK, mask);
        }
        surface(name, VSURFACE_CREATE_FROMPNG_FALLBACK, valid);
        object(name, VOBJECT_CREATE_FROMJPC_FALLBACK, valid);
        if (!valid)
        {
            unchanged(stem + ".png", "png");
            unchanged(stem + ".jpc.7z", "jpc.7z");
        }
    }
}
}

int main(int argc, char** argv)
{
    try
    {
        const auto options = p710::ParseNativeOptions(argc, argv);
        std::filesystem::current_path(options.profile);
        p710::InitializeNativeVFS(options, {options.profile / "vfs_config.ini"});
        check(InitializeVideoSurfaceManager() && InitializeVideoObjectManager(), "graphics init");
        out.exceptions(std::ios::failbit | std::ios::badbit);
        out.open("Temp/png.bin", std::ios::binary);
        exercise();
        out.close();
#ifdef P710_COUNT_IMAGE
        check(writeRustCalls(), "PNG counters");
#endif
        check(ShutdownVideoObjectManager() && ShutdownVideoSurfaceManager(), "graphics shutdown");
        fileman::CloseAll();
        vfs::Log::flushDeleteAll();
        vfs::CVirtualFileSystem::shutdownVFS();
        vfs::ObjectAllocator::clear();
        std::printf("images=%u rejected=%u surfaces=%u objects=%u\n", images, rejections, surfaces, objects);
        return 0;
    }
    catch (const std::exception& error)
    {
        std::fprintf(stderr, "%s %s\n", location.c_str(), error.what());
        return 1;
    }
}
