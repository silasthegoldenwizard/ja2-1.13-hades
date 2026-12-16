#pragma once

#include <array>
#include <cstddef>
#include <cstdint>
#include <cstring>
#include <exception>
#include <utility>
#include <vector>
#include "soundman.h"

#include "smk_lifetime.h"
#include "decoded_probe.h"

namespace smk_probe {
using Byte = std::uint8_t;
using U32 = std::uint32_t;
using Bytes = std::vector<Byte>;
using loading_probe::require;

constexpr std::size_t cap = 16u * 1024u * 1024u;
constexpr std::size_t prefix = 11, wav_header = 44, record = 6;

inline void limit(std::size_t used, std::size_t extra) {
    require(used <= cap && extra <= cap - used);
}
inline void le(Byte* p, U32 x, unsigned width = 4) {
    for (unsigned i = 0; i < width; ++i, x >>= 8) p[i] = Byte(x);
}

enum Phase { Info, EnableAudio, First, Frames, NeedVideo, Video };
struct State {
    Phase phase = Info;
    smk_t* decoder = nullptr;
    unsigned char mask = 0;
    std::array<unsigned char, 7> channels{}, bits{};
    std::array<unsigned long, 7> rate{};
    std::array<Bytes, 7> pcm;
    unsigned track = 0, play = 0, plays = 0;
    U32 frames = 0, gets = 0;
    std::size_t pending = 0, budget = prefix;
    Bytes packet;

    void skip_inactive() {
        while (track < 7 && !(mask & (1u << track))) ++track;
    }
    void skip_empty() {
        while (play < 7 && pcm[play].empty()) ++play;
    }
};

inline thread_local State* active = nullptr;
inline thread_local std::vector<Bytes> packets;
inline thread_local std::size_t queued = 0;

struct Scope {
    State s;
    State* previous;
    bool enabled;
    int exceptions = std::uncaught_exceptions();

    explicit Scope(bool on) : previous(active), enabled(on) {
        if (on) {
            require(!previous);
            require(loading_probe::main_thread());
            limit(queued, prefix);
            s.packet.resize(prefix);
        }
        active = on ? &s : nullptr;
    }
    Scope(const Scope&) = delete;
    Scope& operator=(const Scope&) = delete;

    ~Scope() noexcept(false) {
        active = previous;
        if (!enabled || std::uncaught_exceptions() > exceptions) return;
        s.skip_empty();
        require(s.phase == Video && s.play == 7 && s.packet.size() == s.budget);
        auto* p = s.packet.data();
        p[0] = 6; p[1] = s.mask; p[10] = Byte(s.plays);
        le(p + 2, s.frames); le(p + 6, s.gets);
        limit(queued, s.budget);
        packets.emplace_back(std::move(s.packet));
        queued += s.budget;
    }
};

inline void finish() {
    require(loading_probe::main_thread() && active == nullptr);
    limit(0, queued);
    for (const auto& p : packets) {
        auto* dst = loading_probe::insert_packet(loading_probe::trace().size(), p.size());
        require(dst != nullptr);
        std::memcpy(dst, p.data(), p.size());
    }
    packets.clear();
    queued = 0;
    decoded_probe::finish();
}

inline char step(smk_t* d, bool first, char (*real)(smk_t*)) {
    auto* s = active;
    if (s && s->phase != Video) {
        require(d == s->decoder && (first ? s->phase == First :
                s->phase == Frames && s->track == 7 && s->pending == 0));
    }
    const char status = real(d);
    if (!s || s->phase == Video) smk_lifetime::frame(d, first, status);
    if (!s) return status;
    require(status != static_cast<char>(-1));
    if (s->phase != Video) {
        s->phase = status == 0 ? NeedVideo : Frames;
        if (status != 0) {
            require(s->frames != UINT32_MAX);
            ++s->frames;
            s->track = 0;
            s->skip_inactive();
        }
    }
    return status;
}

inline void check_wav(const State& s, unsigned t, const void* wav, UINT32 size) {
    const auto& pcm = s.pcm[t];
    require(wav != nullptr && size == wav_header + pcm.size());
    const U32 align = s.channels[t] * (s.bits[t] / 8u);
    const auto rate = s.rate[t];
    require(rate <= UINT32_MAX && rate * align <= UINT32_MAX);
    std::array<Byte, wav_header> h{};
    std::memcpy(h.data(), "RIFF", 4);
    le(h.data() + 4, size - 8);
    std::memcpy(h.data() + 8, "WAVEfmt ", 8);
    le(h.data() + 16, 16);
    le(h.data() + 20, 1, 2); le(h.data() + 22, s.channels[t], 2);
    le(h.data() + 24, U32(rate)); le(h.data() + 28, U32(rate * align));
    le(h.data() + 32, align, 2); le(h.data() + 34, s.bits[t], 2);
    std::memcpy(h.data() + 36, "data", 4);
    le(h.data() + 40, U32(pcm.size()));
    require(std::memcmp(wav, h.data(), h.size()) == 0);
    require(std::memcmp(static_cast<const Byte*>(wav) + h.size(),
                        pcm.data(), pcm.size()) == 0);
}
} // namespace smk_probe

