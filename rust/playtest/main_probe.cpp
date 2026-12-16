#include <array>
#include <cstdio>
#include <filesystem>

#ifdef JA2_PROBE_PLATFORM
#include "ja2_platform.h"

namespace {
struct Decision { uint8_t phase, value, failed; Ja2MainStep step; };
std::array<Decision, 8> decisions{};
unsigned count, boot, stop, surfaces, flush, vfs, allocator;
}

extern "C" decltype(ja2_platform_main) __real_ja2_platform_main;
extern "C" decltype(ja2_platform_step) __real_ja2_platform_step;

extern "C" Ja2MainStep __wrap_ja2_platform_main(uint8_t phase, uint8_t value, uint8_t failed) {
    const auto step = __real_ja2_platform_main(phase, value, failed);
    if (count < decisions.size()) decisions[count] = {phase, value, failed, step};
    ++count;
    return step;
}

extern "C" PlatformAction __wrap_ja2_platform_step(uint8_t previous, uint8_t answer) {
    const auto next = __real_ja2_platform_step(previous, answer);
    boot += previous == PlatformAction_Boot;
    stop += previous == PlatformAction_Stop;
    surfaces += previous == PlatformAction_StopSurfaces;
    flush += previous == PlatformAction_FlushLog;
    vfs += previous == PlatformAction_StopVfs;
    allocator += previous == PlatformAction_ClearAllocator;
    return next;
}
#endif

extern "C" int __real_main(int, char**);
extern "C" int __wrap_main(int argc, char** argv) {
    const auto original = std::filesystem::current_path();
    const int result = __real_main(argc, argv);
    if (std::filesystem::current_path() != original) return 121;
#ifdef JA2_PROBE_PLATFORM
    if (count > decisions.size()) return 122;
    for (unsigned i = 0; i < count; ++i) {
        const auto& d = decisions[i];
        std::printf("%u %u %u %u %u\n", unsigned(d.phase), unsigned(d.value), unsigned(d.failed),
                    unsigned(d.step.action), unsigned(d.step.failed));
    }
    std::printf("%u %u %u %u %u %u\n", boot, stop, surfaces, flush, vfs, allocator);
#endif
    return result;
}
