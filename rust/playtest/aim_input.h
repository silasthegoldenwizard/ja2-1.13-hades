#pragma once
#include <cstdio>

namespace aim_input {
namespace detail {
inline std::FILE* file = nullptr;
inline unsigned lines = 0, handler = 0;
inline bool failed = false;

struct HandlerScope {
    unsigned previous;
    explicit HandlerScope(unsigned current) noexcept : previous(handler) {
        handler = current;
    }
    ~HandlerScope() noexcept { handler = previous; }
    HandlerScope(const HandlerScope&) = delete;
    HandlerScope& operator=(const HandlerScope&) = delete;
};
}

inline bool start() noexcept {
    using namespace detail;
    if (file) return false;
    file = std::fopen("aim-input.dat", "wx");
    lines = 0;
    failed = false;
    return file != nullptr;
}

inline bool finish() noexcept {
    using namespace detail;
    if (!file) return false;
    const bool ok = !failed && std::ferror(file) == 0;
    const int result = std::fclose(file);
    file = nullptr;
    return ok && result == 0;
}

inline void input(const InputAtom& key, unsigned loop) noexcept {
    using namespace detail;
    if (!file || failed || guiCurrentScreen != LAPTOP_SCREEN) return;
    unsigned phase;
    switch (key.usEvent) {
        case KEY_DOWN:   phase = 1; break;
        case KEY_UP:     phase = 2; break;
        case KEY_REPEAT: phase = 3; break;
        default: return;
    }
    // Nur exakt passende synthetische Navigationsbefehle abbilden.
    unsigned action;
    switch (key.usParam) {
        case 'd': action = 1; break;
        case 'a': action = 2; break;
        case 'e': action = 3; break;
        case 'q': action = 4; break;
        case 'm': action = 5; break;
        default: return;
    }
    if (lines >= 128u) { failed = true; return; }
    const unsigned flags = (fLoadPendingFlag ? 1u : 0u)
        | (fMaximizingProgram ? 2u : 0u) | (fMinizingProgram ? 4u : 0u)
        | (gfShowBookmarks ? 8u : 0u) | (fExitingLaptopFlag ? 16u : 0u)
        | (fNewMailFlag ? 32u : 0u);
    ++lines;
    const int written = std::fprintf(file, "%u %u %u %u %u %u %u %u\n",
        loop, phase, action, handler, static_cast<unsigned>(guiCurrentLaptopMode),
        static_cast<unsigned>(gbCurrentIndex),
        static_cast<unsigned>(gubVideoConferencingMode), flags);
    const int flushed = std::fflush(file);
    failed = written < 0 || flushed != 0 || std::ferror(file) != 0;
}
}

extern "C" {
void __real__Z9HandleAIMv();
void __real__Z13HandleAimSortv();
void __real__Z20HandleAimFacialIndexv();
void __real__Z16HandleAIMMembersv();

// Den vorherigen Handler auch beim Abwickeln einer Ausnahme wiederherstellen.
void __wrap__Z9HandleAIMv() {
    aim_input::detail::HandlerScope scope{1};
    __real__Z9HandleAIMv();
}
void __wrap__Z13HandleAimSortv() {
    aim_input::detail::HandlerScope scope{2};
    __real__Z13HandleAimSortv();
}
void __wrap__Z20HandleAimFacialIndexv() {
    aim_input::detail::HandlerScope scope{3};
    __real__Z20HandleAimFacialIndexv();
}
void __wrap__Z16HandleAIMMembersv() {
    aim_input::detail::HandlerScope scope{4};
    __real__Z16HandleAIMMembersv();
}
}
