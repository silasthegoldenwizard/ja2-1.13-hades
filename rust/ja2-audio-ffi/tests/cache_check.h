#pragma once
#include "cache_verify.h"
#include <stdexcept>
#include <string>

extern "C" {
Ja2AudioKey __real_ja2_audio_cache_key(Ja2AudioKey);
Ja2AudioCacheChange __real_ja2_audio_cache_change(
    std::uint32_t, std::uint32_t, std::uint32_t, std::uint32_t);
std::uint32_t __real_ja2_audio_cache_admit(
    std::uint32_t, std::uint32_t, std::size_t, std::size_t);
std::uint32_t __real_ja2_audio_cache_rule(
    std::uint32_t, std::size_t, std::size_t);
}

namespace mixer_tests {
void check(bool, const char*);

namespace cache_wrap_detail {
constexpr std::uint32_t limit = 8u * 1024u * 1024u;
constexpr std::uint32_t thresholdArg = 12345;
constexpr std::uint32_t thresholdReply = 54321;

enum class Mode { idle, key, setFlags, lock, threshold, reject, evict, accept };

struct Observation {
    Mode mode = Mode::idle;
    unsigned calls = 0;
    std::size_t requested = 0;
    const std::string* source = nullptr;
};
inline thread_local Observation observation;

struct Scope {
    explicit Scope(Mode mode, const std::string* source = nullptr) {
        observation.mode = mode;
        observation.calls = 0;
        observation.source = source;
    }
    ~Scope() {
        observation.mode = Mode::idle;
        observation.source = nullptr;
    }
    Scope(const Scope&) = delete;
    Scope& operator=(const Scope&) = delete;
};

inline std::uint8_t replacement(std::size_t block, std::size_t offset) {
    return offset == 1 ? 0 : static_cast<std::uint8_t>(17 + 64 * block + offset);
}
}
}

extern "C" Ja2AudioKey __wrap_ja2_audio_cache_key(Ja2AudioKey input) {
    namespace d = mixer_tests::cache_wrap_detail;
    auto result = __real_ja2_audio_cache_key(input);
    if (!cache_check::key(input, result))
        throw std::runtime_error("Cache-ABI-Abweichung bei der Schluesselnormierung");
    auto& o = d::observation;
    if (o.mode == d::Mode::key) {
        const std::size_t block = o.calls++;
        const auto& source = *o.source;
        const std::size_t blocks = (source.size() + 63) / 64;
        mixer_tests::check(block < blocks, "Zusaetzlicher Schluesselblock");
        if (block < blocks) {
            bool equal = true;
            for (std::size_t j = 0; j < 64; ++j) {
                const auto i = block * 64 + j;
                const unsigned expected = i < source.size()
                    ? static_cast<unsigned char>(source[i]) : 0;
                equal &= input.bytes[j] == expected;
                result.bytes[j] = d::replacement(block, j);
            }
            mixer_tests::check(equal, "Schluesselblock: Bytes, Reihenfolge oder Nullpolster");
        }
    }
    return result;
}

extern "C" Ja2AudioCacheChange __wrap_ja2_audio_cache_change(
    std::uint32_t op, std::uint32_t flags, std::uint32_t hits, std::uint32_t value) {
    namespace d = mixer_tests::cache_wrap_detail;
    const auto result = __real_ja2_audio_cache_change(op, flags, hits, value);
    if (!cache_check::change(op, flags, hits, value, result))
        throw std::runtime_error("Cache-ABI-Abweichung bei der Zustandsaenderung");
    auto& o = d::observation;
    if (o.mode == d::Mode::setFlags || o.mode == d::Mode::lock) {
        const bool set = o.mode == d::Mode::setFlags;
        const bool expected = o.calls++ == 0 &&
            op == (set ? 4u : 2u) && flags == (set ? 1u : 3u) &&
            hits == (set ? 0u : 101u) && value == (set ? 8u : 0u);
        mixer_tests::check(expected, "Cache-Aenderung: Aufruf und Argumente");
        if (expected) return {set ? 3u : 9u, set ? 101u : 202u};
    }
    return result;
}

