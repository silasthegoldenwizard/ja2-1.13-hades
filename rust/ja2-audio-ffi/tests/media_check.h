#pragma once
#include "media_verify.h"

extern "C" Ja2MediaRead __real_ja2_audio_media_read(
    std::uint32_t, std::uint32_t, std::uint64_t, std::int32_t, std::uint8_t);
extern "C" Ja2MediaSeek __real_ja2_audio_media_seek(
    std::uint32_t, std::uint32_t, std::int64_t, std::int32_t);

namespace media_check {
inline std::size_t number = 0;
inline void require(bool ok, const char* what) {
    ++number;
    if (!ok) {
        std::fprintf(stderr, "media check %zu: %s\n", number, what);
        std::exit(EXIT_FAILURE);
    }
}

struct ReadTrial {
    UINT32 size, position;
    U64 total;
    std::int32_t requested;
    UINT8 dest;
    Ja2MediaRead real, reply;
    unsigned calls = 0;
};
struct SeekTrial {
    UINT32 size, position;
    I64 offset;
    std::int32_t whence;
    Ja2MediaSeek real, reply;
    unsigned calls = 0;
};
inline ReadTrial* activeRead = nullptr;
inline SeekTrial* activeSeek = nullptr;

inline auto fields(const Ja2MediaRead& r) {
    return std::tie(r.total, r.position, r.count, r.first, r.following,
                    r.status, r.reserved);
}
inline auto fields(const Ja2MediaSeek& r) {
    return std::tie(r.value, r.position, r.status);
}
}

extern "C" Ja2MediaRead __wrap_ja2_audio_media_read(
    std::uint32_t size, std::uint32_t position, std::uint64_t total,
    std::int32_t requested, std::uint8_t dest) {
    using namespace media_check;
    require(!activeSeek, "read statt seek aufgerufen");
    auto* t = activeRead;
    if (t) {
        require(++t->calls == 1, "read-Helfer mehrfach aufgerufen");
        require(std::tie(size, position, total, requested, dest) ==
                std::tie(t->size, t->position, t->total, t->requested, t->dest),
                "read-ABI-Argumente");
    }
    const auto got = __real_ja2_audio_media_read(size, position, total, requested, dest);
    if (!t) return got;
    require(fields(got) == fields(t->real), "echte read-Antwort");
    return t->reply;
}

extern "C" Ja2MediaSeek __wrap_ja2_audio_media_seek(
    std::uint32_t size, std::uint32_t position, std::int64_t offset, std::int32_t whence) {
    using namespace media_check;
    require(!activeRead, "seek statt read aufgerufen");
    auto* t = activeSeek;
    if (t) {
        require(++t->calls == 1, "seek-Helfer mehrfach aufgerufen");
        require(std::tie(size, position, offset, whence) ==
                std::tie(t->size, t->position, t->offset, t->whence),
                "seek-ABI-Argumente");
    }
    const auto got = __real_ja2_audio_media_seek(size, position, offset, whence);
    if (!t) return got;
    require(fields(got) == fields(t->real), "echte seek-Antwort");
    return t->reply;
}

