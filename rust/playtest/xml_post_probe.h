#pragma once
#include "AimArchives.h"
#include "faces.h"
#include <cerrno>
#include <climits>
#include <cstdlib>
#include <cstring>
#include <unistd.h>

extern "C" BOOLEAN __real__Z21ReadInSmallFacesStatsP21RPC_SMALL_FACE_VALUESPc(RPC_SMALL_FACE_VALUES*, STR);
extern "C" BOOLEAN __real__Z19ReadInAimOldArchivePch(STR, BOOLEAN);
extern "C" BOOLEAN __real__Z24ReadInDifficultySettingsPch(STR, BOOLEAN);

namespace ja2_xml_post {
static_assert(sizeof(wchar_t) == 4 && NUM_PROFILES == 255);
static_assert(sizeof(gRPCSmallFaceValues) / sizeof(gRPCSmallFaceValues[0]) == 200);
inline unsigned stage = 0;
inline int bound_fd = -1;
inline unsigned char buffer[255 * (1 + (160 + 160 + 1120) * 4 + 2 + 1)];

[[noreturn]] inline void reject() { _exit(125); }

inline int descriptor() {
    const char* p = std::getenv("JA2_TEST_XML_POST");
    if (!p) return -1;
    int n = 0;
    for (; *p; ++p) {
        const int d = *p - '0';
        if (d < 0 || d > 9 || n > (INT_MAX - d) / 10) return -2;
        n = n * 10 + d;
    }
    return n >= 3 ? n : -2;
}

inline bool accept(int fd, unsigned expected, bool english) {
    if (fd == -1) return bound_fd == -1;
    if (fd < 3 || !english || stage != expected ||
        (bound_fd != -1 && bound_fd != fd)) return false;
    bound_fd = fd;
    ++stage;
    return true;
}

template<class T> inline void pack(unsigned char*& p, const T& v) {
    if (sizeof v > static_cast<std::size_t>(buffer + sizeof buffer - p)) reject();
    std::memcpy(p, &v, sizeof v);
    p += sizeof v;
}

inline bool send(int fd, const unsigned char* end) {
    for (const unsigned char* p = buffer; p != end;) {
        const auto n = ::write(fd, p, end - p);
        if (n > 0) p += n;
        else if (n == 0 || errno != EINTR) return false;
    }
    return true;
}

inline bool faces(int fd) {
    auto* p = buffer;
    for (const auto& r : gRPCSmallFaceValues) {
        pack(p, r.bEyesX); pack(p, r.bEyesY);
        pack(p, r.bMouthX); pack(p, r.bMouthY);
        pack(p, r.uiIndex); pack(p, r.FaceIndex);
    }
    return send(fd, p);
}

inline bool archive(int fd) {
    auto* p = buffer;
    for (const auto& r : gAimOldArchives) {
        pack(p, r.uiIndex); pack(p, r.szNickName); pack(p, r.szName);
        pack(p, r.szBio); pack(p, r.FaceID); pack(p, r.visibleOldMerc);
    }
    return send(fd, p);
}
}

extern "C" BOOLEAN __wrap__Z21ReadInSmallFacesStatsP21RPC_SMALL_FACE_VALUESPc(RPC_SMALL_FACE_VALUES* values, STR path) {
    const BOOLEAN result = __real__Z21ReadInSmallFacesStatsP21RPC_SMALL_FACE_VALUESPc(values, path);
    const int saved = errno;
    const int fd = ja2_xml_post::descriptor();
    if (!ja2_xml_post::accept(fd, 0, true) ||
        (fd >= 3 && result && (values != gRPCSmallFaceValues || !ja2_xml_post::faces(fd))))
        ja2_xml_post::reject();
    errno = saved;
    return result;
}

extern "C" BOOLEAN __wrap__Z19ReadInAimOldArchivePch(STR path, BOOLEAN localized) {
    const BOOLEAN result = __real__Z19ReadInAimOldArchivePch(path, localized);
    const int saved = errno;
    const int fd = ja2_xml_post::descriptor();
    if (!ja2_xml_post::accept(fd, 1, !localized) ||
        (fd >= 3 && result && !ja2_xml_post::archive(fd)))
        ja2_xml_post::reject();
    errno = saved;
    return result;
}

extern "C" BOOLEAN __wrap__Z24ReadInDifficultySettingsPch(STR path, BOOLEAN localized) {
    const int saved = errno;
    const int fd = ja2_xml_post::descriptor();
    const bool valid = ja2_xml_post::accept(fd, 2, !localized) &&
        (fd < 3 || (ja2_xml_post::faces(fd) && ja2_xml_post::archive(fd)));
    errno = saved;
    const BOOLEAN result = __real__Z24ReadInDifficultySettingsPch(path, localized);
    if (!valid) ja2_xml_post::reject();
    return result;
}
