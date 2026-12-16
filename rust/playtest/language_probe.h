#pragma once
#include <language.hpp>
#include <cstdlib>

namespace lang_en { extern STR16 pMessageStrings[]; }
namespace lang_de { extern STR16 pMessageStrings[]; }
namespace lang_ru { extern STR16 pMessageStrings[]; }
namespace lang_nl { extern STR16 pMessageStrings[]; }
namespace lang_pl { extern STR16 pMessageStrings[]; }
namespace lang_fr { extern STR16 pMessageStrings[]; }
namespace lang_it { extern STR16 pMessageStrings[]; }
namespace lang_zh { extern STR16 pMessageStrings[]; }

static bool checkLanguageBinding;

extern "C" void __real__Z19BindLanguageStringsN4i18n4LangE(i18n::Lang);
extern "C" void __wrap__Z19BindLanguageStringsN4i18n4LangE(i18n::Lang language) {
    __real__Z19BindLanguageStringsN4i18n4LangE(language);
    if (!checkLanguageBinding) return;
    STR16* const expected[] = {
        lang_en::pMessageStrings, lang_de::pMessageStrings, lang_ru::pMessageStrings, lang_nl::pMessageStrings,
        lang_pl::pMessageStrings, lang_fr::pMessageStrings, lang_it::pMessageStrings, lang_zh::pMessageStrings,
    };
    const auto tag = static_cast<unsigned>(language);
    if (tag >= 8 || g_lang != language || pMessageStrings != expected[tag]) std::_Exit(121);
    const auto prefix = GetLanguagePrefix();
    if (!prefix) std::_Exit(122);
#ifndef P710_VFS_CPP_REFERENCE
    if (!writeRustCalls()) std::_Exit(123);
#endif
    if (std::printf("%u/%d/%s\n", tag, MAX_MESSAGES_ON_MAP_BOTTOM, prefix) < 0 ||
        std::fflush(stdout) != 0) std::_Exit(124);
    std::_Exit(0);
}
