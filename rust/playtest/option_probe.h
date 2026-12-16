#pragma once
#include "ja2_ini.h"
#include <cinttypes>
#include <string_view>

namespace option_probe {
unsigned mutation, used, mode, target, scale;
int64_t rawMode, rawScale;
unsigned rawTarget;
struct Arg { unsigned roots, action; size_t key, value; };
std::array<Arg, 7> commands;
unsigned count;

void report() {
    std::printf("%u %" PRId64 " %u %u %u %" PRId64 " %u %u", used, rawMode, mode,
                rawTarget, target, rawScale, scale, count);
    for (unsigned i=0; i<count; ++i) {
        const auto& c=commands[i];
        std::printf(" %u %u %zu %zu",c.roots,c.action,c.key,c.value);
    }
    std::putchar('\n');
}
}

extern "C" decltype(ja2_ini_command) __real_ja2_ini_command;
extern "C" decltype(ja2_ini_window_mode) __real_ja2_ini_window_mode;
extern "C" decltype(ja2_ini_display_target) __real_ja2_ini_display_target;
extern "C" decltype(ja2_ini_ui_scale) __real_ja2_ini_ui_scale;
extern "C" Ja2IniCommand __wrap_ja2_ini_command(const uint8_t* arg, size_t length, uint32_t roots) {
    using namespace option_probe;
    const auto c=__real_ja2_ini_command(arg,length,roots);
    if (used || count>=commands.size() || c.duplicate) std::_Exit(125);
    commands[count++]={roots,c.action,c.key,c.value};
    return c;
}
extern "C" uint32_t __wrap_ja2_ini_window_mode(int64_t requested) {
    using namespace option_probe;
    if (used++!=0) std::_Exit(125);
    rawMode=requested;
    mode=__real_ja2_ini_window_mode(requested);
    return mutation==1 ? 2 : mode;
}
extern "C" uint32_t __wrap_ja2_ini_display_target(const uint8_t* data, size_t length) {
    using namespace option_probe;
    if (used++!=1 || !data) std::_Exit(125);
    const std::string_view text(reinterpret_cast<const char*>(data),length);
    rawTarget=text=="upper"?2:text=="primary"?1:text=="lower"?3:4;
    target=__real_ja2_ini_display_target(data,length);
    return mutation==2 ? 2 : target;
}
extern "C" uint32_t __wrap_ja2_ini_ui_scale(int64_t value) {
    using namespace option_probe;
    if (used++!=2) std::_Exit(125);
    rawScale=value;
    scale=__real_ja2_ini_ui_scale(value);
    return mutation==3 ? 3 : scale;
}
