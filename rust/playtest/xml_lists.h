#pragma once

#include "Soldier Control.h"
#include <memory>

extern std::vector<std::wstring> gSquadNameVector;
void GetMapscreenMercAssignmentString(SOLDIERTYPE*, STR16, std::size_t);

namespace xml_lists {
void number(std::ofstream& out, std::uint32_t value)
{
    out.write(reinterpret_cast<const char*>(&value), sizeof(value));
}

void text(std::ofstream& out, const std::wstring& value)
{
    number(out, value.size());
    out.write(reinterpret_cast<const char*>(value.c_str()), (value.size() + 1) * sizeof(wchar_t));
}

void snapshot(std::ofstream& out)
{
    if (gEmails.size() != 2 || pEmailList) throw std::runtime_error("XML mail list size");
    for (const auto& mail : gEmails)
    {
        if (!std::wmemchr(mail.Subject, 0, EMAIL_SUBJECT_LENGTH - 1))
            throw std::runtime_error("Subject outside consumer limit");
        number(out, mail.Sender);
        out.write(reinterpret_cast<const char*>(mail.Subject), sizeof(mail.Subject));
        number(out, mail.Messages.size());
        for (const auto& message : mail.Messages) text(out, message);
    }
    for (int i = 0; i < 2; ++i)
        AddEmailFromXML(i, 123, -1, -1, FALSE, 0, 0, 0, 0, 0, 0);
    EmailPtr entry = pEmailList;
    for (unsigned i = 0; i < 2; ++i)
    {
        if (!entry || !entry->pSubject || entry->EmailVersion != TYPE_EMAIL_XML ||
            entry->usOffset != i || entry->fRead || !entry->fNew)
            throw std::runtime_error("XML mail consumer");
        number(out, entry->ubSender);
        number(out, entry->usLength);
        text(out, entry->pSubject);
        entry = entry->Next;
    }
    if (entry) throw std::runtime_error("Unexpected mail");
    ShutDownEmailList();
}

void read()
{
    char mail[] = "TableData\\Email\\Emails.xml";
    char translated[] = "TableData\\Email\\German.Emails.xml";
    char squads[] = "TableData\\SquadNames.xml";
    std::ofstream out;
    out.exceptions(std::ios::failbit | std::ios::badbit);
    out.open("Temp/xml-lists.bin", std::ios::binary);
    if (!gEmails.empty() || !gSquadNameVector.empty() || !ReadInExternalizedEmails(mail, FALSE))
        throw std::runtime_error("XML mail input");
    snapshot(out);
    if (!ReadInExternalizedEmails(translated, TRUE)) throw std::runtime_error("XML translation");
    snapshot(out);
    if (!ReadInSquadNamesStats(squads) || gSquadNameVector.size() != 3)
        throw std::runtime_error("XML squads");
    auto member = std::make_unique<SOLDIERTYPE>();
    member->sFacilityTypeOperated = -1;
    gGameExternalOptions.fUseXMLSquadNames = TRUE;
    for (unsigned i = 0; i < gSquadNameVector.size(); ++i)
    {
        text(out, gSquadNameVector[i]);
        member->bAssignment = i;
        wchar_t label[64]{};
        GetMapscreenMercAssignmentString(member.get(), label, 64);
        text(out, label);
    }
    out.close();
}
}