extern "C" std::uint32_t __wrap_ja2_audio_cache_admit(
    std::uint32_t phase, std::uint32_t limit, std::size_t requested,
    std::size_t used) {
    namespace d = mixer_tests::cache_wrap_detail;
    const auto result = __real_ja2_audio_cache_admit(phase, limit, requested, used);
    if (!cache_check::admit(phase, limit, requested, used, result))
        throw std::runtime_error("Cache-ABI-Abweichung bei der Aufnahme");
    auto& o = d::observation;
    if (o.mode != d::Mode::reject && o.mode != d::Mode::evict &&
        o.mode != d::Mode::accept) return result;

    constexpr std::uint32_t phases[] = {0, 2, 4, 5};
    const unsigned i = o.calls++;
    const unsigned count = o.mode == d::Mode::reject ? 1 :
                           o.mode == d::Mode::evict ? 3 : 4;
    if (o.mode == d::Mode::reject && i == 0 && phase == 0)
        o.requested = requested;
    // Alle Messwerte sind hier null, auch der Index des ersten freien Slots.
    const bool expected = i < count && phase == phases[i] &&
        limit == d::limit && used == 0 &&
        requested == o.requested && requested != 0 && requested <= d::limit;
    mixer_tests::check(expected, "Cache-Aufnahme: Phase, Reihenfolge oder Argumente");
    if (expected && o.mode == d::Mode::reject) return 1;
    if (expected && o.mode == d::Mode::evict && phase == 4) return 3;
    return result;
}

extern "C" std::uint32_t __wrap_ja2_audio_cache_rule(
    std::uint32_t op, std::size_t value, std::size_t used) {
    namespace d = mixer_tests::cache_wrap_detail;
    const auto result = __real_ja2_audio_cache_rule(op, value, used);
    if (!cache_check::rule(op, value, used, result))
        throw std::runtime_error("Cache-ABI-Abweichung bei der Cache-Regel");
    auto& o = d::observation;
    if (o.mode == d::Mode::threshold) {
        const bool expected = o.calls++ == 0 &&
            op == 1 && value == d::thresholdArg && used == 0;
        mixer_tests::check(expected, "Cache-Schwellwert: Aufruf und Argumente");
        if (expected) return d::thresholdReply;
    }
    return result;
}

