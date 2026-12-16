#pragma once
#include "Music Control.h"
#include "loading_probe.h"

extern "C" void __real__Z20InitializeMusicListsv();
extern "C" void __real__Z18ShutdownMusicListsv();
extern "C" BOOLEAN __real__Z15SoundFileExistsPKcPcm(const char*, char*, std::size_t);

namespace playlist_probe {
using loading_probe::require;
inline thread_local bool reading = false;
inline unsigned opened = 0, closed = 0, lookups = 0;
inline std::vector<std::uint8_t> bytes;

inline void word(unsigned n) {
    require(n <= 65535);
    bytes.push_back(n & 255);
    bytes.push_back(n >> 8);
}

inline void name(const char* text) {
    require(text != nullptr);
    const auto len = ::strnlen(text, 64);
    require(len < 64);
    bytes.push_back(static_cast<std::uint8_t>(len));
    bytes.insert(bytes.end(), text, text + len);
}

inline void empty() {
    for (const auto& group : MusicLists) require(group.empty());
}

inline void finish() {
    require(opened == 1 && closed == 1 && !reading && lookups == 1116 && bytes.size() < 256 * 1024);
    auto* p = loading_probe::insert_packet(loading_probe::trace().size(), bytes.size() + 8);
    std::memcpy(p, bytes.data(), bytes.size());
    p += bytes.size();
    loading_probe::put32(p, static_cast<std::uint32_t>(bytes.size()));
    std::memcpy(p, "MUS1", 4);
}
}

extern "C" BOOLEAN __wrap__Z15SoundFileExistsPKcPcm(const char* stem, char* found, std::size_t capacity) {
    namespace list = playlist_probe;
    if (!list::reading) return __real__Z15SoundFileExistsPKcPcm(stem, found, capacity);
    list::require(found && capacity == 64 && ++list::lookups <= 1116);
    list::name(stem);
    const auto ok = __real__Z15SoundFileExistsPKcPcm(stem, found, capacity);
    list::bytes.push_back(ok ? 1 : 0);
    if (ok) list::name(found);
    return ok;
}

extern "C" void __wrap__Z20InitializeMusicListsv() {
    namespace list = playlist_probe;
    list::require(loading_probe::main_thread() && ++list::opened == 1 && !list::closed);
    list::empty();
    list::reading = true;
    __real__Z20InitializeMusicListsv();
    list::reading = false;
    list::require(list::lookups == 1116);
    for (const auto& group : MusicLists) {
        list::require(group.size() <= 104);
        list::word(static_cast<unsigned>(group.size()));
        for (const auto* path : group) {
            list::require(path && ::strnlen(path, 64) < 64);
            list::bytes.insert(list::bytes.end(), path, path + 64);
        }
    }
}

extern "C" void __wrap__Z18ShutdownMusicListsv() {
    namespace list = playlist_probe;
    list::require(loading_probe::main_thread() && list::opened == 1 && ++list::closed == 1);
    __real__Z18ShutdownMusicListsv();
    list::empty();
}
