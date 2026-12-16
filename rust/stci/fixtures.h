#pragma once

#include "FileManBackend.h"
#include <vfs/Core/Location/vfs_directory_tree.h>
#include <vfs/Core/vfs.h>
#include <vfs/Core/vfs_profile.h>
#include <vfs/Tools/vfs_allocator.h>
#include <vfs/Tools/vfs_log.h>
#include <memory>

static bool mountInputs(const vfs::Path &root)
{
    auto dir = std::make_unique<vfs::CReadOnlyDirectoryTree>(vfs::Path(), root);
    if (!dir->init()) return false;
    auto profile = std::make_unique<vfs::CVirtualProfile>("stci", root, false);
    profile->addLocation(dir.get());
    dir.release();
    auto *entry = profile.get();
    getVFS()->getProfileStack()->pushProfile(entry);
    profile.release();
    for (auto it = entry->begin(); !it.end(); it.next())
        if (!getVFS()->addLocation(it.value(), entry)) return false;
    return true;
}

static void closeInputs()
{
    fileman::CloseAll();
    vfs::Log::flushDeleteAll();
    vfs::CVirtualFileSystem::shutdownVFS();
    vfs::ObjectAllocator::clear();
}
