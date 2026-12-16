#include "ja2_text.h"

#include <algorithm>
#include <array>
#include <cstdint>
#include <cstdio>
#include <cstdlib>
#include <cstring>

namespace original {
using UINT8 = unsigned char;
using CHAR16 = wchar_t;
#include "original.inc"
}

namespace {
static_assert(sizeof(wchar_t) == 4);
unsigned cases, accepted, rejected;
bool mutate;

template <std::size_t N>
void compare(const std::array<std::uint16_t, N>& wire)
{
    const auto* bytes = reinterpret_cast<const unsigned char*>(wire.data());
    std::array<wchar_t, N> expected{}, actual;
    actual.fill(L'!');
    const auto sentinel = actual;
    const bool ok = original::name(bytes, expected);
    auto result = ja2_text_decode_fixed_utf16le_name(
        bytes, N, reinterpret_cast<unsigned char*>(actual.data()), N);
    if (mutate && cases == 3) actual[0] = L'?';
    const auto size = static_cast<std::size_t>(std::find(expected.begin(), expected.end(), 0) - expected.begin());
    const bool equal = ok ? result.status == JA2_TEXT_OK && result.length == size && actual == expected
                          : result.status == JA2_TEXT_INVALID && actual == sentinel;
    if (!equal) {
        std::fprintf(stderr, "FAIL fixed name width=%zu case=%u\n", N, cases);
        std::exit(1);
    }
    ++cases;
    if (ok) ++accepted;
    else ++rejected;
}

template <std::size_t N>
void series()
{
    std::array<std::uint16_t, N> wire{};
    for (unsigned word = 0; word <= 0xffff; ++word) {
        wire.fill('A');
        wire[N - 1] = word;
        compare(wire);
        wire[N - 2] = 0xd800;
        compare(wire);
        wire[N - 2] = word;
        wire[N - 1] = 0xdfff;
        compare(wire);
        wire[0] = 0;
        compare(wire);
        wire[0] = word;
        wire[1] = 0;
        compare(wire);
    }
    wire.fill('A');
    for (unsigned hi = 0xd800; hi <= 0xdbff; ++hi) {
        for (unsigned lo = 0xdc00; lo <= 0xdfff; ++lo) {
            wire[N - 2] = hi;
            wire[N - 1] = lo;
            compare(wire);
        }
    }
}
}

int main(int argc, char** argv)
{
    mutate = argc == 2 && std::strcmp(argv[1], "--mutate") == 0;
    if (argc != 1 && !mutate) return 2;
    series<10>();
    series<30>();
    std::printf("PASS fixed names cases=%u accepted=%u rejected=%u\n", cases, accepted, rejected);
}
