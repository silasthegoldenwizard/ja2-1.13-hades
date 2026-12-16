#pragma once

#include "AimArchives.h"
#include "CampaignStats.h"
#include "IMP Confirm.h"
#include "Animated ProgressBar.h"
#include "GameSettings.h"
#include "WordWrap.h"

#include <cstring>
#include <fstream>
#include <stdexcept>

extern UINT16 num_found_loadscreenhints;
extern BOOLEAN fCharacterIsMale;
extern INT32 iCurrentVoice;
void IncrementVoice();

namespace record_tables {
std::ofstream out;
unsigned displays = 0;

void check(bool value, const char* message)
{
    if (!value) throw std::runtime_error(message);
}

template<typename T>
void field(const T& value)
{
    out.write(reinterpret_cast<const char*>(&value), sizeof value);
}

void snapshot()
{
    static_assert(sizeof(CHAR16) == 4 && sizeof(BOOLEAN) == 1);
    static_assert(NUM_CAMPAIGNSTATSEVENTS == 20 && LOADSCREENHINT_MAX == 1000 && NUM_PROFILES == 255);
    for (const auto& entry : zCampaignStatsEvent)
    {
        field(entry.uiIndex);
        field(entry.szText);
        field(entry.usCityTaken);
    }
    for (const auto& entry : zLoadScreenHint)
    {
        field(entry.uiIndex);
        field(entry.szName);
        field(entry.usFlags);
        field(entry.fAlreadyShown);
    }
    field(num_found_loadscreenhints);
    for (const auto& entry : gAimOldArchives)
    {
        field(entry.uiIndex);
        field(entry.szNickName);
        field(entry.szName);
        field(entry.szBio);
        field(entry.FaceID);
        field(entry.visibleOldMerc);
    }
    check(gIMPVoice.size() == 4, "voice count");
    for (const auto& entry : gIMPVoice)
    {
        field(entry.szVoiceSetName);
        field(entry.voiceset);
        field(entry.bSex);
        field(entry.exists);
    }
}

extern "C" UINT16 __wrap__Z20DisplayWrappedStringttthihPwhhj(
    UINT16, UINT16 y, UINT16, UINT8, INT32, UINT8, STR16 text, UINT8, BOOLEAN, UINT32)
{
    check(y == 187 && text == zLoadScreenHint[1].szName, "selected hint text");
    ++displays;
    field(zLoadScreenHint[1].szName);
    return 17;
}

void read()
{
    out.exceptions(std::ios::failbit | std::ios::badbit);
    out.open("Temp/records.bin", std::ios::binary);
    zCampaignStatsEvent[4].usCityTaken = 19;
    zLoadScreenHint[5].fAlreadyShown = TRUE;
    gAimOldArchives[254].visibleOldMerc = TRUE;
    char campaign[] = "Data\\events.xml", hints[] = "Data\\hints.xml";
    char alumni[] = "Data\\alumni.xml", voices[] = "Data\\voices.xml";
    char translatedCampaign[] = "Data\\DE.events.xml", translatedHints[] = "Data\\DE.hints.xml";
    char translatedAlumni[] = "Data\\DE.alumni.xml";
    check(ReadInCampaignStatsEvents(campaign, FALSE), "events");
    check(ReadInLoadScreenHints(hints, FALSE), "hints");
    check(ReadInAimOldArchive(alumni, FALSE), "alumni");
    IMP_VOICESET previous{};
    previous.szVoiceSetName[0] = L'V';
    previous.szVoiceSetName[19] = L'Z';
    previous.voiceset = 0xff70;
    previous.bSex = 9;
    previous.exists = TRUE;
    gIMPVoice.push_back(previous);
    check(ReadInIMPVoices(voices), "voices");
    check(gIMPVoice.size() == 5 && gIMPVoice.front().voiceset == previous.voiceset &&
          gIMPVoice.front().bSex == previous.bSex && gIMPVoice.front().exists == previous.exists &&
          std::memcmp(gIMPVoice.front().szVoiceSetName, previous.szVoiceSetName,
                      sizeof previous.szVoiceSetName) == 0, "existing voice");
    gIMPVoice.erase(gIMPVoice.begin());
    snapshot();
    zCampaignStatsEvent[19].uiIndex = 6;
    zLoadScreenHint[2].uiIndex = 37;
    zLoadScreenHint[2].fAlreadyShown = TRUE;
    gAimOldArchives[254].uiIndex = 8;
    check(ReadInCampaignStatsEvents(translatedCampaign, TRUE), "translated events");
    check(ReadInLoadScreenHints(translatedHints, TRUE), "translated hints");
    check(ReadInAimOldArchive(translatedAlumni, TRUE), "translated alumni");
    snapshot();

    iCurrentVoice = 0;
    for (const auto male : {TRUE, FALSE, FALSE, TRUE})
    {
        fCharacterIsMale = male;
        IncrementVoice();
        check(iCurrentVoice >= 0 && iCurrentVoice < 4, "voice index");
        field(iCurrentVoice);
        field(gIMPVoice[iCurrentVoice].voiceset);
        field(gIMPVoice[iCurrentVoice].szVoiceSetName);
    }
    check(num_found_loadscreenhints == 1 && (zLoadScreenHint[1].usFlags & LOADSCREEN_LORE) &&
          !zLoadScreenHint[1].fAlreadyShown, "one eligible hint");
    gGameExternalOptions.gfUseLoadScreenHints = TRUE;
    SetNewLoadScreenHint();
    check(zLoadScreenHint[1].fAlreadyShown, "hint selected");
    ShowLoadScreenHintInLoadScreen(187);
    check(displays == 1, "hint display");
    out.close();
}
}
