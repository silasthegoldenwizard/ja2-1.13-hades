#pragma once

#include "NativeRuntime.h"
#include "FileManBackend.h"
#include "FileManIO.h"
#include "himage.h"
#include "native_surface.h"
#include <vfs/Core/vfs.h>
#include <vfs/Tools/vfs_allocator.h>
#include <vfs/Tools/vfs_log.h>
#include <array>
#include <cstdio>
#include <cstring>
#include <filesystem>
#include <fstream>
#include <memory>
#include <stdexcept>
#include <string>
#include <vector>

#ifdef P710_COUNT_IMAGE
bool writeRustCalls();
#endif

namespace
{
using Bytes = std::vector<UINT8>;
using Image = std::unique_ptr<image_type, decltype(&DestroyImage)>;

void check(bool ok, const char* message)
{
    if (!ok) throw std::runtime_error(message);
}

void record(std::ofstream& out, const Bytes& data)
{
    const auto length = static_cast<std::uint32_t>(data.size());
    out.write(reinterpret_cast<const char*>(&length), sizeof length);
    if (length) out.write(reinterpret_cast<const char*>(data.data()), length);
}

Bytes readFile(char* path, char* profile)
{
    const HWFILE handle = FileOpen(path, FILE_ACCESS_READ | FILE_OPEN_EXISTING, FALSE, profile);
    check(handle != 0, "missing VFS file");
    const UINT32 length = FileGetSize(handle);
    check(length && length < 4096, "VFS file size");
    Bytes data(length);
    UINT32 received = 0;
    const bool success = FileRead(handle, data.data(), length, &received);
    FileClose(handle);
    check(success && received == length, "short VFS file");
    return data;
}

}