namespace mixer_tests {
inline void cacheAbi() {
    using U = std::uint32_t;
    using Z = std::size_t;
    constexpr U max32 = 0xffffffffu;
    constexpr Z maxSize = ~Z{0};
    constexpr Z hard = 64 * 1024 * 1024;
    constexpr Z high = Z{1} << 32;

    for (unsigned start = 0; start < 256; ++start) {
        Ja2AudioKey input{};
        for (unsigned i = 0; i < 64; ++i)
            input.bytes[i] = static_cast<std::uint8_t>(start + i);
        check(cache_check::key(input, __real_ja2_audio_cache_key(input)),
              "ABI Schluessel: alle Bytewerte an jeder Position");
        input.bytes[0] = 0;
        input.bytes[31] = 0;
        input.bytes[32] = 0x5c;
        input.bytes[63] = 0x5a;
        check(cache_check::key(input, __real_ja2_audio_cache_key(input)),
              "ABI Schluessel: Bytes nach eingebetteter Null");
    }

    constexpr U ops[] = {0, 1, 2, 3, 4, 5, 6, 7, 8, 0x80000000u, max32};
    constexpr U masks[] = {0, 1, 2, 4, 6, 8, 15, 16, 0x80000000u, max32};
    constexpr U hits[] = {0, 1, 0x7fffffffu, max32 - 1, max32};
    for (U op : ops)
        for (U low = 0; low < 16; ++low)
            for (U upper : {0u, 0xa5a50010u, max32 & ~15u})
                for (U h : hits)
                    for (U value : masks) {
                        const U flags = low | upper;
                        check(cache_check::change(op, flags, h, value,
                                  __real_ja2_audio_cache_change(op, flags, h, value)),
                              "ABI Cache-Aenderung");
                    }

    constexpr U phases[] = {0, 1, 2, 3, 4, 5, 6, 7, max32};
    constexpr U limits[] = {0, 1, 2, static_cast<U>(hard - 1),
                            static_cast<U>(hard), static_cast<U>(hard + 1), max32};
    constexpr Z sizes[] = {0, 1, 2, 127, 128, hard - 2, hard - 1, hard, hard + 1,
                           Z(max32) - 1, max32, high, high + 1, high + hard,
                           high + max32, maxSize - 1, maxSize};
    for (U phase : phases)
        for (U limit : limits)
            for (Z requested : sizes)
                for (Z used : sizes)
                    check(cache_check::admit(phase, limit, requested, used,
                              __real_ja2_audio_cache_admit(phase, limit, requested, used)),
                          "ABI Cache-Aufnahme");

    constexpr U rules[] = {0, 1, 2, 3, 4, 5, max32};
    for (U op : rules)
        for (Z value : sizes)
            for (Z used : sizes)
                check(cache_check::rule(op, value, used,
                          __real_ja2_audio_cache_rule(op, value, used)),
                      "ABI Cache-Regel");
}

inline void cacheDispatch() {
    namespace d = cache_wrap_detail;
    using d::Mode;
    ScheduleFixture fixture;
    CacheLogScope logScope;
    std::string filename(fixture.name);
    ::memoryLimit = d::limit;
    d::observation.requested = 0;

    {
        std::string source(130, 'A');
        source[0] = '\\';
        source[62] = static_cast<char>(0xc1);
        source[63] = 'Z';
        source[64] = '\\';
        source[127] = 'B';
        source[128] = static_cast<char>(0xff);
        source[129] = '\\';
        d::Scope scope(Mode::key, &source);
        const auto nullKey = ::key(nullptr);
        const auto emptyKey = ::key("");
        check(nullKey.empty() && emptyKey.empty() && d::observation.calls == 0,
              "Leere Schluessel passieren die ABI nicht");
        const auto actual = ::key(source.c_str());
        std::string expected;
        for (std::size_t i = 0; i < source.size(); ++i)
            expected.push_back(static_cast<char>(d::replacement(i / 64, i % 64)));
        check(d::observation.calls == 3 && actual == expected,
              "Schluesselergebnis einschliesslich eingebetteter Null uebernommen");
    }
    {
        d::Scope scope(Mode::threshold);
        check(SoundSetCacheThreshhold(d::thresholdArg) && d::observation.calls == 1 &&
              ::threshold == d::thresholdReply, "Geaenderter Schwellwert uebernommen");
    }
    {
        d::Scope scope(Mode::reject);
        check(SoundLoadSample(filename.data()) == NO_SAMPLE && d::observation.calls == 1 &&
              ::lastError == "Decoded sample exceeds the configured cache memory limit" &&
              !::cachedBytes(), "Erzwungene Ablehnung vor der ersten Messung");
    }
    {
        d::Scope scope(Mode::evict);
        check(SoundLoadSample(filename.data()) == NO_SAMPLE && d::observation.calls == 3 &&
              ::lastError == "No evictable audio cache space" && !::cachedBytes(),
              "Erzwungene Verdraengung trotz leerem Cache");
    }
    {
        d::Scope scope(Mode::accept);
        check(SoundLoadSample(filename.data()) == 0 && d::observation.calls == 4 &&
              ::cache[0].flags == 1 && ::cache[0].hits == 0 && ::cache[0].pcm,
              "Alle vier Aufnahmephasen");
    }
    {
        d::Scope scope(Mode::setFlags);
        SoundSetSampleFlags(0, 8);
        check(d::observation.calls == 1 && ::cache[0].flags == 3 && ::cache[0].hits == 101,
              "Beide geaenderten Felder uebernommen");
    }
    {
        d::Scope scope(Mode::lock);
        check(SoundLockSample(filename.data()) == 0 && d::observation.calls == 1 &&
              ::cache[0].flags == 9 && ::cache[0].hits == 202,
              "Folgeaufruf auf geaenderten Feldern");
    }
}
}
