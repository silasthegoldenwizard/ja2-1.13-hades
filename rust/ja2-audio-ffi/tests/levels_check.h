#pragma once
#include "levels_verify.h"

extern "C" Ja2AudioGain __real_ja2_audio_gain(UINT32, UINT32, UINT32);
extern "C" INT32 __real_ja2_audio_space(UINT32, Ja2AudioProjection, INT8);
namespace level_test {
enum class Hook { Pass, Change, Reject };
inline Hook hook = Hook::Pass;
inline std::array<unsigned,4> gains{}, positions{};
}

extern "C" Ja2AudioGain __wrap_ja2_audio_gain(UINT32 operation, UINT32 value, UINT32 level) {
    using namespace level_test;
    auto answer = __real_ja2_audio_gain(operation, value, level);
    if (operation >= 4 || !answer.ok || !level_check::gain(operation, value, level, answer))
        throw std::runtime_error("Pegel im Adapter");
    ++gains[operation];
    if (hook == Hook::Change) answer.value = 20 + operation;
    if (hook == Hook::Reject) answer = {0, 77};
    return answer;
}

extern "C" INT32 __wrap_ja2_audio_space(UINT32 operation, Ja2AudioProjection p, INT8 initial) {
    using namespace level_test;
    const auto value = __real_ja2_audio_space(operation, p, initial);
    if (operation >= 4 || value == INT32_MIN || !level_check::space(operation, p, initial, value))
        throw std::runtime_error("Position im Adapter");
    ++positions[operation];
    if (hook == Hook::Change) return operation < 2 ? 80 + INT32(operation) : -30 - INT32(operation);
    if (hook == Hook::Reject) return INT32_MIN;
    return value;
}

namespace level_test {
void abi() {
    constexpr UINT32 values[] = {0,1,25,63,64,126,127,128,255,256,65535,0x1000001,0x7fffffffu,0xffffff00u,UINT32_MAX};
    for (UINT32 operation : {0u, 1u, 2u, 3u, 4u, UINT32_MAX}) {
        for (auto value : values)
            for (auto level : values)
                check(level_check::gain(operation, value, level, __real_ja2_audio_gain(operation, value, level)),
                      "Pegel oder Status");
        for (int w : {-32768,-21846,-21845,-1,0,1,63,64,65,101,1279,21845,21846,32767}) {
            for (int h : {-21846,-21845,-1,0,64,99,128,719,21845,21846}) {
                for (int d : {-32768,-129,-65,-64,-1,0,1,64,65,128,129,32767}) {
                    for (int v : {-128,-99,-1,0,1,25,50,51,127}) {
                        const Ja2AudioProjection area{0,INT16(w),INT16(w/2-d),0,INT16(h),INT16(h/2+d)};
                        const auto answer = __real_ja2_audio_space(operation, area, INT8(v));
                        check(level_check::space(operation, area, INT8(v), answer), "Raum oder Status");
                    }
                }
            }
        }
    }
}

void dispatch() {
    viewport({-100,100,-30,30},0,0);
    hook = Hook::Change;
    SetSpeechVolume(127);
    SetSoundEffectsVolume(0);
    check(GetSpeechVolume() == 20 && GetSoundEffectsVolume() == 21, "Geaenderte Regler");
    check(CalculateSpeechVolume(127) == 22 && CalculateSoundEffectsVolume(127) == 23, "Geaenderte Pegel");
    check(SoundDir(cell) == 80 && PositionSoundDir(cell) == 81, "Geaendertes Panorama");
    check(SoundVolume(100,cell) == -32 && PositionSoundVolume(100,cell) == -33, "Geaenderter Abstand");
    check(SoundDir(-1) == 128 && PositionSoundVolume(10,-1) == 10, "Aussengrenze vor Adapter");
    for (unsigned i = 0; i < 4; ++i) check(gains[i] == 1 && positions[i] == 1, "Einmalige Uebernahme");

    hook = Hook::Reject;
    check(CalculateSpeechVolume(127) == 20 && CalculateSoundEffectsVolume(127) == 21, "Pegel bei Ablehnung");
    check(PositionSoundVolume(-76,cell) == -76 && converts == 5 && projects == 5, "Projektion wiederverwendet");
    check(gains[2] == 2 && gains[3] == 2 && positions[3] == 2, "Ablehnung belegt");

    hook = Hook::Change;
    const int original = std::fegetround();
    for (int mode : {FE_UPWARD, FE_DOWNWARD, FE_TOWARDZERO}) {
        check(!std::fesetround(mode), "Rundung einstellen");
        const auto speech = CalculateSpeechVolume(127);
        const auto effects = CalculateSoundEffectsVolume(127);
        const int sound = PositionSoundVolume(27, cell);
        check(!std::fesetround(original), "Rundung wiederherstellen");
        check(speech == 20 && effects == 21 && sound == 27, "Andere Rundungsart");
        check(gains[2] == 2 && gains[3] == 2 && positions[3] == 2, "Rundung vor Adapter");
    }
}
}
