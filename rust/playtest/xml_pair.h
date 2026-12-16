#pragma once

#include "xml_pair_consumers.h"

#include <algorithm>
#include <cstdint>
#include <fstream>
#include <iterator>

namespace pair_tables {
template<size_t N>
void seed(CHAR16 (&text)[N], unsigned value)
{
    std::fill_n(text, N - 1, static_cast<CHAR16>(value));
    text[N - 1] = 0;
}

void initialize()
{
    static_assert(std::size(EmailMercAvailableText) == 255 && std::size(EmailMercLevelUpText) == 255);
    static_assert(std::size(MineralsName) == 255 && MAIL_STRING_SIZE == 640 && EMAIL_SUBJECT_LENGTH == 128);
    static_assert(sizeof(CHAR16) == 4 && sizeof(UINT8) == 1 && sizeof(UINT16) == 2 && sizeof(UINT32) == 4);
    initializeConsumers();
    for (unsigned i = 0; i < 255; ++i) {
        auto& available = EmailMercAvailableText[i];
        auto& level = EmailMercLevelUpText[i];
        auto& mineral = MineralsName[i];
        available.uiIndex = static_cast<UINT8>(0x91 + i);
        level.uiIndex = static_cast<UINT8>(0xc3 + i);
        mineral.uiIndex = 0x91500000u + i;
        mineral.Type = static_cast<UINT16>(0x2100 + i);
        seed(available.szSubject, 0x6000 + i);
        seed(available.szMessage, 0x6100 + i);
        seed(level.szSubject, 0x6200 + i);
        seed(level.szMessage, 0x6300 + i);
        seed(mineral.sType, 0x6400 + i);
        seed(mineral.sMinerals, 0x6500 + i);
    }
}

void read(bool overlay, std::ostream& out)
{
    char available[] = "TableData\\Email\\EmailMercAvailable.xml";
    char level[] = "TableData\\Email\\EmailMercLevelUp.xml";
    char mineral[] = "TableData\\Map\\Minerals.xml";
    char availableTr[] = "TableData\\Email\\German.EmailMercAvailable.xml";
    char levelTr[] = "TableData\\Email\\German.EmailMercLevelUp.xml";
    char mineralTr[] = "TableData\\Map\\German.Minerals.xml";
    if (overlay) {
        MineralsName[7].Type = 0x7f35;
        MineralsName[254].Type = 0x539d;
    }
    const BOOLEAN localized = overlay ? TRUE : FALSE;
    if (!ReadInEmailMercAvailable(overlay ? availableTr : available, localized) ||
        !ReadInEmailMercLevelUp(overlay ? levelTr : level, localized) ||
        !ReadInMinerals(overlay ? mineralTr : mineral, localized))
        throw std::runtime_error("XML pair loader failed");

    const auto write = [&out](const auto& data) {
        out.write(reinterpret_cast<const char*>(&data), sizeof(data));
    };
    for (unsigned i = 0; i < 255; ++i) {
        const auto writeMail = [&write](const auto& row) {
            write(row.uiIndex);
            write(row.szSubject);
            write(row.szMessage);
        };
        writeMail(EmailMercAvailableText[i]);
        writeMail(EmailMercLevelUpText[i]);
        write(MineralsName[i].uiIndex);
        write(MineralsName[i].Type);
        write(MineralsName[i].sType);
        write(MineralsName[i].sMinerals);
    }
    verifyConsumers(overlay);
}
}
