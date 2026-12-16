#pragma once
#include "ja2_audio.h"
#include <cstdint>
#include <cstdio>
#include <cstring>

namespace catalog_check {
inline bool matches(std::uint32_t position, std::uint32_t probe, const Ja2AudioCatalogStep& step) {
    Ja2AudioCatalogStep ref{};
    if (position < 16) {
        constexpr unsigned tracks[] = {1, 0, 2, 3, 4, 5, 6, 7, 8, 11, 12, 12, 9, 10, 13, 14};
        constexpr unsigned lists[] = {0, 1, 2, 2, 2, 2, 3, 3, 3, 4, 0, 4, 7, 8, 9, 10};
        ref.action = position == 10 ? 1 : 2;
        ref.list = lists[position];
        ref.track = position == 11 && !probe ? 7 : tracks[position];
    } else if (position < 1116) {
        constexpr const char* names[] = {"Mainmenu", "Laptop", "Tactical", "Enemy", "Battle", "EnemyNight",
                                         "BattleNight", "Victory", "Death", "Creepy", "CreepyBattle"};
        ref.list = (position - 16) / 100;
        ref.action = 3;
        char text[sizeof ref.name]{};
        const int length = std::snprintf(text, sizeof text, "MUSIC\\%s_%02u", names[ref.list], (position - 16) % 100);
        if (length <= 0 || static_cast<unsigned>(length) >= sizeof text) return false;
        std::memcpy(ref.name, text, sizeof ref.name);
    }
    return step.action == ref.action && step.list == ref.list && step.track == ref.track &&
           std::memcmp(ref.name, step.name, sizeof ref.name) == 0;
}
}
