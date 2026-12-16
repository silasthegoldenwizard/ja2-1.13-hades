#include "NativeRuntime.h"
#include "FileManBackend.h"
#include "FileManIO.h"
#include "Text.h"
#include "XML.h"
#include "history.h"
#include "xml_pair.h"
#include "xml_records.h"
#include "xml_lists.h"
#include "xml_map.h"
#ifndef P710_VFS_CPP_REFERENCE
#include "ja2_rust.h"
#include "ja2_text.h"
bool writeRustCalls();
#endif

#include <vfs/Core/vfs.h>
#include <vfs/Tools/vfs_log.h>
#include <cstdio>
#include <filesystem>
#include <fstream>
#include <stdexcept>
#include <string_view>
#include "language_probe.h"

namespace {
struct Counts { unsigned starts, chunks, ends, commits; };
Counts senderCalls{}, historyCalls{};
Counts availableCalls{}, levelCalls{}, mineralCalls{};
unsigned failures;
unsigned headers, entries, slfFailures;

void report(const char* schema, const Counts& counts)
{
    std::fprintf(stderr, "%s start=%u data=%u end=%u commit=%u\n", schema,
                 counts.starts, counts.chunks, counts.ends, counts.commits);
}

void row(const CHAR16* text)
{
    for (unsigned i = 0; i < 128; ++i) {
        if (!text[i]) {
            std::putchar('\n');
            return;
        }
        std::printf("%08x", static_cast<unsigned>(text[i]));
    }
    throw std::runtime_error("Missing table terminator");
}

void seedTables()
{
    static_assert(sizeof(CHAR16) == 4 && sizeof(HistoryName[0].uiIndex) == 4);
    for (unsigned i = 0; i < 500; ++i) {
        HistoryName[i].uiIndex = 0x91500000u + i;
        for (unsigned j = 0; j < 128; ++j) {
            pSenderNameList[i][j] = j == 127 ? 0 : 0x4000 + i;
            HistoryName[i].sHistory[j] = j == 127 ? 0 : 0x5000 + i;
        }
    }
}

void readTables(char* sender, char* history, BOOLEAN localized, std::ostream& out)
{
    if (!ReadInSenderNameList(sender, localized) || !ReadInHistorys(history, localized))
        throw std::runtime_error("XML text loader failed");
    row(pSenderNameList[0]);
    row(pSenderNameList[499]);
    row(HistoryName[0].sHistory);
    row(HistoryName[499].sHistory);
    for (unsigned i = 0; i < 500; ++i) {
        out.write(reinterpret_cast<const char*>(pSenderNameList[i]), sizeof pSenderNameList[i]);
        out.write(reinterpret_cast<const char*>(&HistoryName[i].uiIndex), sizeof HistoryName[i].uiIndex);
        out.write(reinterpret_cast<const char*>(HistoryName[i].sHistory), sizeof HistoryName[i].sHistory);
    }
}
}

#ifndef P710_VFS_CPP_REFERENCE
extern "C" decltype(ja2_slf_decode_header) __real_ja2_slf_decode_header;
extern "C" decltype(ja2_slf_decode_entry) __real_ja2_slf_decode_entry;

extern "C" uint32_t __wrap_ja2_slf_decode_header(const uint8_t* data, size_t length, size_t size,
                                                 Ja2SlfHeader* out)
{
    ++headers;
    const auto status = __real_ja2_slf_decode_header(data, length, size, out);
    if (status != JA2_SLF_OK) ++slfFailures;
    return status;
}

extern "C" uint32_t __wrap_ja2_slf_decode_entry(const uint8_t* data, size_t length, size_t offset,
                                                Ja2SlfEntry* out)
{
    ++entries;
    const auto status = __real_ja2_slf_decode_entry(data, length, offset, out);
    if (status != JA2_SLF_OK) ++slfFailures;
    return status;
}

extern "C" decltype(ja2_text_xml_table_event) __real_ja2_text_xml_table_event;

extern "C" Ja2XmlTableResult __wrap_ja2_text_xml_table_event(
    Ja2XmlTableState* state, uint32_t schema, uint32_t event, const uint8_t* bytes, size_t length)
{
    const auto result = __real_ja2_text_xml_table_event(state, schema, event, bytes, length);
    if (schema != JA2_XML_TABLE_SCHEMA_SENDER_NAME_LIST && schema != JA2_XML_TABLE_SCHEMA_HISTORY)
        ++failures;
    auto& calls = schema == JA2_XML_TABLE_SCHEMA_HISTORY ? historyCalls : senderCalls;
    switch (event) {
    case JA2_XML_TABLE_EVENT_START: ++calls.starts; break;
    case JA2_XML_TABLE_EVENT_DATA: ++calls.chunks; break;
    case JA2_XML_TABLE_EVENT_END: ++calls.ends; break;
    default: ++failures;
    }
    if (result.status != JA2_XML_TABLE_OK || result.rejection != JA2_XML_TABLE_REJECTION_NONE)
        ++failures;
    if (result.action == JA2_XML_TABLE_ACTION_COMMIT && event == JA2_XML_TABLE_EVENT_END)
        ++calls.commits;
    else if (result.action != JA2_XML_TABLE_ACTION_NONE)
        ++failures;
    return result;
}