#define SMK_PROBE_WRAP(ret, name, args) \
    extern "C" ret __real_##name args; \
    extern "C" ret __wrap_##name args

SMK_PROBE_WRAP(char, smk_info_audio,
               (smk_t* d, unsigned char* m, unsigned char* c,
                unsigned char* b, unsigned long* r)) {
    using namespace smk_probe;
    auto* s = active;
    if (s) require(s->phase == Info && d && m && c && b && r);
    const char rc = __real_smk_info_audio(d, m, c, b, r);
    if (!s) return rc;
    require(static_cast<signed char>(rc) >= 0);
    require((*m & 128u) == 0);
    s->decoder = d;
    s->mask = *m;
    if (s->mask) {
        for (unsigned t = 0; t < 7; ++t) {
            if (!(s->mask & (1u << t))) continue;
            s->channels[t] = c[t]; s->bits[t] = b[t]; s->rate[t] = r[t];
        }
    }
    s->phase = s->mask ? EnableAudio : NeedVideo;
    return rc;
}

SMK_PROBE_WRAP(char, smk_enable_all, (smk_t* d, unsigned char m)) {
    using namespace smk_probe;
    auto* s = active;
    if (s)
        require(d == s->decoder && ((s->phase == EnableAudio && m == s->mask) ||
                                    (s->phase == NeedVideo && m == 128)));
    const char rc = __real_smk_enable_all(d, m);
    if (s) {
        require(static_cast<signed char>(rc) >= 0);
        s->phase = m == 128 ? Video : First;
    }
    return rc;
}

SMK_PROBE_WRAP(char, smk_first, (smk_t* d)) {
    return smk_probe::step(d, true, __real_smk_first);
}
SMK_PROBE_WRAP(char, smk_next, (smk_t* d)) {
    return smk_probe::step(d, false, __real_smk_next);
}

SMK_PROBE_WRAP(unsigned long, smk_get_audio_size, (smk_t* d, unsigned char t)) {
    using namespace smk_probe;
    auto* s = active;
    if (!s) return __real_smk_get_audio_size(d, t);
    require(d == s->decoder && s->phase == Frames &&
            t < 7 && t == s->track && s->pending == 0);
    const auto n = __real_smk_get_audio_size(d, t);
    if (n) {
        limit(queued, s->budget);
        limit(queued + s->budget, n);
        const auto overhead = s->pcm[t].empty() ? record + wav_header : 0;
        limit(queued + s->budget + n, overhead);
        s->budget += n + overhead;
        s->pending = n;
    } else {
        ++s->track;
        s->skip_inactive();
    }
    return n;
}

SMK_PROBE_WRAP(const unsigned char*, smk_get_audio, (smk_t* d, unsigned char t)) {
    using namespace smk_probe;
    auto* s = active;
    if (!s) return __real_smk_get_audio(d, t);
    require(d == s->decoder && s->phase == Frames &&
            t < 7 && t == s->track && s->pending != 0 && s->gets != UINT32_MAX);
    const auto* p = __real_smk_get_audio(d, t);
    require(p != nullptr);
    s->pcm[t].insert(s->pcm[t].end(), p, p + s->pending);
    ++s->gets;
    s->pending = 0;
    ++s->track;
    s->skip_inactive();
    return p;
}

SMK_PROBE_WRAP(UINT32, _Z19SoundPlayFromBufferPKcPKvjP10SOUNDPARMS,
               (const char* name, const void* wav, UINT32 size, SOUNDPARMS* params)) {
    using namespace smk_probe;
    auto* s = active;
    if (!s) return __real__Z19SoundPlayFromBufferPKcPKvjP10SOUNDPARMS(name, wav, size, params);
    require(s->phase == Video);
    s->skip_empty();
    require(s->play < 7 && params != nullptr);
    SOUNDPARMS expected;
    std::memset(&expected, 0xff, sizeof expected);
    expected.uiLoop = 1;
    require(std::memcmp(params, &expected, sizeof expected) == 0);
    const auto t = s->play;
    check_wav(*s, t, wav, size);
    const auto at = s->packet.size();
    s->packet.resize(at + record + size);
    auto* out = s->packet.data() + at;
    out[0] = Byte(t);
    le(out + 2, size);
    std::memcpy(out + record, wav, size);
    Bytes{}.swap(s->pcm[t]);
    ++s->play;
    ++s->plays;
    decoded_probe::Scope decoded(wav, size, static_cast<unsigned>(packets.size()), t);
    const UINT32 id =
        __real__Z19SoundPlayFromBufferPKcPKvjP10SOUNDPARMS(name, wav, size, params);
    decoded.done(id != 0xffffffffu);
    smk_lifetime::sound(id);
    s->packet[at + 1] = Byte(id != 0xffffffffu);
    return id;
}

#undef SMK_PROBE_WRAP
