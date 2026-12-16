#pragma once

#include <algorithm>
#include <cstddef>
#include <cstdint>
#include <vector>

namespace letter_calls {
static std::vector<Ja2LetterText> rows;

inline bool add(const Ja2LetterText& line, uint32_t result)
{
    if (!result || line.units[639] != 0) return false;
    rows.push_back(line);
    return result == rows.size();
}

inline bool get(uint32_t handle, const Ja2LetterRow& result)
{
    if (!handle || handle > rows.size() || result.valid != 1) return false;
    const auto& text = rows[handle - 1];
    return result.next == (handle == rows.size() ? 0 : handle + 1) &&
           std::equal(text.units, text.units + 640, result.text.units);
}

inline uint16_t lines(uint8_t version, uint16_t length)
{
    if (version == 1 || version == 18) return length;
    if (version) return 0;
    if (length >= 165 && length <= 168) return 2;
    if (length >= 170 && length <= 254) return 2;
    return length;
}

inline bool plan(uint8_t version, uint16_t length, const Ja2MailPlan& result)
{
    return result.supported == (version == 0 || version == 1 || version == 18) &&
           result.count == lines(version, length);
}

inline bool line(uint8_t version, uint16_t length, uint16_t offset, uint16_t index,
                 const Ja2MailLine& result)
{
    if (index >= lines(version, length)) return false;
    if (version == 18) return result.kind == 2 && result.slot == index && !result.seek;
    if (result.seek != (uint32_t(offset) + index) * 640) return false;
    if (!version && index == 1 && length >= 165 && length <= 168)
        return result.kind == 3 && result.slot == length - 165;
    if (!version && length >= 170 && length <= 177) {
        const unsigned slots[] = {1, 3, 5, 7, 9, 11, 13, 15};
        return index ? result.kind == 5 && result.slot == slots[length - 170] :
                       result.kind == 4 && !result.slot;
    }
    return result.kind == 1 && !result.slot;
}

struct Boundary { uint32_t first, last; };
static std::vector<Boundary> pages;

inline bool append_page(int32_t index, uint32_t first, uint32_t last, uint8_t result)
{
    if (result != 1 || index != static_cast<int32_t>(pages.size()) || index >= 99 ||
        !first || first > rows.size() || last > rows.size() || (last && last < first)) return false;
    pages.push_back({first, last == first ? 0u : last});
    return true;
}

inline bool page(int32_t index, const Ja2FolioPage& result)
{
    if (index < 0 || static_cast<std::size_t>(index) >= pages.size())
        return !result.first && !result.last && !result.following;
    const auto& expected = pages[index];
    return result.first == expected.first && result.last == expected.last &&
           result.following == (static_cast<std::size_t>(index) + 1 < pages.size());
}

inline bool clear(uint32_t result)
{
    const bool match = result == rows.size();
    pages.clear();
    std::vector<Ja2LetterText>().swap(rows);
    return match;
}

inline bool layout(int32_t measured, uint16_t font, uint16_t minimum, int32_t limit,
                   const Ja2LetterLayout& result)
{
    if (measured < 0 || !font || limit < 0) return false;
    const int64_t body = std::max<int64_t>(measured, static_cast<int64_t>(minimum) * font);
    const int64_t total = std::min<int64_t>(body, limit) + 10;
    return result.total == total && result.single == (total < limit) &&
           result.top == std::max(0, (261 - measured) / 2);
}
}