extern "C" decltype(ja2_text_xml_pair_event) __real_ja2_text_xml_pair_event;

extern "C" Ja2XmlPairResult __wrap_ja2_text_xml_pair_event(
    Ja2XmlPairState* state, uint32_t schema, uint32_t event, const uint8_t* bytes, size_t length)
{
    const auto result = __real_ja2_text_xml_pair_event(state, schema, event, bytes, length);
    Counts* calls = nullptr;
    switch (schema) {
    case JA2_XML_PAIR_SCHEMA_EMAIL_MERC_AVAILABLE: calls = &availableCalls; break;
    case JA2_XML_PAIR_SCHEMA_EMAIL_MERC_LEVEL_UP: calls = &levelCalls; break;
    case JA2_XML_PAIR_SCHEMA_MINERALS: calls = &mineralCalls; break;
    default: ++failures; return result;
    }
    switch (event) {
    case JA2_XML_PAIR_EVENT_START: ++calls->starts; break;
    case JA2_XML_PAIR_EVENT_DATA: ++calls->chunks; break;
    case JA2_XML_PAIR_EVENT_END: ++calls->ends; break;
    default: ++failures;
    }
    if (result.status != JA2_XML_PAIR_OK || result.rejection != JA2_XML_PAIR_REJECTION_NONE)
        ++failures;
    if (result.action == JA2_XML_PAIR_ACTION_COMMIT && event == JA2_XML_PAIR_EVENT_END) {
        constexpr unsigned expected[] = {7, 8, 254, 6, 7, 254};
        const auto n = calls->commits++;
        const bool mineral = schema == JA2_XML_PAIR_SCHEMA_MINERALS;
        if (n >= std::size(expected) || result.index != expected[n] ||
            !result.first_units || result.first_units > (mineral ? 50u : 128u) ||
            !result.second_units || result.second_units > (mineral ? 50u : 640u) ||
            state->first[result.first_units - 1] || state->second[result.second_units - 1] ||
            (n == 3 && (result.first_units != 1 || result.second_units != 1)))
            ++failures;
    } else if (result.action != JA2_XML_PAIR_ACTION_NONE) {
        ++failures;
    }
    return result;
}
#endif

int main(int argc, char** argv)
{
    try {
        if (argc > 1 && std::string_view(argv[1]) == "--probe-language") {
            checkLanguageBinding = true;
            p710::RunNativeMain(argc - 1, argv + 1);
            return 125;
        }
        const auto options = p710::ParseNativeOptions(argc, argv);
        std::filesystem::current_path(options.profile);
        p710::InitializeNativeVFS(options, {options.profile / "vfs_config.ini"});
        char sender[] = "TableData\\Email\\EmailSenderNameList.xml";
        char history[] = "TableData\\History.xml";
        char translatedSender[] = "TableData\\Email\\German.EmailSenderNameList.xml";
        char translatedHistory[] = "TableData\\German.History.xml";
        std::ofstream out;
        out.exceptions(std::ios::failbit | std::ios::badbit);
        out.open("Temp/xml-tables.bin", std::ios::binary);
        seedTables();
        readTables(sender, history, FALSE, out);
        readTables(translatedSender, translatedHistory, TRUE, out);
        out.close();
        out.open("Temp/xml-pairs.bin", std::ios::binary);
        pair_tables::initialize();
        pair_tables::read(false, out);
        pair_tables::read(true, out);
        out.close();
        record_tables::read();
        xml_lists::read();
        xml_map::read();
#ifndef P710_VFS_CPP_REFERENCE
        if (!writeRustCalls()) throw std::runtime_error("XML record calls");
#endif
        std::fprintf(stderr, "Consumers subjects=%u headings=%u minerals=%u empty=%u\n",
                     pair_consumers::checkedSubjects, pair_consumers::checkedHeadings,
                     pair_consumers::checkedColumns, pair_consumers::checkedEmpty);
        report("Sender", senderCalls);
        report("History", historyCalls);
        report("Available", availableCalls);
        report("LevelUp", levelCalls);
        report("Minerals", mineralCalls);
        std::fprintf(stderr, "XML invalid=%u\n", failures);
        std::fprintf(stderr, "SLF header=%u entry=%u invalid=%u\n", headers, entries, slfFailures);
        fileman::CloseAll();
        vfs::Log::flushDeleteAll();
        vfs::CVirtualFileSystem::shutdownVFS();
        vfs::ObjectAllocator::clear();
        return 0;
    } catch (const std::exception& e) {
        std::fprintf(stderr, "%s\n", e.what());
        return 1;
    }
}
