#pragma once
#include "position_verify.h"

extern "C" Ja2AudioSlots __real_ja2_audio_slots(UINT32, UINT32, UINT32);
extern "C" Ja2AudioEmitterStep __real_ja2_audio_emitter(UINT32, Ja2AudioEmitter, INT32);
namespace position_test {
std::array<unsigned,4> places{};
std::array<unsigned,6> sources{};
unsigned substitute = UINT32_MAX;
}

extern "C" Ja2AudioSlots __wrap_ja2_audio_slots(UINT32 op, UINT32 count, UINT32 occupied) {
    using namespace position_test;
    auto r = __real_ja2_audio_slots(op, count, occupied);
    if (op >= places.size() || count > 10 || !position_check::slots(op, count, occupied, r))
        throw std::runtime_error("Abweichende Platzwahl");
    ++places[op];
    if (substitute == op) {
        if (op == 0) r = {4, 3, 0};
        else if (op == 1) r.count = 2;
        else r.enabled ^= 1;
    }
    return r;
}

extern "C" Ja2AudioEmitterStep __wrap_ja2_audio_emitter(UINT32 op, Ja2AudioEmitter e, INT32 value) {
    using namespace position_test;
    auto r = __real_ja2_audio_emitter(op, e, value);
    if (op >= sources.size() || !position_check::emitter(op, e, value, r))
        throw std::runtime_error("Abweichende Tonquelle");
    ++sources[op];
    if (substitute == op + 4) {
        if (op == 0) r.value ^= 1;
        if (op == 1) r = {3, 117};
        if (op == 2) r = {4, 71};
        if (op == 3) r = {6, 4};
        if (op == 4) r = {0, 0};
        if (op == 5) r.value = 26;
    }
    return r;
}

namespace position_test {
template<class Query, class Check>
void prefix_properties(Query q, Check check) {
    using U = std::uint32_t;
    using I = std::int32_t;
    for (U n = 0; n <= 10; ++n) {
        const U mask = (U{1} << n) - U{1};
        for (U pattern = 0; pattern < 1024; ++pattern) {
            std::array<bool, 10> occupied{};
            for (U i = 0; i < n; ++i)
                occupied[i] = ((pattern >> i) & U{1}) != 0;

            const auto end = occupied.begin() + n;
            const auto zero = std::find(occupied.begin(), end, false);
            I index0 = -1;
            U count0 = n;
            if (zero != end) {
                index0 = static_cast<I>(zero - occupied.begin());
            } else if (n < 10) {
                index0 = static_cast<I>(n);
                ++count0;
            }

            const auto last = std::find(occupied.rbegin(), occupied.rend(), true);
            const U count1 = last == occupied.rend()
                ? n : static_cast<U>(occupied.rend() - last);

            const std::array<U, 2> inputs{
                pattern & mask, pattern | static_cast<U>(~U{1023})
            };
            for (U bits : inputs) {
                const auto a = q(U{0}, n, bits);
                check(a.index == index0, "Lueckenindex");
                check(a.count == count0, "Suchgrenze");
                const auto b = q(U{1}, n, bits);
                check(b.index == -1, "Index nach Zaehlung");
                check(b.count == count1, "Grenze nach Zaehlung");
            }
        }
    }
}

void abi() {
    prefix_properties(__real_ja2_audio_slots, check);
    for (UINT32 n : {0u, 1u, 10u, 11u, 31u, 32u, UINT32_MAX}) {
        for (auto op : {0u, 1u, 2u, 3u, 4u, UINT32_MAX}) {
            for (auto bits : {0u, 1u, 512u, 1023u, 1024u, UINT32_MAX})
                check(position_check::slots(op, n, bits, __real_ja2_audio_slots(op, n, bits)), "Platzgrenzen");
        }
    }
    for (unsigned config = 0; config < 64; ++config) {
        for (UINT32 id : {0u, 1u, 0x80000000u, UINT32_MAX - 1, UINT32_MAX}) {
            for (UINT32 track : {0u, 1u, 5000u, 5001u, 5002u, UINT32_MAX}) {
                const Ja2AudioEmitter e{id, track, 0x80000000u | (config & 3), UINT8(config & 4),
                    UINT8(config & 8), UINT8(config & 16), UINT8(config & 32)};
                for (auto op : {0u, 1u, 2u, 3u, 4u, 5u, 6u, UINT32_MAX}) {
                    for (int v : {INT32_MIN, -129, -128, -1, 0, 4, 5, 6, 9, 10, 11, 127, 128, 255, INT32_MAX}) {
                        const auto r = __real_ja2_audio_emitter(op, e, v);
                        check(position_check::emitter(op, e, v, r), "Quellenaktion");
                    }
                }
            }
        }
    }
}

void dispatch() {
    reset();
    auto& e = gPositionSndData[0];
    substitute = 0;
    check(GetFreePositionSnd() == 3 && guiNumPositionSnds == 4, "Uebernahme Reserve");
    substitute = 1;
    RecountPositionSnds();
    check(guiNumPositionSnds == 2, "Uebernahme Zaehlung");
    substitute = 2;
    SetPositionSndsActive();
    check(!gfPositionSoundsActive, "Uebernahme Ein");
    substitute = 3;
    SetPositionSndsInActive();
    check(gfPositionSoundsActive, "Uebernahme Aus");
    reset();
    substitute = 4;
    check(NewPositionSnd(9, 0, 0, 3, 82) == 0 && !e.fInActive, "Uebernahme Anlage");
    substitute = 6;
    SetPositionSndGridNo(0, 0);
    check(e.sGridNo == 71, "Uebernahme Kachel");
    substitute = UINT32_MAX;
    SetPositionSndsInActive();
    substitute = 7;
    SetPositionSndsActive();
    expect(0, 1, 41, 4);
    substitute = 8;
    SetPositionSndsVolumeAndPanning();
    check(log.size() == 1, "Uebernahme Aktualisierung");
    substitute = 9;
    SetPositionSndsVolumeAndPanning();
    expect(1, 3, 41, 26);
    expect(2, 4, 41, 160);
    substitute = 5;
    DeletePositionSnd(0);
    expect(3, 2, 117, 0);
    for (auto n : places) check(n > 0, "Fehlender Platzaufruf");
    for (auto n : sources) check(n > 0, "Fehlender Quellenaufruf");
}
}
