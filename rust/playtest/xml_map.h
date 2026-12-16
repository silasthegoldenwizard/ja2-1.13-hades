#pragma once

#include "xml_lists.h"
#include "BriefingRoom_Data.h"
#include "PostalService.h"

extern CPostalService gPostalService;

namespace xml_map {
template<typename T>
void field(std::ofstream& out, const T& value)
{
    out.write(reinterpret_cast<const char*>(&value), sizeof(value));
}

void snapshot(std::ofstream& out)
{
    for (const auto& row : gBriefingRoomData)
    {
        field(out, row.uiIndex);
        field(out, row.Name);
        field(out, row.Hidden);
        field(out, row.sImagePositionX);
        field(out, row.sImagePositionY);
        field(out, row.MaxPages);
        field(out, row.MaxImages);
        field(out, row.bvisible);
        field(out, row.sCode);
        field(out, row.NextMission);
        field(out, row.MissionID);
        field(out, row.CheckMission);
    }
    const auto& entries = gPostalService.LookupDestinationList();
    if (entries.size() != 3) throw std::runtime_error("XML destination count");
    unsigned expected = 0;
    for (const auto& item : entries)
    {
        if (item.usID != ++expected || &gPostalService.GetDestination(item.usID) != &item)
            throw std::runtime_error("XML destination lookup");
        field(out, item.usID);
        field(out, item.uiIndex);
        field(out, item.ubMapX);
        field(out, item.ubMapY);
        field(out, item.ubMapZ);
        field(out, item.sGridNo);
        xml_lists::text(out, item.wstrName);
    }
    BackupBRandEncyclopedia(gBriefingRoomData, gBriefingRoomDataBackup, 0);
    for (const auto& row : gBriefingRoomDataBackup)
    {
        field(out, row.uiIndex);
        field(out, row.Hidden);
        field(out, row.bvisible);
        field(out, row.MissionID);
        field(out, row.NextMission);
        field(out, row.CheckMission);
    }
}

void read()
{
    static_assert((NUM_MISSION) == 1020);
    char brief[] = "TableData\\BriefingRoom\\BriefingRoom.xml";
    char translatedBrief[] = "TableData\\BriefingRoom\\German.BriefingRoom.xml";
    char shipping[] = "TableData\\Map\\ShippingDestinations.xml";
    char translatedShipping[] = "TableData\\Map\\German.ShippingDestinations.xml";
    std::ofstream out;
    out.exceptions(std::ios::failbit | std::ios::badbit);
    out.open("Temp/xml-map.bin", std::ios::binary);
    for (UINT32 i = 0; i < (NUM_MISSION); ++i)
    {
        auto& row = gBriefingRoomData[i];
        row = {};
        row.sImagePositionX[1] = i + 1;
        row.bvisible = i & 1;
        row.CheckMission = i + 41;
        std::wcscpy(row.sCode, L"code");
    }
    if (!ReadInBriefingRoom(brief, FALSE, gBriefingRoomData, 4) ||
        !ReadInShippingDestinations(shipping, FALSE))
        throw std::runtime_error("XML map input");
    snapshot(out);
    if (!ReadInBriefingRoom(translatedBrief, TRUE, gBriefingRoomData, 4) ||
        !ReadInShippingDestinations(translatedShipping, TRUE))
        throw std::runtime_error("XML map translation");
    snapshot(out);
    gPostalService.Clear(false);
    out.close();
}
}
