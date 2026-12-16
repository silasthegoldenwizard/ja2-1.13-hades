#pragma once
#include <string_view>

namespace option_calls {
inline bool command(const uint8_t* arg, size_t length, uint32_t roots, Ja2IniCommand result) {
    if (!arg || result.duplicate || result.key || result.value) return false;
    const std::string_view text(reinterpret_cast<const char*>(arg),length);
    switch (result.action) {
    case JA2_CMD_PROFILE: return roots==0 && text=="--profile";
    case JA2_CMD_SETTINGS: return roots==1 && text=="--settings";
    case JA2_CMD_TEMP: return roots==5 && text=="--temp";
    case JA2_CMD_ASSETS: return roots==7 && text=="--assets";
    case JA2_CMD_NO_SOUND: return roots==7 && text=="/NOSOUND";
    case JA2_CMD_WINDOW: return roots==7 && text=="/WINDOW";
    default: return false;
    }
}
}
