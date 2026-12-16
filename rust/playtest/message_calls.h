#pragma once

#include <array>
#include <cstdint>
#include <cstring>

namespace message_calls {
struct Cycle {
    std::array<std::array<std::uint8_t, 28>, 256> rows{};
    unsigned count = 0;
    unsigned saved = 0;
    bool hasSave = false;
    bool active = false;
    bool reading = false;
    bool failed = false;

    void begin(bool load) {
        failed |= active;
        active = true;
        reading = load;
        count = 0;
    }

    void observe(bool load, const std::uint8_t (&bytes)[28]) {
        if (!active || load != reading || count >= rows.size()) {
            failed = true;
            return;
        }
        auto& row = rows[count++];
        if (!load) std::memcpy(row.data(), bytes, row.size());
        else if (hasSave && (count > saved || std::memcmp(row.data(), bytes, row.size()))) failed = true;
    }

    unsigned finish() {
        failed |= !active;
        active = false;
        if (!reading) {
            saved = count;
            hasSave = true;
        } else if (hasSave && count != saved) {
            failed = true;
        }
        return failed ? 257 : count;
    }
};

inline thread_local Cycle current;
}
