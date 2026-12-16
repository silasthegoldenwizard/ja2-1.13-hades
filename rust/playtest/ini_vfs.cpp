#include "NativeRuntime.h"
#include "INIReader.h"
#include "FileManBackend.h"
#include <vfs/Core/vfs.h>
#include <vfs/Core/vfs_vloc.h>
#include <vfs/Tools/vfs_allocator.h>
#include <vfs/Tools/vfs_log.h>
#include <array>
#include <cstdio>
#include <filesystem>
#include <fstream>
#include <limits>
#include <memory>
#include <stdexcept>
#include <string>
#include <type_traits>
#include <vector>

#ifdef P710_COUNT_INI
bool writeRustCalls();
#endif

namespace
{
// Jede Zeile enthält den Prüfnamen, die aktuelle Stapelhöhe und die Ergebnisbytes.
std::ofstream output;

void record(const std::string& name, const void* data, std::size_t length)
{
    constexpr char digits[] = "0123456789abcdef";
    const auto* bytes = static_cast<const unsigned char*>(data);
    output << name << ' ' << iniErrorMessages.size() << ' ';
    for (std::size_t i = 0; i < length; ++i)
        output << digits[bytes[i] >> 4] << digits[bytes[i] & 15];
    output << '\n';
}

template<typename T>
void scalar(const std::string& name, T value)
{
    static_assert(std::is_arithmetic_v<T>);
    record(name, &value, sizeof value);
}

void layer(const std::string& label, CIniReader& reader)
{
    scalar(label + ".found", reader.Is_CIniReader_File_Found());
    for (const char* key : {"origin", "winner", "chain", "base", "mod", "archive", "user",
                            "ov_base", "ov_mod", "ov_archive", "ov_user"})
    {
        std::array<char, 48> bytes{};
        reader.ReadString("Scope", key, "-", bytes.data(), bytes.size());
        record(label + "." + key, bytes.data(), bytes.size());
    }
}

void layers()
{
    constexpr char path[] = "Config.dir/Choice.part.ini";
    // Die Registrierung wirkt für den Rest des Prozesses.
    CIniReader plain(path), yes(path, TRUE), no(path, FALSE);
    layer("plain", plain);
    layer("yes", yes);
    layer("no", no);
    CIniReader::RegisterFileForMerging(path);
    CIniReader merged(path), mergedYes(path, TRUE), mergedNo(path, FALSE);
    layer("merged", merged);
    layer("mergedYes", mergedYes);
    layer("mergedNo", mergedNo);
    for (const char* file : {"Config.dir/NoSuffix", "Config.dir\\NoSuffix", "Config.dir/Final.",
                             "Config.dir/Only.ini", "Config.dir/Missing.ini"})
    {
        CIniReader regular(file), forced(file, TRUE);
        for (auto* reader : {&regular, &forced})
        {
            const auto key = std::string(file) + (reader == &regular ? ".plain" : ".forced");
            scalar(key + ".found", reader->Is_CIniReader_File_Found());
            scalar(key + ".value", reader->ReadInteger("Scope", "value", -1));
        }
    }
    CIniReader::RegisterFileForMerging("MissingMerge.ini");
    CIniReader missing("MissingMerge.ini");
    scalar("missingMerge.found", missing.Is_CIniReader_File_Found());
}

void numbers(CIniReader& ini)
{
    constexpr auto low = std::numeric_limits<INT32>::min();
    constexpr auto high = std::numeric_limits<INT32>::max();
    scalar("source", ini.ReadInteger("numbers", "SOURCE", -1));
    scalar("prefix", ini.ReadInteger("Numbers", "prefix", -1));
    scalar("minimum", ini.ReadInteger("Numbers", "minimum", 0, low, high));
    scalar("maximum", ini.ReadInteger("Numbers", "maximum", 0, low, high));
    scalar("negative", ini.ReadInteger("Numbers", "minimum", 0, -11, 12));
    scalar("positive", ini.ReadInteger("Numbers", "maximum", 0, -11, 12));
    scalar("missing", ini.ReadInteger("Numbers", "absent", 33, -11, 12));
    scalar("reversed", ini.ReadInteger("Numbers", "bad", 5, 9, -3));
    scalar("u8", ini.ReadUINT8("Numbers", "u8", 0, 0, 255));
    scalar("u16", ini.ReadUINT16("Numbers", "u16", 0, 0, 65535));
    scalar("u32", ini.ReadUINT32("Numbers", "u32", 0, 0, 0xffffffffu));
    scalar("u8.high", ini.ReadUINT8("Numbers", "u16", 0, 10, 200));
    scalar("u16.high", ini.ReadUINT16("Numbers", "u32", 0, 10, 60000));
    scalar("u32.high", ini.ReadUINT32("Numbers", "u32", 0, 10, 3000000000u));
    scalar("u8.low", ini.ReadUINT8("Numbers", "zero", 17, 10, 200));
    scalar("u16.low", ini.ReadUINT16("Numbers", "zero", 17, 10, 60000));
    scalar("u32.low", ini.ReadUINT32("Numbers", "bad", 3, 10, 3000000000u));
    scalar("float.low", ini.ReadFloat("Numbers", "low", 0, -2, 2));
    scalar("float.high", ini.ReadFloat("Numbers", "high", 0, -2, 2));
    scalar("double.low", ini.ReadDouble("Numbers", "low", 0, -2, 2));
    scalar("double.high", ini.ReadDouble("Numbers", "high", 0, -2, 2));
    scalar("float.round", ini.ReadFloat("Numbers", "round", 0, 0, 1));
    scalar("double.round", ini.ReadDouble("Numbers", "round", 0, 0, 2));
    scalar("float.default", ini.ReadFloat("Numbers", "bad", -0.0f, 0, 1));
    scalar("double.default", ini.ReadDouble("Numbers", "absent", 1.25, 0, 1.25));
    scalar("double.nan", ini.ReadDouble("Numbers", "absent",
                                      std::numeric_limits<double>::quiet_NaN(), -2, 2));
    scalar("true", ini.ReadBoolean("Flags", "on", false));
    scalar("false", ini.ReadBoolean("Flags", "off", true));
    scalar("silent", ini.ReadBoolean("Flags", "numeric", true, false));
    scalar("numeric", ini.ReadBoolean("Flags", "numeric", false));
    scalar("unknown", ini.ReadBoolean("Flags", "unknown", true));
    scalar("missing.flag", ini.ReadBoolean("Flags", "absent", false));
}

void text(CIniReader& ini)
{
    // Alle Bytes einschließlich Wächter und möglicher UTF-8-Teilzeichen vergleichen.
    for (const char* key : {"word", "utf8", "empty", "literal", "absent"})
        for (std::size_t count : {0, 1, 3, 6, 9, 18})
        {
            std::array<char, 20> bytes;
            bytes.fill('Z');
            bytes.front() = '<';
            bytes.back() = '>';
            ini.ReadString("Text", key, "fallback", bytes.data() + 1, count);
            record(std::string(key) + "." + std::to_string(count), bytes.data(), bytes.size());
        }
    ini.ReadString("Text", "word", "", nullptr, 0);
    ini.ReadString("Text", "word", "", nullptr, 7);
    for (const char* key : {"long", "utf8"})
    {
        std::unique_ptr<char[]> value(ini.ReadString("Text", key, ""));
        if (!value) throw std::runtime_error("Leeres Ergebnis der allokierenden INI-Funktion");
        record(std::string("legacy.") + key, value.get(), 255);
    }
}

void arrays(CIniReader& ini)
{
    std::vector<INT32> integers{91, 92};
    std::vector<FLOAT> floats{93, 94};
    for (const char* key : {"mixed", "spaces", "partial", "doubleComma", "trailing", "overflow",
                            "floatOverflow", "absent", "cut"})
    {
        ini.ReadINT32Array("Arrays", key, integers);
        record(std::string("i.") + key, integers.data(), integers.size() * sizeof(INT32));
        ini.ReadFloatArray("Arrays", key, floats);
        record(std::string("f.") + key, floats.data(), floats.size() * sizeof(FLOAT));
    }
}

void exercise()
{
    if (!iniErrorMessages.empty()) throw std::runtime_error("Unerwartete Meldungen vor dem INI-Test");
    layers();
    CIniReader ini("Config.dir/Values.ini", TRUE);
    scalar("values.found", ini.Is_CIniReader_File_Found());
    numbers(ini);
    text(ini);
    arrays(ini);
    ini.Clear();
    scalar("cleared", ini.ReadInteger("Numbers", "prefix", 73));
    while (!iniErrorMessages.empty())
    {
        const auto& message = iniErrorMessages.top();
        record("diagnostic", message.data(), message.size());
        iniErrorMessages.pop();
    }
}
}

int main(int argc, char** argv)
{
    try
    {
        const auto options = p710::ParseNativeOptions(argc, argv);
        std::filesystem::current_path(options.profile);
        p710::InitializeNativeVFS(options, {options.profile / "vfs_config.ini"});
        for (const char* name : {"Temp", "Maps/Temp", "ShadeTables"}) {
            auto* location = getVFS()->getVirtualLocation(vfs::Path(name));
            if (!location || !location->getIsExclusive()) throw std::runtime_error("VFS-Ort ohne Exklusivrecht");
        }
        output.exceptions(std::ios::failbit | std::ios::badbit);
        output.open("Temp/ini.bin", std::ios::binary);
        exercise();
        output.close();
#ifdef P710_COUNT_INI
        if (!writeRustCalls()) throw std::runtime_error("INI-Aufrufzähler nicht gespeichert");
#endif
        fileman::CloseAll();
        vfs::Log::flushDeleteAll();
        vfs::CVirtualFileSystem::shutdownVFS();
        vfs::ObjectAllocator::clear();
        return 0;
    }
    catch (const std::exception& error)
    {
        std::fprintf(stderr, "%s\n", error.what());
        return 1;
    }
}
