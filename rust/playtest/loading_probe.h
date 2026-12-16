#pragma once

#include "types.h"
#include "native_surface.h"
#include "Loading Screen.h"
#include "GameSettings.h"

#include <array>
#include <cerrno>
#include <climits>
#include <cstddef>
#include <cstdint>
#include <cstdlib>
#include <cstdio>
#include <cstring>
#include <string>
#include <utility>
#include <vector>
#include <sys/stat.h>
#include <sys/syscall.h>
#include <unistd.h>

extern "C" {
UINT8 __real__Z15GetLoadScreenIDssa(INT16 x, INT16 y, INT8 z);
void __real__Z23DisplayLoadScreenWithIDh(UINT8 id);
BOOLEAN __real__Z10FileExistsPKc(const char* path);
BOOLEAN __real__Z23AddStandardVideoSurfaceP13VSURFACE_DESCPj(
    VSURFACE_DESC* desc, UINT32* id);
BOOLEAN __real__Z22BltStretchVideoSurfacejjiijP7SGPRectS0_(
    UINT32 dst, UINT32 src, INT32 x, INT32 y, UINT32 flags, SGPRect* a, SGPRect* b);
}

namespace loading_probe {

inline constexpr std::size_t max_trace = 48u * 1024u * 1024u;
inline constexpr std::size_t max_path = 4096;
inline constexpr std::size_t frame_bytes = 1280u * 720u * 2u;
static_assert(fade_probe::width == 1280 && fade_probe::height == 720);
static_assert(fade_probe::row_bytes == 1280u * 2u);

inline void require(bool ok, const char* file = __builtin_FILE(), unsigned line = __builtin_LINE()) {
    if (ok) return;
    const auto* slash = std::strrchr(file, '/');
    std::fprintf(stderr, "JA2-Probe %s %u\n", slash ? slash + 1 : file, line);
    constexpr char msg[] = "loading_probe: Nachweis fehlt oder ist ungueltig\n";
    (void)::write(STDERR_FILENO, msg, sizeof(msg) - 1);
    std::abort();
}

struct Query {
    bool exists = false;
    std::string path;
};

struct Active {
    std::array<Query, 64> queries;
    std::size_t count = 0;
    bool added = false;
    bool drawn = false;
    UINT32 surface = 0;
    UINT16 width = 0, height = 0;
    UINT32 aspect = 0;
    UINT8 mode = 0;
    SGPRect dst{};
    fade_probe::Image frame;
};

inline thread_local Active* active = nullptr;

struct Scope {
    Active* const saved;
    explicit Scope(Active* next = nullptr) noexcept : saved(active) { active = next; }
    ~Scope() { active = saved; }
    Scope(const Scope&) = delete;
    Scope& operator=(const Scope&) = delete;
};

inline bool main_thread() noexcept {
    return ::syscall(SYS_gettid) == ::getpid();
}

inline std::vector<std::uint8_t>& trace() {
    static std::vector<std::uint8_t> bytes{3};
    return bytes;
}

inline std::uint8_t* insert_packet(std::size_t offset, std::size_t size) {
    auto& bytes = trace();
    const auto old = bytes.size();
    require(offset <= old && size <= max_trace - old);
    bytes.resize(old + size);
    auto* p = bytes.data() + offset;
    std::memmove(p + size, p, old - offset);
    return p;
}

inline void put16(std::uint8_t*& p, std::uint16_t v) noexcept {
    *p++ = static_cast<std::uint8_t>(v);
    *p++ = static_cast<std::uint8_t>(v >> 8);
}

inline void put32(std::uint8_t*& p, std::uint32_t v) noexcept {
    put16(p, static_cast<std::uint16_t>(v));
    put16(p, static_cast<std::uint16_t>(v >> 16));
}

inline void record_display(std::size_t offset, UINT8 id, UINT8 last,
                           const Active& state) {
    require(state.added && state.drawn);
    std::size_t size = 5 + 25 + frame_bytes;
    for (std::size_t i = 0; i < state.count; ++i)
        size += 3 + state.queries[i].path.size();

    auto* p = insert_packet(offset, size);
    *p++ = 2;
    *p++ = id;
    *p++ = last;
    put16(p, static_cast<std::uint16_t>(state.count));
    for (std::size_t i = 0; i < state.count; ++i) {
        const auto& q = state.queries[i];
        *p++ = q.exists ? 1 : 0;
        put16(p, static_cast<std::uint16_t>(q.path.size()));
        std::memcpy(p, q.path.data(), q.path.size());
        p += q.path.size();
    }
    put16(p, state.width);
    put16(p, state.height);
    put32(p, state.aspect);
    *p++ = state.mode;
    put32(p, state.dst.iLeft);
    put32(p, state.dst.iTop);
    put32(p, state.dst.iRight);
    put32(p, state.dst.iBottom);
    for (std::size_t y = 0; y < fade_probe::height; ++y) {
        std::memcpy(p, state.frame.row(y), fade_probe::row_bytes);
        p += fade_probe::row_bytes;
    }
}

inline bool finish() {
    const char* s = std::getenv("JA2_TEST_LOADING");
    if (!s || !*s) return false;
    int fd = 0;
    for (; *s; ++s) {
        if (*s < '0' || *s > '9') return false;
        const int digit = *s - '0';
        if (fd > (INT_MAX - digit) / 10) return false;
        fd = fd * 10 + digit;
    }
    if (fd < 3) return false;

    const std::string link = "/proc/self/fd/" + std::to_string(fd);
    constexpr char expected[] = "/memfd:ja2-loading (deleted)";
    char target[sizeof(expected)];
    ssize_t n;
    do {
        n = ::readlink(link.c_str(), target, sizeof(target));
    } while (n < 0 && errno == EINTR);
    if (n != static_cast<ssize_t>(sizeof(expected) - 1) ||
        std::memcmp(target, expected, sizeof(expected) - 1) != 0)
        return false;

    struct stat st {};
    if (::fstat(fd, &st) != 0 || !S_ISREG(st.st_mode) || st.st_size != 0 ||
        ::lseek(fd, 0, SEEK_CUR) != 0)
        return false;

    const auto& bytes = trace();
    std::size_t pos = 0;
    while (pos < bytes.size()) {
        n = ::write(fd, bytes.data() + pos, bytes.size() - pos);
        if (n < 0 && errno == EINTR) continue;
        if (n <= 0) return false;
        pos += static_cast<std::size_t>(n);
    }
    return true;
}

} // namespace loading_probe

