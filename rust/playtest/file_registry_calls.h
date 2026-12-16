#pragma once
#include <cstring>
#include <map>
#include "ja2_file.h"

// FileMan holds its recursive lock across each call. Only compare pointer identities.
namespace file_registry {
using Records=std::map<uint32_t,Ja2FileEntry>;
inline Records& entries() {
    static Records all;
    return all;
}

inline bool same(Ja2FileEntry a, Ja2FileEntry b) {
    return a.context==b.context && a.operations==b.operations && a.write==b.write && a.last==b.last;
}

inline bool sound_search(size_t stem_len, size_t capacity, uint32_t step,
                         uint8_t found, Ja2FileSoundPlan result) {
    if (step > 3 || found > 1 || (step == 0 && found != 0))
        return false;

    uint32_t action = JA2_FILE_SOUND_STOP, next = 0;
    const char* tail = "\0\0\0";
    if (stem_len != 0 && capacity >= 5 && stem_len <= capacity - 5) {
        if (found != 0) {
            action = JA2_FILE_SOUND_HIT;
        } else if (step == 3) {
            action = JA2_FILE_SOUND_MISS;
            tail = ".wav";
        } else {
            const char* const tails[] = {".mp3", ".ogg", ".wav"};
            action = JA2_FILE_SOUND_PROBE;
            next = step + 1;
            tail = tails[step];
        }
    }
    return result.action == action && result.step == next &&
           std::memcmp(result.extension, tail, 4) == 0;
}

inline bool find(uint32_t op, uint8_t ready, uint64_t size, size_t length,
                 size_t capacity, Ja2FileFindPlan result) {
    if (ready > 1)
        return false;

    uint32_t action = JA2_FILE_FIND_KEEP, expected_size = 0;
    switch (op) {
    case JA2_FILE_FIND_FIRST:
    case JA2_FILE_FIND_NEXT:
        if (size != 0 || length != 0 || capacity != 0)
            return false;
        if (ready != 0)
            action = op == JA2_FILE_FIND_FIRST ? JA2_FILE_FIND_RESET_OPEN
                                               : JA2_FILE_FIND_ADVANCE;
        break;
    case JA2_FILE_FIND_ENTRY:
        if (ready != 1)
            return false;
        action = JA2_FILE_FIND_RESET;
        if (size <= UINT32_MAX && length < capacity) {
            action = JA2_FILE_FIND_COPY;
            expected_size = static_cast<uint32_t>(size);
        }
        break;
    default:
        return false;
    }
    return result.action == action && result.size == expected_size;
}

inline bool query(uint32_t id, uint32_t op, uint8_t has_dest,
                  uint32_t distance, uint8_t how, Ja2FileQueryPlan result) {
    if (op < JA2_FILE_QUERY_SEEK || op > JA2_FILE_QUERY_LINE || has_dest > 1 ||
        (op != JA2_FILE_QUERY_LINE && has_dest != 0) ||
        (op != JA2_FILE_QUERY_SEEK && (how != 0 || distance != 0)))
        return false;

    const auto it = entries().find(id);
    if (it == entries().end() ||
        (op == JA2_FILE_QUERY_LINE && (!has_dest || it->second.write)))
        return result.action == JA2_FILE_QUERY_RETURN && same(result.entry, {}) &&
               result.origin == 0 &&
               result.value == (op == JA2_FILE_QUERY_POSITION ? -1 : 0);

    int64_t value = 0;
    uint32_t origin = 0;
    if (op == JA2_FILE_QUERY_SEEK) {
        value = distance;
        if (distance > static_cast<uint32_t>(INT32_MAX))
            value -= int64_t{UINT32_MAX} + 1;

        origin = JA2_FILE_ORIGIN_CURRENT;
        if (how == 1u) {
            origin = JA2_FILE_ORIGIN_BEGIN;
        } else if (how == 2u) {
            origin = JA2_FILE_ORIGIN_END;
            if (value > 0) value = -value;
        }
    }
    return result.action == op && same(result.entry, it->second) &&
           result.value == value && result.origin == origin;
}

inline bool query_result(uint32_t action, uint64_t position, uint64_t size,
                         Ja2FileQueryResult result) {
    switch (action) {
    case JA2_FILE_QUERY_POSITION:
        return size == 0 && result.read_line == 0 &&
               result.value == (position > INT32_MAX ? -1 : static_cast<int64_t>(position));
    case JA2_FILE_QUERY_SIZE:
        return position == 0 && result.read_line == 0 &&
               result.value == (size > UINT32_MAX ? 0 : static_cast<int64_t>(size));
    case JA2_FILE_QUERY_EOF:
        return result.read_line == 0 && result.value == (position >= size);
    case JA2_FILE_QUERY_LINE:
        return result.value == 0 && result.read_line == (position < size);
    default:
        return false;
    }
}

inline bool plan(uint32_t id, bool write, bool buffer, uint32_t bytes, Ja2FileIoPlan result) {
    const auto found = entries().find(id);
    if (found == entries().end() || bool(found->second.write) != write || (bytes && !buffer))
        return result.action == JA2_FILE_IO_DENIED && same(result.entry, {});
    if (!bytes) return result.action == JA2_FILE_IO_EMPTY && same(result.entry, {});
    return result.action == (write ? JA2_FILE_IO_WRITE : JA2_FILE_IO_READ) &&
           same(result.entry, found->second);
}

inline bool finish(uint32_t bytes, size_t actual, Ja2FileIoResult result) {
    if (actual > bytes) return result.status == JA2_FILE_IO_EXCESS && !result.count;
    return result.count == actual &&
           result.status == (actual == bytes ? JA2_FILE_IO_EXACT : JA2_FILE_IO_SHORT);
}

struct Opening {
    uint64_t counter = 1;
    uint32_t probe_options = 0;
    bool pending = false;
};

inline Opening& opening_state() {
    static Opening state;
    return state;
}

inline bool opening(uint32_t options, uint64_t next, uint8_t profile,
                    uint32_t observed) {
    auto& state = opening_state();

    if (next != state.counter || profile > 2 || (profile == 1 && !state.pending)) return false;
    if (state.pending &&
        (options != state.probe_options || profile > 1))
        return false;

    uint32_t expected = JA2_FILE_OPEN_DENIED;
    if (next < UINT32_MAX && (options & 3)) {
        if (options & 2) {
            expected = JA2_FILE_OPEN_FIRST_WRITABLE;
        } else {
            switch (profile) {
                case 0: expected = JA2_FILE_OPEN_TOPMOST_READ; break;
                case 1: expected = JA2_FILE_OPEN_NAMED_READ; break;
                case 2: expected = JA2_FILE_OPEN_PROBE; break;
                default: return false;
            }
        }
    }

    state.pending = expected == JA2_FILE_OPEN_PROBE;
    if (state.pending) {
        state.probe_options = options;
    }
    return observed == expected;
}

inline bool publish(uint64_t next, void* context, const void* operations,
                    uint8_t write, Ja2FilePublication observed) {
    auto& state = opening_state();
    auto& all = entries();

    if (state.pending || next != state.counter || write > 1) return false;

    uint32_t id = 0;
    uint32_t status = JA2_FILE_MISSING;
    if (context && operations) {
        id = static_cast<uint32_t>(state.counter);
        ++state.counter;
        const bool inserted =
            all.emplace(id, Ja2FileEntry{context, operations, write, 0}).second;
        status = inserted ? JA2_FILE_INSERTED : JA2_FILE_DUPLICATE;
    }
    return observed.next == state.counter && observed.id == id &&
           observed.status == status;
}

inline bool contains(void* context) {
    for(const auto& item:entries()) if(item.second.context==context) return true;
    return false;
}

inline bool remove(uint32_t id,Ja2FileEntry result) {
    auto& all=entries();
    const auto it=all.find(id);
    if(it==all.end()) return same(result,{});
    auto expected=it->second;
    all.erase(it);
    expected.last=!contains(expected.context);
    return same(result,expected);
}

inline size_t invalidate(void* context) {
    auto& all=entries();
    const auto before=all.size();
    for(auto it=all.begin();it!=all.end();) {
        if(it->second.context==context) it=all.erase(it);
        else ++it;
    }
    return before-all.size();
}

inline bool pop(Ja2FileEntry result) {
    if(entries().empty()) return same(result,{});
    auto expected=entries().begin()->second;
    invalidate(expected.context);
    expected.last=1;
    return same(result,expected);
}
}
