#include "ja2_text.h"

#include <algorithm>
#include <cstdint>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <string>
#include <vector>

namespace original {
#include "original.inc"
}

namespace {
unsigned cases, accepted, rejected, small;
bool mutate;

void require(bool ok, const char* stage)
{
    if (!ok) {
        std::fprintf(stderr, "FAIL host format case=%u stage=%s\n", cases, stage);
        std::exit(1);
    }
}

template<class C>
void compare(const std::basic_string<C>& input)
{
    std::basic_string<C> expected;
    const bool valid = original::hostFormat(input.c_str(), sizeof(C) == 4, expected);
    std::vector<std::uint8_t> bytes(input.size() * sizeof(C) + 2, 0x75);
    std::memcpy(bytes.data() + 1, input.data(), input.size() * sizeof(C));
    const auto source = bytes;
    const auto invoke = [&](std::uint8_t* output, std::size_t capacity) {
        return ja2_text_host_format(bytes.data() + 1, input.size(), sizeof(C), output, capacity);
    };
    const auto query = invoke(nullptr, 0);
    const auto length = valid ? expected.size() : 0;
    require(query.status == (valid ? JA2_TEXT_OK : JA2_TEXT_INVALID) && query.length == length, "query");
    const auto capacity = valid ? length : 2 * input.size() + 1;
    std::vector<std::uint8_t> buffer(capacity * sizeof(C) + 2, 0xa5);
    auto actual = invoke(buffer.data() + 1, capacity);
    require(actual.status == query.status && actual.length == query.length, "status");
    if (mutate && cases == 1) buffer[1] ^= 1;
    require(buffer.front() == 0xa5 && buffer.back() == 0xa5, "boundary");
    const auto untouched = [&] {
        return std::all_of(buffer.begin(), buffer.end(), [](auto value) { return value == 0xa5; });
    };
    if (valid) {
        ++accepted;
        require(!std::memcmp(buffer.data() + 1, expected.data(), length * sizeof(C)), "bytes");
        if (length) {
            std::fill(buffer.begin(), buffer.end(), 0xa5);
            auto shortResult = invoke(buffer.data() + 1, length - 1);
            require(shortResult.status == JA2_TEXT_CAPACITY && shortResult.length == length && untouched(), "short");
            ++small;
        }
    } else {
        require(untouched(), "invalid");
        ++rejected;
    }
    require(source == bytes, "source");
    ++cases;
}

template<class C>
void series()
{
    using S = std::basic_string<C>;
    const auto units = [](std::string value) { return S(value.begin(), value.end()); };
    compare(S{});
    compare(units("%s"));
    for (const auto* flags : {"", "#-0 +", "++00", "'", "-"})
        for (const auto* width : {"", "15", "*", "2$", "*3", "00001"})
            for (const auto* precision : {"", ".", ".0", ".*", ".2", ".*3", ".."})
                for (const auto* length : {"", "h", "hh", "l", "ll", "L", "j", "t", "z", "I64", "hl", "LL"}) {
                    const S prefix = units(std::string("x%%:%hc%") + flags + width + precision + length);
                    compare(prefix);
                    for (char conversion : std::string("sScCdiouxXaAeEfFgGpnm%Zq"))
                        compare(prefix + static_cast<C>(conversion) + units(":%ls"));
                }
    for (unsigned byte = 0; byte <= 255; ++byte) {
        C raw = static_cast<C>(byte);
        compare(S{raw, '%', 'S'});
        compare(S{'%', raw, 's'});
        compare(S{'%', '0', '.', raw, 'd'});
        compare(S{'x', 0, '%', raw, '%'});
    }
    if constexpr (sizeof(C) == 4) {
        for (std::uint32_t pattern : {0xd800u, 0xdfffu, 0x110000u, 0x80000000u, 0xffffffffu, 0x10025u, 0x10073u}) {
            C raw{};
            std::memcpy(&raw, &pattern, sizeof(C));
            compare(S{raw, '%', 'C', raw});
            compare(S{'%', raw});
        }
    }
}
}

int main(int argc, char** argv)
{
    static_assert(sizeof(wchar_t) == 4);
    mutate = argc == 2 && std::strcmp(argv[1], "--mutate") == 0;
    if (argc != 1 && !mutate) return 2;
    series<char>();
    series<wchar_t>();
    std::printf("PASS host format cases=%u accepted=%u rejected=%u short=%u\n", cases, accepted, rejected, small);
}
