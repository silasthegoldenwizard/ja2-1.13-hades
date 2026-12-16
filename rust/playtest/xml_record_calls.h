#pragma once

#include <atomic>
#include "ja2_text.h"

namespace record_calls {
enum Kind { Event, Hint, Alumnus, Voice, ClearEvents, ClearHints, LongEvent, LongHint, Invalid, Count };
std::atomic<unsigned long long> totals[Count]{};

Kind classify(uint32_t schema, uint32_t localized, uint32_t event, Ja2XmlRecordResult result)
{
    const bool campaign = schema == JA2_XML_RECORD_SCHEMA_CAMPAIGN_STATS_EVENTS;
    const bool hint = schema == JA2_XML_RECORD_SCHEMA_LOAD_SCREEN_HINTS;
    const bool archive = schema == JA2_XML_RECORD_SCHEMA_OLD_AIM_ARCHIVE;
    const bool voice = schema == JA2_XML_RECORD_SCHEMA_IMP_VOICES;
    if (localized > 1 || (localized && voice)) return Invalid;
    if (result.action == JA2_XML_RECORD_ACTION_REJECTED)
    {
        if (event != JA2_XML_RECORD_EVENT_END || result.write || result.index ||
            result.rejection != JA2_XML_RECORD_REJECTION_TEXT_TOO_LONG) return Invalid;
        if (campaign) return LongEvent;
        if (hint) return LongHint;
        return Invalid;
    }
    if (result.rejection != JA2_XML_RECORD_REJECTION_NONE) return Invalid;
    if (result.action == JA2_XML_RECORD_ACTION_CLEAR_TABLE)
    {
        if (event != JA2_XML_RECORD_EVENT_START || localized || result.index || result.write) return Invalid;
        if (campaign) return ClearEvents;
        if (hint) return ClearHints;
        return Invalid;
    }
    if (event != JA2_XML_RECORD_EVENT_END) return Invalid;
    if (result.action == JA2_XML_RECORD_ACTION_APPEND)
        return voice && !result.index && !result.write ? Voice : Invalid;
    if (result.action != JA2_XML_RECORD_ACTION_COMMIT || result.write != 1) return Invalid;
    if (campaign && result.index < 20) return Event;
    if (hint && result.index < 1000) return Hint;
    if (archive && result.index < 255) return Alumnus;
    return Invalid;
}

void observe(uint32_t schema, uint32_t localized, uint32_t event, Ja2XmlRecordResult result)
{
    if (result.status != JA2_XML_RECORD_OK) return;
    if (result.action == JA2_XML_RECORD_ACTION_NONE && !result.rejection && !result.index && !result.write) return;
    totals[classify(schema, localized, event, result)].fetch_add(1, std::memory_order_relaxed);
}
}
