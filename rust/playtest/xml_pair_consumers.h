#pragma once

#include "Text.h"
#include "language.hpp"
#include "laptop.h"
#include "email.h"
#include "Map Screen Interface Map.h"
#include "Strategic Mines.h"
#include "strategic.h"
#include "PopUpBox.h"
#include <cwchar>
#include <stdexcept>
#include <string>

extern INT8 bCurrentTownMineSectorX, bCurrentTownMineSectorY, bCurrentTownMineSectorZ;
void AddTextToMineBox();

namespace pair_consumers {
constexpr UINT8 slot = 7;
constexpr UINT8 kinds[] = {TYPE_EMAIL_AIM_AVAILABLE, TYPE_EMAIL_MERC_LEVEL_UP};
std::wstring subjects[4], title, ore;
unsigned stage, monoCalls, columnCalls, mineralLabels, minerals;
unsigned checkedSubjects, checkedHeadings, checkedColumns, checkedEmpty;

void check(bool ok, const char* message)
{
    if (!ok) throw std::runtime_error(message);
}

std::wstring field(const CHAR16* data, std::size_t capacity)
{
    const auto* end = data ? std::wmemchr(data, 0, capacity) : nullptr;
    check(end && end != data, "Invalid XML consumer field");
    return {data, end};
}

void verifyMail(unsigned first)
{
    subjects[first] = field(EmailMercAvailableText[slot].szSubject, EMAIL_SUBJECT_LENGTH - 1);
    subjects[first + 1] = field(EmailMercLevelUpText[slot].szSubject, EMAIL_SUBJECT_LENGTH - 1);
    check(subjects[first] != subjects[first + 1], "Indistinguishable mail types");
    for (unsigned i = first; i < first + 2; ++i) {
        check(!first || subjects[i] != subjects[i - 2], "Unchanged translated subject");
        AddEmailTypeXML(slot + 1, slot, slot, 123, -1, kinds[i % 2]);
    }
    EmailPtr mail = pEmailList, prev = nullptr;
    for (unsigned i = 0; i < first + 2; ++i) {
        check(mail && mail->Prev == prev && mail->iId == static_cast<INT32>(i) &&
              mail->ubSender == slot && mail->usOffset == slot + 1 && mail->usLength == slot &&
              mail->EmailVersion == kinds[i % 2] && mail->iDate == 123 && mail->fNew && !mail->fRead &&
              field(mail->pSubject, subjects[i].size() + 1) == subjects[i], "Unexpected XML mail");
        ++checkedSubjects;
        prev = mail;
        mail = mail->Next;
    }
    check(!mail, "Unexpected extra mail");
}

void verifyMine(bool overlay)
{
    const auto& row = MineralsName[slot];
    const auto type = field(row.sType, 50);
    const auto mineral = field(row.sMinerals, 50);
    const auto heading = L"T " + type;
    check(type != mineral && heading.size() < 64, "Invalid mineral fixture");
    check(!overlay || (heading != title && mineral != ore), "Unchanged mineral translation");
    title = heading;
    ore = mineral;
    for (bool empty : {false, true}) {
        gMineStatus[0].fEmpty = empty;
        monoCalls = columnCalls = mineralLabels = minerals = 0;
        AddTextToMineBox();
#ifdef _DEBUG
        constexpr unsigned extra = 1;
#else
        constexpr unsigned extra = 0;
#endif
        check(monoCalls == (empty ? 4u : 8u) + extra && columnCalls == (empty ? 2u : 6u) + extra,
              "Unexpected number of mine rows");
        check(mineralLabels == (empty ? 0u : 1u) && minerals == mineralLabels,
              "Unexpected mineral columns");
        ++checkedHeadings;
        if (empty) ++checkedEmpty;
        else ++checkedColumns;
    }
}
}

extern "C" void __wrap__Z13AddMonoStringPjPwh(UINT32* handle, STR16 text, UINT8 column)
{
    using namespace pair_consumers;
    *handle = 0;
    if (!monoCalls++)
        check(column == 0 && text && title == text, "Unexpected mine heading");
    if (text && std::wstring(pwMineStrings[11]) + L":" == text) ++mineralLabels;
}

extern "C" void __wrap__Z25AddSecondColumnMonoStringPjPw(UINT32* handle, STR16 text)
{
    using namespace pair_consumers;
    *handle = 0;
    ++columnCalls;
    if (columnCalls == 2)
        check(text && std::wcscmp(text, pwMineStrings[gMineStatus[0].fEmpty ? 5 : 6]) == 0,
              "Unexpected mine status");
    if (text == MineralsName[slot].sMinerals || (text && ore == text)) {
        check(text == MineralsName[slot].sMinerals && ore == text, "Unexpected mineral source");
        ++minerals;
    }
}

void initializeConsumers()
{
    using namespace pair_consumers;
    check(!stage && !pEmailList, "Expected fresh XML probe");
    GameInitEmail();
    fCurrentlyInLaptop = FALSE;
    BindLanguageStrings(i18n::Lang::en);
    static CHAR16 towns[MAX_TOWNS][MAX_TOWN_NAME_LENGHT] = {{}, L"T"};
    pTownNames = towns;
    MAX_NUMBER_OF_MINES = 1;
    gMineStatus.assign(1, MINE_STATUS_TYPE{});
    auto& mine = gMineStatus[0];
    mine.sSectorX = bCurrentTownMineSectorX = 1;
    mine.sSectorY = bCurrentTownMineSectorY = 1;
    bCurrentTownMineSectorZ = 0;
    mine.bAssociatedTown = 1;
    mine.ubMineType = slot;
    mine.fShutDown = TRUE;
    auto& sector = StrategicMap[CALCULATE_STRATEGIC_INDEX(1, 1)];
    sector.bNameId = 1;
    sector.fEnemyControlled = TRUE;
    check(GetTownSectorSize(1) == 1 && GetMineIndexForSector(1, 1) == 0, "Invalid mine setup");
    stage = 1;
}

void verifyConsumers(bool overlay)
{
    using namespace pair_consumers;
    check(stage == (overlay ? 2u : 1u), "Wrong XML consumer stage");
    verifyMail(overlay ? 2 : 0);
    verifyMine(overlay);
    if (overlay) ShutDownEmailList();
    ++stage;
}
