#pragma once

#include <algorithm>
#include <cstdint>
#include <vector>

namespace shelf_calls {
static std::vector<Ja2ShelfItem> entries;

inline bool push(const Ja2ShelfItem& item, uint64_t count)
{
    if (!item.name[0] || item.name[16] || item.path[128] || item.code < 100 || item.code > 199 ||
        item.font > 25 || count != entries.size() + 1) return false;
    entries.push_back(item);
    return true;
}

inline bool find(uint8_t code, const Ja2ShelfItem& item)
{
    const Ja2ShelfItem none{};
    const auto* expected = &none;
    for (const auto& entry : entries) {
        if (entry.code != code) continue;
        expected = &entry;
        break;
    }
    return std::equal(item.name, item.name + 17, expected->name) &&
           std::equal(item.path, item.path + 129, expected->path) &&
           item.code == expected->code && item.at_init == expected->at_init &&
           item.font == expected->font && item.color == expected->color && item.background == expected->background;
}

inline bool initial(uint64_t start, const Ja2ShelfInitial& result)
{
    for (auto i = start; i < entries.size(); ++i)
        if (entries[i].at_init) return result.next == i + 1 && result.code == entries[i].code;
    return !result.next && !result.code;
}

inline bool clear(uint64_t count)
{
    const bool match = count == entries.size();
    entries.clear();
    return match;
}
}
