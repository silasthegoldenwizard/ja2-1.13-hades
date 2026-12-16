#pragma once
#include "catalog_verify.h"

extern "C" Ja2AudioCatalogStep __real_ja2_audio_catalog(UINT32, UINT32);

namespace catalog_test {
enum class Override { Normal, Stop, Redirect, Probe, Numbered };
inline Override change = Override::Normal;
inline unsigned altered = 0;
}

extern "C" Ja2AudioCatalogStep __wrap_ja2_audio_catalog(UINT32 index, UINT32 hit) {
    using namespace catalog_test;
    auto step = __real_ja2_audio_catalog(index, hit);
    if (!catalog_check::matches(index, hit, step) || hit > 1 || (hit && index != 11))
        throw std::runtime_error("Titelsuche");
    if (change == Override::Stop && index == 4) {
        step.action = 0;
    } else if (change == Override::Redirect && index == 0) {
        step.track = 8;
        step.list = 7;
    } else if (change == Override::Probe && index == 10) {
        step.action = 2;
        step.list = 6;
    } else if (change == Override::Numbered && index == 16) {
        std::strcpy(reinterpret_cast<char*>(step.name), "Numbered");
        step.list = 10;
    } else return step;
    ++catalog_test::altered;
    return step;
}

namespace catalog_test {
void abi() {
    for (auto hit : {0u, 1u, 2u, 255u, UINT32_MAX}) {
        for (UINT32 i = 0; i <= 1117; ++i) {
            const auto step = __real_ja2_audio_catalog(i, hit);
            check(catalog_check::matches(i, hit, step), "Titelauswahl oder Name");
        }
        for (UINT32 i : {65535u, 0x7fffffffu, 0x80000000u, UINT32_MAX})
            check(catalog_check::matches(i, hit, __real_ja2_audio_catalog(i, hit)), "Ungueltige Position");
    }
}

void dispatch() {
    change = Override::Stop;
    start(Profile::Full);
    check(stems.size() == 4 && MusicLists[2].size() == 2, "Verkuerzte Suche");
    clear();
    change = Override::Redirect;
    start(Profile::Full);
    check(stems.size() == 1116 && stems[0] == "MUSIC\\tensor C" &&
          !std::strcmp(MusicLists[7].at(0), mark(0).data()) && MusicLists[0].size() == 100, "Andere Vorgabe");
    clear();
    change = Override::Probe;
    start(Profile::Full);
    check(stems.size() == 1116 && stems[11] == "MUSIC\\tensor B" &&
          !std::strcmp(MusicLists[6].at(0), mark(10).data()), "Suche ohne Vorpruefung");
    clear();
    change = Override::Numbered;
    start(Profile::Full);
    check(stems.size() == 1116 && stems[16] == "Numbered" &&
          !std::strcmp(MusicLists[10].at(1), mark(16).data()), "Anderer Mod-Dateiname");
    clear();
    check(altered == 4, "Alle Eingriffe wirksam");
    change = Override::Normal;
}
}
