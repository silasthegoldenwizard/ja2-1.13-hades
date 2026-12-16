// One synthetic archive per process. Exit 2 for rejection, 3 for missing member.
#include <vfs/Core/File/vfs_file.h>
#include <vfs/Ext/slf/vfs_slf_library.h>
#include <algorithm>
#include <iostream>
#include <string>
#include <vector>

int main(int argc, char **argv) {
    if (argc != 2 && argc != 3) return 1;
    vfs::CReadOnlyFile source{vfs::Path(argv[1])};
    vfs::CSLFLibrary archive(&source, vfs::Path());
    if (!archive.init()) return 2;
    if (argc == 2) {
        // The library iterates by handle. Compare contents in a stable order.
        std::vector<std::string> listing;
        for (auto it = archive.begin(); !it.end(); it.next()) {
            auto *file = it.value();
            listing.push_back(file->getPath().to_string() + "\t" + std::to_string(file->getSize()));
        }
        std::sort(listing.begin(), listing.end());
        for (const auto &line : listing) std::cout << line << '\n';
        return std::cout ? 0 : 1;
    }

    auto *file = archive.getFileTyped(vfs::Path(argv[2]));
    if (!file) return 3;
    if (!archive.openRead(file)) return 1;
    std::vector<vfs::Byte> bytes(archive.getSize(file));
    auto count = archive.read(file, bytes.data(), bytes.size());
    archive.close(file);
    if (count != bytes.size()) return 1;
    if (count) std::cout.write(bytes.data(), count);
    return std::cout ? 0 : 1;
}
