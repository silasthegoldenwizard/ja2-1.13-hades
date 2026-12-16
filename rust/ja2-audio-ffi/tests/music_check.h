#pragma once
#include "music_verify.h"

extern "C" Ja2AudioMusicStep __real_ja2_audio_music(Ja2AudioMusicState, UINT32, UINT32, UINT32);
namespace music_test {
enum class Hook { None, Value, Song, Open, Effect, Gain, Speed, Callback, End, Variant };
inline Hook hook = Hook::None;
inline unsigned altered = 0;
}

extern "C" Ja2AudioMusicStep __wrap_ja2_audio_music(Ja2AudioMusicState state, UINT32 event, UINT32 value, UINT32 context) {
    auto step = __real_ja2_audio_music(state, event, value, context);
    if (!music_check::matches(state, event, value, context, step))
        throw std::runtime_error("Musik-ABI im Adapter");
    if (hook == Hook::Value && event == 4) {
        step.state.volume = 43;
        step.argument = 89;
        step.result = 0;
    } else if (hook == Hook::Song && event == 7) {
        step.argument = MUSICLIST_LAPTOP;
    } else if (hook == Hook::Open && event == 1) {
        step.state.handle = 77;
        step.state.fade_in = 0;
        step.result = 0;
    } else if (hook == Hook::Effect && event == 10) {
        step.action = 7;
    } else if (hook == Hook::Gain && event == 11) {
        step.action = 8;
        step.argument = 0;
    } else if (hook == Hook::Speed && event == 16) {
        step.state.speed = -42;
    } else if (hook == Hook::Callback && event == 3) {
        step.state.ended = 0;
        step.state.handle = 91;
    } else if (hook == Hook::End && event == 13) {
        step.action = 9;
    } else if (hook == Hook::Variant && event == 17) {
        step.argument = MUSIC_MAIN_MENU;
    } else return step;
    ++altered;
    return step;
}

namespace music_test {
void musicAbi() {
    constexpr UINT32 numbers[] = {0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 49, 50, 51, 126, 127,
                                  128, 254, 255, 256, 0x7fffffffu, 0x80000000u, 0xfffffffeu, UINT32_MAX};
    const auto probe = [](Ja2AudioMusicState state, UINT32 event, UINT32 value, UINT32 context) {
        const auto step = __real_ja2_audio_music(state, event, value, context);
        check(music_check::matches(state, event, value, context, step), "Musikzustand oder Aktion");
    };
    for (unsigned f = 0; f < 256; ++f) {
        const auto bit = [f](unsigned i) { return static_cast<UINT8>((f >> i) & 1); };
        const auto m = static_cast<UINT8>(f);
        const Ja2AudioMusicState state{bit(0) ? NO_SAMPLE : f, f % 128, bit(1), bit(2), bit(3), bit(4),
            m, UINT8(f % 9), UINT8(f % 11), INT8(f % 3), INT8((f / 3) % 3), bit(5), INT8(f), bit(6)};
        for (unsigned event = 0; event <= 18; ++event)
            for (auto value : numbers)
                for (auto context : {0u, 1u, UINT32_MAX}) probe(state, event, value, context);
        auto edge = state;
        edge.victory = edge.death = 127;
        probe(edge, 9, 7, 1);
        probe(edge, 9, 8, 0);
        probe(edge, UINT32_MAX, f, 1);
        edge.volume = 128 + f;
        probe(edge, 11, f, 1);
    }
    for (unsigned flags = 0; flags < 128; ++flags) {
        const auto get = [flags](unsigned i) { return static_cast<UINT8>((flags >> i) & 1); };
        for (unsigned mode = 0; mode < 14; ++mode) {
            Ja2AudioMusicState state{14, 127, 1, get(0), get(1), get(2), UINT8(mode), 4, 6,
                                      INT8(get(3)), INT8(get(4)), get(5), -128, get(6)};
            for (unsigned event : {7, 10, 13, 14})
                for (unsigned context : {0, 1}) probe(state, event, 0, context);
        }
    }
}

void musicDispatch() {
    setup();
    auto active = initial();
    active.handle = 14;
    active.playing = active.fadeIn = 1;
    active.mode = MUSIC_MAIN_MENU;
    seed(active);
    hook = Hook::Value;
    check(!MusicSetVolume(17) && MusicGetVolume() == 43 && actual == 89, "Wert, Zustand und Rueckgabe");
    hook = Hook::Song;
    check(StartMusicBasedOnMode() && lastList == MUSICLIST_LAPTOP, "Andere Liste");
    hook = Hook::Open;
    check(!MusicPlay(MUSICLIST_MAIN_MENU, 0) && GetMusicHandle() == 77 && !read().fadeIn, "Geaenderter Start");
    seed(active);
    actual = 20;
    hook = Hook::Effect;
    check(MusicPoll(FALSE) && actual == 19, "Ausblenden statt Einblenden");
    active.suppress = 1;
    seed(active);
    hook = Hook::Gain;
    check(MusicPoll(TRUE) && actual == 0 && stops == 3, "Stopp statt Zunahme");
    hook = Hook::Speed;
    SetMusicFadeSpeed(99);
    check(read().speed == -42, "Geaenderte Schrittweite");
    hook = Hook::Callback;
    MusicStopCallback(nullptr);
    check(!read().ended && GetMusicHandle() == 91, "Verarbeiteter Rueckruf");
    hook = Hook::End;
    check(MusicPoll(TRUE) && unloads == 1, "Entladen aus Entscheidung");
    seed(initial());
    hook = Hook::Variant;
    UseCreatureMusic(1);
    check(GetMusicMode() == MUSIC_MAIN_MENU && lastList == MUSICLIST_MAIN_MENU, "Erzwungener Modus");
    hook = Hook::None;
    check(altered == 9, "Alle Eingriffe wirksam");
}
}
