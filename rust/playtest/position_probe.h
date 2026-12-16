#pragma once
#include "levels_probe.h"
#include "Overhead.h"
#include "Soldier Control.h"
#include "native_soundman.h"
#include <array>

extern BOOLEAN gfPositionSoundsActive;
extern UINT32 guiNumPositionSnds;
extern char szSoundEffects[MAX_SAMPLES][255];
#ifdef JA2_TEST_RUST_CALLS
unsigned long long soundSourceCalls(unsigned);
#endif

namespace position_probe {
using loading_probe::require;
inline thread_local bool active = false;
inline std::array<UINT32, 36> packet{};
inline unsigned written = 0;
inline constexpr UINT32 base = 0x80000010u;
inline void record(UINT32 kind, UINT32 id, UINT32 value) {
    require(written + 3 <= packet.size() && id >= base && id < base + 3);
    packet[written++] = kind;
    packet[written++] = id;
    packet[written++] = value;
}

inline bool stop(UINT32 id) {
    if (!active) return false;
    record(4, id, 0);
    return true;
}

inline void capture() {
    require(!written && !active && guiNumPositionSnds == 0 && gfPositionSoundsActive == TRUE);
    SOLDIERTYPE *hidden = nullptr, *visible = nullptr;
    for (auto& actor : Menptr) {
        if (actor.bVisible == -1) hidden = &actor;
        else visible = &actor;
        if (hidden && visible) break;
    }
    require(hidden && visible);
#ifdef JA2_TEST_RUST_CALLS
    unsigned long long before[10]{}, levels[8]{};
    for (unsigned i = 0; i < 10; ++i) before[i] = soundSourceCalls(i);
    for (unsigned i = 0; i < 8; ++i) levels[i] = soundLevelCalls(i);
#endif
    active = true;
    SetPositionSndsInActive();
    require(NewPositionSnd(0, POSITION_SOUND_FROM_SOLDIER, reinterpret_cast<PositionSoundData>(hidden),
                           QUEEN_AMBIENT_NOISE, 83) == 0);
    require(NewPositionSnd(-1, POSITION_SOUND_FROM_SOLDIER, reinterpret_cast<PositionSoundData>(visible),
                           QUEEN_AMBIENT_NOISE, 83) == 1);
    require(NewPositionSnd(-1, POSITION_SOUND_STATIONATY_OBJECT, 0, POWER_GEN_FAN_SOUND, 0) == 2);
    SetPositionSndsActive();
    SetPositionSndGridNo(0, -1);
    for (int i = 2; i >= 0; --i) DeletePositionSnd(i);
    require(written == packet.size() && guiNumPositionSnds == 1 && gfPositionSoundsActive == TRUE);
    // Auch nach der letzten Freigabe bleibt die Suchgrenze eins.
    guiNumPositionSnds = 0;
    active = false;
#ifdef JA2_TEST_RUST_CALLS
    constexpr unsigned delta[10]{3, 3, 1, 1, 3, 3, 1, 3, 3, 3};
    for (unsigned i = 0; i < 10; ++i) require(soundSourceCalls(i) == before[i] + delta[i]);
    for (unsigned i = 0; i < 8; ++i) require(soundLevelCalls(i) == levels[i] + (i == 3 ? 3 : 0));
#endif
}

inline void finish() {
    require(!active && (written != 0) == (std::getenv("JA2_TEST_AUDIO_SOURCES") != nullptr));
    if (!written) return;
    auto* p = loading_probe::insert_packet(loading_probe::trace().size(), packet.size() * 4 + 4);
    for (const auto value : packet) loading_probe::put32(p, value);
    std::memcpy(p, "SRC1", 4);
}
}

extern "C" {
UINT32 __real__Z9SoundPlayPcP10SOUNDPARMS(STR, SOUNDPARMS*);
BOOLEAN __real__Z14SoundSetVolumejj(UINT32, UINT32);
BOOLEAN __real__Z11SoundSetPanjj(UINT32, UINT32);

UINT32 __wrap__Z9SoundPlayPcP10SOUNDPARMS(STR file, SOUNDPARMS* p) {
    using namespace position_probe;
    if (!active) return __real__Z9SoundPlayPcP10SOUNDPARMS(file, p);
    require(p && file && p->uiSpeed == RATE_11025 && p->uiLoop == 0 && p->uiVolume == 0 &&
            p->uiPriority == GROUP_PLAYER && p->uiPan == MIDDLEPAN);
    const bool fan = written == 6;
    require(fan ? !std::strcmp(file, "Sounds\\POWERGENFAN.WAV") : file == szSoundEffects[QUEEN_AMBIENT_NOISE]);
    const auto id = base + written / 3;
    record(1, id, fan);
    return id;
}
BOOLEAN __wrap__Z14SoundSetVolumejj(UINT32 id, UINT32 volume) {
    if (!position_probe::active) return __real__Z14SoundSetVolumejj(id, volume);
    position_probe::record(2, id, volume);
    return TRUE;
}
BOOLEAN __wrap__Z11SoundSetPanjj(UINT32 id, UINT32 pan) {
    if (!position_probe::active) return __real__Z11SoundSetPanjj(id, pan);
    position_probe::record(3, id, pan);
    return TRUE;
}
}
