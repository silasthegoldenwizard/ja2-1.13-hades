#pragma once

#include <cstdint>

inline bool archive_insert(uint8_t code, const Ja2ArchiveBlock& block, const Ja2ArchiveInsert& result)
{
    if (block.count > 32) return false;
    uint32_t next = 0;
    for (uint32_t i = 0; i < block.count; ++i) {
        if (block.codes[i] == code)
            return result.found == 1 && result.id == block.ids[i];
        next = block.ids[i] + 1;
    }
    return result.found == 0 && result.id == next;
}