extern "C" UINT8 __wrap__Z15GetLoadScreenIDssa(INT16 x, INT16 y, INT8 z) {
    using namespace loading_probe;
    if (!main_thread()) return __real__Z15GetLoadScreenIDssa(x, y, z);
    const auto offset = trace().size();
    const Scope paused;
    const UINT8 result = __real__Z15GetLoadScreenIDssa(x, y, z);
    auto* p = insert_packet(offset, 8);
    *p++ = 1;
    put16(p, static_cast<std::uint16_t>(x));
    put16(p, static_cast<std::uint16_t>(y));
    put16(p, static_cast<std::uint16_t>(z));
    *p = result;
    return result;
}

extern "C" void __wrap__Z23DisplayLoadScreenWithIDh(UINT8 id) {
    using namespace loading_probe;
    if (!main_thread()) {
        __real__Z23DisplayLoadScreenWithIDh(id);
        return;
    }
    const auto offset = trace().size();
    Active state;
    UINT8 last;
    {
        const Scope scope(&state);
        __real__Z23DisplayLoadScreenWithIDh(id);
        last = gubLastLoadingScreenID;
    }
    record_display(offset, id, last, state);
}

extern "C" BOOLEAN __wrap__Z10FileExistsPKc(const char* path) {
    using namespace loading_probe;
    auto* state = active;
    if (!state || state->added) return __real__Z10FileExistsPKc(path);

    const Scope paused;
    const auto len = path ? ::strnlen(path, max_path + 1) : max_path + 1;
    const bool fits = len <= max_path && state->count < state->queries.size();
    std::string captured;
    if (fits) captured.assign(path, len);
    const BOOLEAN result = __real__Z10FileExistsPKc(path);
    require(fits);
    state->queries[state->count++] = Query{result != 0, std::move(captured)};
    return result;
}

extern "C" BOOLEAN __wrap__Z23AddStandardVideoSurfaceP13VSURFACE_DESCPj(
    VSURFACE_DESC* desc, UINT32* id) {
    using namespace loading_probe;
    auto* state = active;
    if (!state) return __real__Z23AddStandardVideoSurfaceP13VSURFACE_DESCPj(desc, id);

    const Scope paused;
    const auto len = desc ? ::strnlen(desc->ImageFile, sizeof(desc->ImageFile)) : 0;
    const std::string image = desc ? std::string(desc->ImageFile, len) : std::string();
    const BOOLEAN result = __real__Z23AddStandardVideoSurfaceP13VSURFACE_DESCPj(desc, id);
    if (result) {
        require(desc && len < sizeof(desc->ImageFile) && id && !state->added && state->count != 0);
        const auto& q = state->queries[state->count - 1];
        require(q.exists && q.path == image);
        state->surface = *id;
        state->added = true;
    }
    return result;
}

extern "C" BOOLEAN __wrap__Z22BltStretchVideoSurfacejjiijP7SGPRectS0_(
    UINT32 dst, UINT32 src, INT32 x, INT32 y, UINT32 flags, SGPRect* a, SGPRect* b) {
    using namespace loading_probe;
    auto* state = active;
    if (!state)
        return __real__Z22BltStretchVideoSurfacejjiijP7SGPRectS0_(dst, src, x, y, flags, a, b);

    const Scope paused;
    if (!state->added || src != state->surface || dst != FRAME_BUFFER)
        return __real__Z22BltStretchVideoSurfacejjiijP7SGPRectS0_(dst, src, x, y, flags, a, b);

    UINT8 depth = 0;
    require(GetVideoSurfaceDescription(src, &state->width, &state->height, &depth) && depth == 16);
    require(!x && !y && !flags && a && b && !a->iLeft && !a->iTop &&
            a->iRight == state->width && a->iBottom == state->height);
    static_assert(sizeof(state->aspect) == sizeof(fLoadingScreenAspectRatio));
    std::memcpy(&state->aspect, &fLoadingScreenAspectRatio, sizeof(state->aspect));
    require(gGameExternalOptions.ubLoadscreenStretchMode <= 2);
    state->mode = static_cast<UINT8>(gGameExternalOptions.ubLoadscreenStretchMode);
    state->dst = *b;
    const auto before = fade_probe::snapshot(FRAME_BUFFER);
    const BOOLEAN result =
        __real__Z22BltStretchVideoSurfacejjiijP7SGPRectS0_(dst, src, x, y, flags, a, b);
    auto after = fade_probe::snapshot(FRAME_BUFFER);

    require(before.pitch == after.pitch && before.pitch == fade_probe::row_bytes + 8);
    const auto padding = before.pitch - fade_probe::row_bytes;
    for (std::size_t row = 0; row < fade_probe::height; ++row) {
        require(std::memcmp(before.row(row) + fade_probe::row_bytes,
                            after.row(row) + fade_probe::row_bytes, padding) == 0);
    }
    if (result) {
        require(!state->drawn);
        state->frame = std::move(after);
        state->drawn = true;
    }
    return result;
}