namespace media_check {
inline constexpr UINT32 split = INT32_MAX, limit = UINT32_MAX;
inline constexpr U64 top = UINT64_MAX;

inline void abi() {
    constexpr UINT32 edges[] = {0, 1, 2, split - 1, split, split + 1, limit - 1, limit};
    constexpr U64 totals[] = {0, 1, top - split, top - 1, top};
    constexpr std::int32_t requests[] = {INT32_MIN, -1, 0, 1, 2, INT32_MAX};
    constexpr UINT8 destinations[] = {0, 1, 255};
    constexpr std::int32_t origins[] = {0, 1, 2, 3, 0x40000, INT32_MIN, -1, INT32_MAX};
    constexpr std::int32_t flags[] = {0, 0x10000, 0x20000, 0x30000};

    for (auto size : edges) for (auto pos : edges) {
        for (auto total : totals) for (auto req : requests) for (auto dest : destinations)
            require(read(size, pos, total, req, dest,
                         ::ja2_audio_media_read(size, pos, total, req, dest)), "read-ABI");

        for (auto origin : origins) for (auto flag : flags) {
            const I64 base = origin == 1 ? pos : origin == 2 ? size : 0u;
            const I64 low = -base, high = static_cast<I64>(size) - base;
            const I64 offsets[] = {INT64_MIN, INT64_MAX, -1, 0, 1,
                                   low - 1, low, low + 1, high - 1, high, high + 1};
            const auto whence = origin | flag;
            for (auto off : offsets)
                require(seek(size, pos, off, whence,
                             ::ja2_audio_media_seek(size, pos, off, whence)), "seek-ABI");
        }
    }
}

inline constexpr UINT8 guardByte = 0xa5;
inline constexpr U64 initialCursor = 99;
inline void reset(Effect effect = Ok) {
    logOps.clear();
    cursor = initialCursor;
    faultAt = effect == Ok ? 0 : 3;
    fault = effect;
    target.fill(guardByte);
}

template<class T>
void read_case(T& s, ReadTrial t, int result, bool error,
               std::initializer_list<Op> ops, Effect effect = Ok,
               const UINT8* memoryData = nullptr) {
    reset(effect);
    s.size = t.size;
    s.position = t.position;
    s.bytesRead = t.total;
    s.callbackError = false;
    activeRead = &t;
    const int got = T::read(&s, target.data() + 1, t.requested);
    activeRead = nullptr;

    require(t.calls == 1 && got == result, "read-Aufruf oder Rückgabewert");
    require(s.position == (result > 0 ? t.reply.position : t.position) &&
            s.bytesRead == (result > 0 ? t.reply.total : t.total) &&
            s.callbackError == error, "read-Zustand");
    require(logOps == std::vector<Op>(ops), "FileMan-Reihenfolge oder Argumente");

    auto expected = target;
    expected.fill(guardByte);
    U64 end = initialCursor;
    if (ops.size()) {
        end = static_cast<U64>(t.reply.first) + t.reply.following;
        const auto n = (ops.end() - 1)->got;
        for (UINT32 i = 0; i < n; ++i) expected[i + 1] = fileByte(end++);
    } else if (memoryData) {
        std::copy_n(memoryData, t.reply.count, expected.begin() + 1);
    }
    require(target == expected && cursor == end, "read-Puffer oder FileMan-Cursor");
}

template<class T>
void file_dispatch() {
    T s{};
    s.file = 27;
    ReadTrial t{limit, split + 17, top - 2, 6, 1,
                {3, split + 23, 6, split, 17, 0, 0},
                {123, split + 26, 3, 41, 7, 0, 0}};
    for (UINT32 status : {1u, 2u}) {
        auto rejected = t;
        rejected.reply.status = status;
        read_case(s, rejected, status == 1 ? AVERROR(EINVAL) : AVERROR_EOF, false, {});
    }

    const Op first{FileSeekOp, s.file, 41, FILE_SEEK_FROM_START, Ok, 0};
    const Op following{FileSeekOp, s.file, 7, FILE_SEEK_FROM_CURRENT, Ok, 0};
    read_case(s, t, 3, false, {first, following, {FileReadOp, s.file, 3, 0, Ok, 3}});
    for (auto effect : {Short, False, Throw})
        read_case(s, t, AVERROR(EIO), true,
                  {first, following, {FileReadOp, s.file, 3, 0, effect,
                                      effect == Short ? 2u : 0u}}, effect);

    t.reply.first = t.reply.following = 0;
    read_case(s, t, 3, false, {{FileSeekOp, s.file, 0, FILE_SEEK_FROM_START, Ok, 0},
                              {FileReadOp, s.file, 3, 0, Ok, 3}});
}

template<class T>
void seek_dispatch() {
    for (UINT32 status : {0u, 1u, 2u}) {
        reset();
        T s{};
        SeekTrial t{limit, split + 17, -7, AVSEEK_FORCE | SEEK_CUR,
                    {split + 10, split + 10, 0}, {123, 9, status}};
        s.size = t.size;
        s.position = t.position;
        s.bytesRead = top;
        activeSeek = &t;
        const I64 got = T::seek(&s, t.offset, t.whence);
        activeSeek = nullptr;
        require(t.calls == 1 && got == (status == 1 ? AVERROR(EINVAL) : t.reply.value),
                "seek-Aufruf oder Rückgabewert");
        require(s.position == (status == 0 ? t.reply.position : t.position) &&
                s.bytesRead == top && !s.callbackError, "seek-Zustand");
        require(logOps.empty() && cursor == initialCursor &&
                std::all_of(target.begin(), target.end(), [](UINT8 b) { return b == guardByte; }),
                "seek-Nebenwirkung");
    }
}

inline void dispatch() {
    file_dispatch<::audio::Impl>();
    file_dispatch<::video::Impl>();
    seek_dispatch<::audio::Impl>();
    seek_dispatch<::video::Impl>();

    const std::array<UINT8, 10> source{{11, 22, 33, 44, 55, 66, 77, 88, 99, 110}};
    ::audio::Impl s{};
    s.memory = source.data();
    read_case(s, {10, 2, top - 1, 6, 1, {4, 8, 6, 2, 0, 0, 0},
                  {321, 7, 2, 0, 0, 0, 0}}, 2, false, {}, Ok, source.data() + 2);
}
}

inline int run_media_check(const std::string& mode) {
    media_check::number = 0;
    if (mode == "--abi") media_check::abi();
    else if (mode == "--dispatch") media_check::dispatch();
    else return EXIT_FAILURE;
    std::printf("PASS: %zu media %s checks\n", media_check::number, mode.c_str() + 2);
    return EXIT_SUCCESS;
}
