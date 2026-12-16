#pragma once

#include <algorithm>
#include <cstdint>
#include <vector>

namespace document_calls {
static std::vector<std::vector<int32_t>> rows;
static std::vector<int32_t> pending;

inline bool add(const Ja2DocumentBlock& block, uint32_t result)
{
    if (block.len > 256 || block.more > 1 || (block.more && block.len != 256) ||
        result != rows.size() + 1 || std::find(block.units, block.units + block.len, 0) != block.units + block.len)
        return false;
    pending.insert(pending.end(), block.units, block.units + block.len);
    if (!block.more) {
        rows.emplace_back();
        rows.back().swap(pending);
    }
    return true;
}

inline bool read(uint32_t handle, uint64_t offset, const Ja2DocumentBlock& result)
{
    if (!handle || handle > rows.size() || offset % 256) return false;
    const auto& row = rows[handle - 1];
    if (offset >= row.size() && (offset || !row.empty())) return false;
    const auto length = std::min<std::size_t>(256, row.size() - offset);
    if (result.len != length || result.more != (offset + length < row.size())) return false;
    for (unsigned i = 0; i != 256; ++i)
        if (result.units[i] != (i < length ? row[offset + i] : 0)) return false;
    return true;
}

inline bool clear(uint32_t result)
{
    const bool match = pending.empty() && result == rows.size();
    pending.clear();
    rows.clear();
    return match;
}
}
