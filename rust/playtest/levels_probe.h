#pragma once
#include "loading_probe.h"
#include "Sound Control.h"
#include <array>

extern INT32 guiWorldCols, guiWorldRows;
extern UINT8 PositionSoundDir(INT32);
extern INT8 PositionSoundVolume(INT8, INT32);

#ifdef JA2_TEST_RUST_CALLS
unsigned long long soundLevelCalls(unsigned index);
#endif

namespace levels_probe {
using loading_probe::require;
inline constexpr unsigned side = 9;
inline constexpr unsigned count = side * side;
inline std::array<std::uint32_t, 6 + 5 * count> data{};
inline bool captured = false;

inline void capture() {
    require(!captured && guiWorldCols >= 9 && guiWorldCols <= 4096 && guiWorldRows >= 9 && guiWorldRows <= 4096);
    captured = true;
#ifdef JA2_TEST_RUST_CALLS
    unsigned long long before[8]{};
    for (unsigned i = 0; i < 8; ++i) before[i] = soundLevelCalls(i);
#endif
    data[0] = guiWorldCols;
    data[1] = guiWorldRows;
    data[2] = GetSpeechVolume();
    data[3] = GetSoundEffectsVolume();
    data[4] = CalculateSpeechVolume(83);
    data[5] = CalculateSoundEffectsVolume(83);
    for (unsigned i = 0; i < count; ++i) {
        const auto row = (i / side) * (data[1] - 1) / (side - 1);
        const auto col = (i % side) * (data[0] - 1) / (side - 1);
        const INT32 grid = static_cast<INT32>(row * data[0] + col);
        const unsigned at = 6 + i * 5;
        data[at] = grid;
        data[at + 1] = SoundDir(grid);
        data[at + 2] = PositionSoundDir(grid);
        data[at + 3] = SoundVolume(83, grid);
        data[at + 4] = PositionSoundVolume(83, grid);
    }
    require(GetSpeechVolume() == data[2] && GetSoundEffectsVolume() == data[3]);
#ifdef JA2_TEST_RUST_CALLS
    constexpr unsigned expected[8]{0, 0, 1, 1, count, count, count, count};
    for (unsigned i = 0; i < 8; ++i) require(soundLevelCalls(i) == before[i] + expected[i]);
#endif
}

inline void finish() {
    require(captured == (std::getenv("JA2_TEST_AUDIO_POINTS") != nullptr));
    if (!captured) return;
    auto* p = loading_probe::insert_packet(loading_probe::trace().size(), data.size() * 4 + 4);
    for (const auto value : data) loading_probe::put32(p, value);
    std::memcpy(p, "AUD1", 4);
}
}
