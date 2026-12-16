#pragma once
#include "voice_verify.h"

extern "C" Ja2AudioControl __real_ja2_audio_control(UINT32, UINT32, UINT32, UINT32, UINT32);
extern "C" Ja2AudioSelection __real_ja2_audio_select(UINT32, Ja2AudioFlags);
extern "C" UINT32 __real_ja2_audio_history(Ja2AudioHistory*, UINT32, UINT32, UINT32);

namespace mixer_tests {
namespace voice_probe {
enum class Hook { None, Control, Select, Lookup, Save, Reuse };
inline Hook hook = Hook::None;
inline unsigned calls = 0;
}
}

extern "C" Ja2AudioControl __wrap_ja2_audio_control(UINT32 op, UINT32 flags, UINT32 volume, UINT32 pan, UINT32 value) {
    using namespace mixer_tests::voice_probe;
    auto r = __real_ja2_audio_control(op, flags, volume, pan, value);
    if (!voice_check::control(op, flags, volume, pan, value, r)) throw std::runtime_error("Stimmensteuerung");
    if (hook == Hook::Control) {
        ++calls;
        if (op < 2) r.result = 0;
        if (op == 2) r.volume = 56;
        if (op == 3) r.pan = 76;
        if (op == 4) r.result = 82;
        if (op == 5) r.result = 101;
    }
    return r;
}

extern "C" Ja2AudioSelection __wrap_ja2_audio_select(UINT32 op, Ja2AudioFlags flags) {
    using namespace mixer_tests::voice_probe;
    auto r = __real_ja2_audio_select(op, flags);
    if (!voice_check::selected(op, flags, r)) throw std::runtime_error("Stimmenauswahl");
    if (hook == Hook::Select) {
        ++calls;
        if (op == 3) r.count = 55;
        else r = {UINT64_C(1) << 63, UINT64_C(1), 2, 0};
    }
    return r;
}

extern "C" UINT32 __wrap_ja2_audio_history(Ja2AudioHistory* state, UINT32 op, UINT32 id, UINT32 outcome) {
    using namespace mixer_tests::voice_probe;
    const voice_check::History proof(*state, op, id, outcome);
    auto result = __real_ja2_audio_history(state, op, id, outcome);
    if (!proof.matches(*state, result)) throw std::runtime_error("Streamhistorie");
    if (hook == Hook::Lookup && op == 0) {
        ++calls;
        return 4;
    }
    if (hook == Hook::Save && op == 2) {
        ++calls;
        mixer_tests::check(result < 256 && state->ids[result] == id && outcome == 3, "Abgelegter Stopp");
        state->results[result] = 2;
    }
    if (hook == Hook::Reuse && op == 1) {
        ++calls;
        state->ids[0] = id;
        state->results[0] = 3;
    }
    return result;
}

namespace mixer_tests {
void voiceAbi() {
    constexpr UINT32 values[] = {0, 1, 2, 3, 4, 5, 6, 9, 126, 127, 128, 254, 255, 256,
                                 0x7fffffffu, 0x80000000u, UINT32_MAX-1, UINT32_MAX};
    for (UINT32 op : values)
        for (UINT32 flags : {0u, 1u, 2u, 3u, 7u, 0xffffffffu})
            for (UINT32 level : values)
                for (UINT32 value : values) {
                    const auto r = __real_ja2_audio_control(op, flags, level, ~level, value);
                    check(voice_check::control(op, flags, level, ~level, value, r), "Steuerungs-ABI");
                }
    for (UINT32 op : values) {
        for (unsigned i = 0; i < 256; ++i) {
            Ja2AudioFlags flags{};
            flags.slots[i % 128] = static_cast<UINT8>(i < 128 ? 7 : 1);
            check(voice_check::selected(op, flags, __real_ja2_audio_select(op, flags)), "Einzelne Stimme");
            for (unsigned j = 0; j < 128; ++j) flags.slots[j] = static_cast<UINT8>(i + j);
            check(voice_check::selected(op, flags, __real_ja2_audio_select(op, flags)), "Gemischte Stimmen");
        }
    }
    check(__real_ja2_audio_history(nullptr, 2, 0, 4) == UINT32_MAX, "Nullhistorie");
    Ja2AudioHistory state{};
    for (unsigned i = 0; i < 256; ++i) {
        state.ids[i] = i % 9;
        state.results[i] = 2 + i % 3;
    }
    state.next = UINT32_MAX - 100;
    for (unsigned rep = 0; rep < 4; ++rep)
        for (UINT32 op : {0u, 1u, 2u, 3u, 0xffffffffu})
            for (UINT32 id : values)
                for (UINT32 outcome : values) {
                    const voice_check::History proof(state, op, id, outcome);
                    const auto got = __real_ja2_audio_history(&state, op, id, outcome);
                    check(proof.matches(state, got), "Historien-ABI einschliesslich aller Slots");
                }
}

void voiceDispatch() {
    using H = voice_probe::Hook;
    using O = NativeSoundStreamOutcome;
    auto& hook = voice_probe::hook;
    auto& n = voice_probe::calls;
    ScheduleFixture files;
    const auto id = start(std::make_shared<PCM>(), NO_SAMPLE, nullptr);
    auto* v = find(id);
    check(v != nullptr, "Stimme gestartet");
    hook = H::Control;
    check(!SoundIsPlaying(id), "Abweichende Wiedergabe");
    check(!SoundStop(id) && find(id) == v, "Abweichender Stopp");
    check(SoundSetVolume(id, 17) && v->volume255 == 56, "Andere Lautstaerke");
    check(SoundSetPan(id, 17) && v->pan == 76, "Anderes Panorama");
    check(SoundGetVolume(id) == 82, "Andere Ausgabe");
    SoundSetDefaultVolume(33);
    check(SoundGetDefaultVolume() == 101 && n == 6, "Anderer Standard");
    hook = H::None;
    SoundStopAll();

    n = 0;
    for (unsigned mode : {0u, 1u, 2u}) {
        for (auto index : {1u, 63u, 64u, 127u}) {
            voices[index].pcm = std::make_shared<PCM>();
            voices[index].id = 100 + index;
        }
        hook = H::Select;
        check(NativeSoundActiveVoices() == 55, "Anzahl aus Rust");
        if (mode == 0) SoundStopAll();
        if (mode == 1) SoundServiceStreams();
        if (mode == 2) SoundStopAllRandom();
        check(voices[1].pcm && !voices[63].pcm && !voices[64].pcm && voices[127].pcm,
              "Slotmaske aus Rust");
        hook = H::None;
        SoundStopAll();
    }
    check(n == 6, "Aufrufzahl Auswahl");

    n = 0;
    hook = H::Save;
    const auto stream = start({}, NO_SAMPLE, nullptr, false, std::make_shared<Streaming>());
    check(SoundStop(stream) && n == 1 && NativeSoundGetStreamOutcome(stream) == O::Finished,
          "Geaendertes gespeichertes Ergebnis");
    hook = H::Lookup;
    check(NativeSoundGetStreamOutcome(stream) == O::Failed && n == 2, "Geaenderte Abfrage");
    hook = H::Reuse;
    nextID = stream;
    check(start(std::make_shared<PCM>(), NO_SAMPLE, nullptr) == stream && n == 3,
          "Wiedervergabe erreicht");
    hook = H::None;
    check(NativeSoundGetStreamOutcome(stream) == O::Unknown, "Aktive PCM hat Vorrang");
    check(SoundStop(stream) && NativeSoundGetStreamOutcome(stream) == O::Stopped,
          "Neue Historie nach PCM-Ende");
}
}
