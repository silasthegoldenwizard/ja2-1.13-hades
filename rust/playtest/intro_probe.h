#pragma once
#include <cinttypes>
#include <cstddef>
#include <cstdint>
#include <cstdio>
#include "player_probe.h"

extern BOOLEAN gfDoneWithSplashScreen, gfIntroScreenEntry, gfIntroScreenExit;
extern int iPlayIntro;
extern INT8 gbIntroScreenMode;
extern UINT32 guiIntroExitScreen, iStringToUseLua;

extern "C" {
UINT32 __real__Z16InitScreenHandlev();
UINT32 __real__Z17IntroScreenHandlev();
BOOLEAN __real__Z8LuaIntrohjaj(UINT8, UINT32, INT8, UINT32);
}

namespace intro_probe {
struct Row {
    std::int64_t fields[13];
    std::uint32_t repeats = 0;
};

void playing(INT8 mode);
struct LuaArgs { UINT8 init; UINT32 current; INT8 type; UINT32 requested; };

inline constexpr std::size_t capacity = 256;
inline Row rows[capacity]{};
inline std::size_t used = 0;
inline std::size_t open_calls = 0;
inline bool overflow = false;

inline void capture(std::int64_t tag, std::int64_t rc,
                    LuaArgs args = {}) noexcept {
    // Ungerade Tags beginnen einen Aufruf, gerade beenden ihn.
    if (tag % 2 != 0) ++open_calls;
    else if (open_calls) --open_calls;
    else overflow = true;

    if (used == capacity) {
        overflow = true;
        return;
    }
    rows[used++] = {{tag, rc, args.init, args.current, args.type, args.requested,
                     gfDoneWithSplashScreen, gfIntroScreenEntry, gfIntroScreenExit,
                     iPlayIntro, gbIntroScreenMode, guiIntroExitScreen, iStringToUseLua}};
    // Aufeinanderfolgende unveränderte Wiedergabeschritte platzsparend zählen.
    if (tag != 4 || rc != INTRO_SCREEN || used < 4 || rows[used - 2].fields[0] != 3 ||
        gfIntroScreenExit || gfIntroScreenEntry) return;
    auto& last = rows[used - 3];
    if (last.fields[0] != 4 || last.fields[1] != INTRO_SCREEN) return;
    for (unsigned i = 2; i < 13; ++i) {
        if (rows[used - 2].fields[i] != last.fields[i] ||
            rows[used - 1].fields[i] != last.fields[i]) return;
    }
    if (last.repeats == UINT32_MAX) overflow = true;
    else ++last.repeats;
    used -= 2;
}

inline bool finish() {
    if (overflow || used == 0 || open_calls != 0) return false;
    std::FILE* out = std::fopen("intro.dat", "wx");
    if (!out) return false;

    bool ok = true;
    for (std::size_t i = 0; i < used && ok; ++i) {
        const char* separator = "";
        for (const auto value : rows[i].fields) {
            if (std::fprintf(out, "%s%" PRId64, separator, value) < 0) {
                ok = false;
                break;
            }
            separator = " ";
        }
        if (ok && std::fprintf(out, " %" PRIu32 "\n", rows[i].repeats) < 0) ok = false;
    }
    const bool closed = std::fclose(out) == 0;
    return ok && closed;
}
} // namespace intro_probe

// Wegen der Wrapper-Definitionen nur in einer Test-Übersetzungseinheit einbinden.
extern "C" UINT32 __wrap__Z16InitScreenHandlev() {
    intro_probe::capture(1, 0);
    const UINT32 rc = __real__Z16InitScreenHandlev();
    intro_probe::capture(2, rc);
    return rc;
}

extern "C" UINT32 __wrap__Z17IntroScreenHandlev() {
    const bool entry = gfIntroScreenEntry;
    intro_probe::capture(3, 0);
    const player_probe::Scope player;
    const UINT32 rc = __real__Z17IntroScreenHandlev();
    intro_probe::capture(4, rc);
    if (entry && iPlayIntro && rc == INTRO_SCREEN) intro_probe::playing(gbIntroScreenMode);
    return rc;
}

extern "C" BOOLEAN __wrap__Z8LuaIntrohjaj(UINT8 init, UINT32 current,
                                         INT8 type, UINT32 requested) {
    const intro_probe::LuaArgs args{init, current, type, requested};
    intro_probe::capture(5, 0, args);
    const BOOLEAN rc = __real__Z8LuaIntrohjaj(init, current, type, requested);
    intro_probe::capture(6, rc, args);
    return rc;
}
