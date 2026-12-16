// bink_check.h — include in the single fake-test translation unit.
#pragma once
#include "bink_verify.h"
#include <cstddef>
#include <stdexcept>
#include <string>

extern "C" decltype(ja2_platform_bink_slot) __real_ja2_platform_bink_slot;
extern "C" decltype(ja2_platform_bink_read) __real_ja2_platform_bink_read;
extern "C" decltype(ja2_platform_bink_start) __real_ja2_platform_bink_start;
extern "C" decltype(ja2_platform_bink_poll) __real_ja2_platform_bink_poll;

namespace bink_check {
enum class Mutation {
    None, Slot, Stall, DecoderError, Top, Flags, Draw, TickValue, AdvanceValue, Frame
};

static Mutation mutation = Mutation::None;

struct ScopedMutation {
    Mutation saved;
    explicit ScopedMutation(Mutation next) : saved(mutation) { mutation = next; }
    ~ScopedMutation() { mutation = saved; }
};

} // namespace bink_check

extern "C" std::uint8_t __wrap_ja2_platform_bink_slot(std::uint8_t open) {
    const auto out = __real_ja2_platform_bink_slot(open);
    if (!platform_calls::binkSlot(open, out)) throw std::runtime_error("bink_slot");
    return bink_check::mutation == bink_check::Mutation::Slot && out == 0 ? 1 : out;
}

extern "C" BinkRead __wrap_ja2_platform_bink_read(
    std::uint8_t has_frame, std::uint8_t eof, std::uint8_t error) {
    const auto out = __real_ja2_platform_bink_read(has_frame, eof, error);
    if (!platform_calls::binkRead(has_frame, eof, error, out))
        throw std::runtime_error("bink_read");
    if (out == BinkRead_Ready) {
        if (bink_check::mutation == bink_check::Mutation::Stall) return BinkRead_Stalled;
        if (bink_check::mutation == bink_check::Mutation::DecoderError)
            return BinkRead_DecoderError;
    }
    return out;
}

extern "C" BinkStart __wrap_ja2_platform_bink_start(
    std::uint32_t flags, std::uint32_t top, std::uint32_t screen_height,
    std::uint32_t video_height) {
    auto out = __real_ja2_platform_bink_start(flags, top, screen_height, video_height);
    if (!platform_calls::binkStart(flags, top, screen_height, video_height, out))
        throw std::runtime_error("bink_start");
    if (bink_check::mutation == bink_check::Mutation::Top) out.top = 23;
    if (bink_check::mutation == bink_check::Mutation::Flags)
        out.add_flags = BINK_FLIC_PLAYING | BINK_FLIC_LOOP;
    return out;
}

extern "C" BinkStep __wrap_ja2_platform_bink_poll(
    std::uint8_t previous, std::uint8_t result, BinkState state) {
    auto out = __real_ja2_platform_bink_poll(previous, result, state);
    if (!platform_calls::binkPoll(previous, result, state, out))
        throw std::runtime_error("bink_poll");
    using bink_check::Mutation;
    const auto mode = bink_check::mutation;
    if (out.action == BinkAction_Draw && mode == Mutation::Draw)
        out.action = BinkAction_Wait;
    if (out.action == BinkAction_Tick && mode == Mutation::TickValue) out.value = 5;
    if (out.action == BinkAction_Advance) {
        if (mode == Mutation::AdvanceValue) out.value = 50;
        if (mode == Mutation::Frame) out.frame = 7;
    }
    return out;
}

namespace bink_check {

static void abi() {
    using namespace platform_calls;
    const auto test = [&](bool ok, const std::string& message) {
        check(ok, message);
    };

    test(sizeof(BinkRead) == 1 && sizeof(BinkAction) == 1 &&
             BinkRead_Ready == 0 && BinkRead_DecoderError == 1 && BinkRead_Stalled == 2,
         "Bink enum ABI");
    constexpr BinkAction actions[] = {
        BinkAction_Begin, BinkAction_Idle, BinkAction_Active, BinkAction_Inspect,
        BinkAction_Forget, BinkAction_AudioError, BinkAction_Tick, BinkAction_Wait,
        BinkAction_Close, BinkAction_Stop, BinkAction_Rewind, BinkAction_RewindError,
        BinkAction_Reset, BinkAction_ReadLoop, BinkAction_StartSound, BinkAction_Draw,
        BinkAction_Advance, BinkAction_ReadNext
    };
    constexpr unsigned action_count = sizeof(actions) / sizeof(actions[0]);
    for (unsigned i = 0; i < action_count; ++i)
        test(static_cast<unsigned>(actions[i]) == i, "BinkAction ordinal");

    test(sizeof(BinkStart) == 8 && alignof(BinkStart) == alignof(std::uint32_t) &&
             offsetof(BinkStart, top) == 0 && offsetof(BinkStart, add_flags) == 4,
         "BinkStart layout");
    test(sizeof(BinkState) == 56 && alignof(BinkState) == alignof(std::uint64_t) &&
             offsetof(BinkState, elapsed_ms) == 0 && offsetof(BinkState, end_ms) == 8 &&
             offsetof(BinkState, time_ms) == 16 && offsetof(BinkState, duration_ms) == 24 &&
             offsetof(BinkState, now) == 32 && offsetof(BinkState, previous) == 36 &&
             offsetof(BinkState, frame) == 40 && offsetof(BinkState, flags) == 44 &&
             offsetof(BinkState, anchored) == 48 && offsetof(BinkState, has_frame) == 49 &&
             offsetof(BinkState, eof) == 50 && offsetof(BinkState, has_sound) == 51 &&
             offsetof(BinkState, reserved) == 52 && sizeof(BinkState{}.reserved) == 4,
         "BinkState layout");
    test(sizeof(BinkStep) == 16 && alignof(BinkStep) == alignof(std::uint64_t) &&
             offsetof(BinkStep, value) == 0 && offsetof(BinkStep, frame) == 8 &&
             offsetof(BinkStep, action) == 12 && offsetof(BinkStep, reserved) == 13 &&
             sizeof(BinkStep{}.reserved) == 3,
         "BinkStep layout");

    const std::string slot_msg = "slot ABI", read_msg = "read ABI",
                      start_msg = "start ABI", poll_msg = "poll ABI";
    for (unsigned i = 0; i < 256; ++i) {
        const auto open = static_cast<std::uint8_t>(i);
        test(binkSlot(open, __real_ja2_platform_bink_slot(open)), slot_msg);
    }
    constexpr std::uint8_t masks[] = {0, 1, 255};
    for (auto frame : masks)
        for (auto eof : masks)
            for (auto error : masks)
                test(binkRead(frame, eof, error,
                              __real_ja2_platform_bink_read(frame, eof, error)), read_msg);

    constexpr std::uint32_t hi32 = UINT32_MAX;
    constexpr std::uint64_t hi64 = UINT64_MAX;
    constexpr std::uint32_t coords[] = {0, 1, 4, 9, 10, 0x80000000u, hi32 - 1, hi32};
    for (std::uint32_t noise : {0u, 0xffffffe0u})
        for (std::uint32_t low = 0; low < 32; ++low)
            for (auto top : coords)
                for (auto screen : coords)
                    for (auto video : coords) {
                        const auto flags = noise | low;
                        test(binkStart(flags, top, screen, video,
                                       __real_ja2_platform_bink_start(flags, top, screen, video)),
                             start_msg);
                    }

    struct Times {
        std::uint64_t elapsed, end, time, duration;
        std::uint32_t now, previous, frame;
    };
    constexpr Times times[] = {
        {0, 0, 0, 0, 0, 0, 0},
        {0, 1, 1, 1, 0, hi32, hi32},
        {1, 0, 2, 3, hi32, 0, 1},
        {1, 2, 0, 3, 1, 2, 2},
        {1, 1, 2, 0, hi32, hi32, hi32 - 1},
        {1, 2, 1, 1, 0, hi32 - 1, 0},
        {2, 1, 2, 1, 0x80000000u, 0, 3},
        {hi64, hi64, hi64, 1, 0, hi32, hi32},
        {hi64 - 1, hi64, hi64 - 2, 4, 0, hi32 - 2, hi32 - 1},
        {0, hi64, 1, hi64, 1, 0, 1},
        {hi64, 0, 0, hi64, 0, 1, 0},
        {hi64 - 1, hi64 - 2, hi64, hi64, hi32, 0, hi32}
    };
    const auto snapshot = [](const Times& t, unsigned flags, unsigned bits, bool noisy) {
        const auto byte = [=](unsigned bit) -> std::uint8_t {
            return bits & bit ? (noisy ? 255 : 1) : 0;
        };
        return BinkState{t.elapsed, t.end, t.time, t.duration, t.now, t.previous, t.frame,
                         static_cast<std::uint32_t>((flags << 1) |
                                                    (noisy ? 0x80000011u : 0u)),
                         byte(1), byte(2), byte(4), byte(8),
                         {static_cast<std::uint8_t>(noisy ? 255 : 0), 0, 0, 0}};
    };
    const auto poll = [&](std::uint8_t previous, std::uint8_t result, const BinkState& s) {
        test(binkPoll(previous, result, s, __real_ja2_platform_bink_poll(previous, result, s)),
             poll_msg);
    };

    // Exhaust all raw inputs, then cross all snapshot branches for defined actions.
    unsigned i = 0;
    for (const auto& t : times) {
        const auto s = snapshot(t, i % 8, i % 2 ? 15 : 0, i % 2 != 0);
        ++i;
        for (unsigned p = 0; p < 256; ++p)
            for (unsigned r = 0; r < 256; ++r)
                poll(static_cast<std::uint8_t>(p), static_cast<std::uint8_t>(r), s);
    }
    constexpr std::uint8_t results[] = {0, 1, 2, 3, 4, 5, 255};
    for (const auto& t : times)
        for (unsigned flags = 0; flags < 8; ++flags)
            for (unsigned bits = 0; bits < 16; ++bits)
                for (bool noisy : {false, true}) {
                    const auto s = snapshot(t, flags, bits, noisy);
                    for (auto action : actions)
                        for (auto result : results)
                            poll(static_cast<std::uint8_t>(action), result, s);
                }

    const std::string negative = "verifier accepted a mutated field";
    test(!binkSlot(0xf1, 0) && !binkSlot(0xf1, 4), negative);
    test(!binkRead(255, 1, 255, BinkRead_Ready) &&
         !binkRead(0, 0, 0, BinkRead_Ready) &&
         !binkRead(0, 255, 0, BinkRead_Stalled), negative);
    test(!binkStart(0x18, 9, hi32, 0, {0x7ffffffeu, 0x0au}), negative);
    test(!binkStart(0x18, 9, hi32, 0, {0x7fffffffu, 0x0eu}), negative);

    BinkState s{};
    s.time_ms = hi64 - 1;
    s.duration_ms = 4;
    s.frame = hi32;
    const BinkStep advance{2, 0, BinkAction_Advance, {}};
    test(binkPoll(BinkAction_Draw, 255, s, advance), "verifier wrapping advance");
    const auto reject = [&](BinkStep step) {
        test(!binkPoll(BinkAction_Draw, 255, s, step), negative);
    };
    auto bad = advance;
    bad.action = BinkAction_Wait;
    reject(bad);
    bad = advance;
    ++bad.value;
    reject(bad);
    bad = advance;
    ++bad.frame;
    reject(bad);
    for (std::size_t j = 0; j < sizeof(advance.reserved); ++j) {
        bad = advance;
        bad.reserved[j] = 1;
        reject(bad);
    }
    test(!binkPoll(255, 255, s, {0, 0, BinkAction_Wait, {}}), negative);
    test(!binkPoll(255, 255, s, {1, 0, BinkAction_Idle, {}}), negative);
}

static void dispatch() {
    const auto test = [&](bool ok, const std::string& message) {
        check(ok, message);
    };
    const auto reset = [] {
        BinkInitialize(nullptr, 20, 10);
        scripts["m"] = Script{};
        drawOK = true;
        effects.clear();
    };
    const auto play = [&] {
        auto* f = BinkPlayFlic("m", 2, 9, BINK_FLIC_CENTER_VERTICAL | BINK_FLIC_AUTOCLOSE);
        test(f != nullptr, "dispatch movie opened");
        return f;
    };

    reset();
    auto* first = BinkOpenFlic("m");
    auto* second = BinkGetFreeFlic();
    test(first && second && first != second, "distinct baseline slots");
    reset();
    test(BinkGetFreeFlic() == first, "baseline free slot");
    {
        ScopedMutation change(Mutation::Slot);
        test(BinkOpenFlic("m") == second && !(first->uiFlags & BINK_FLIC_OPEN),
             "consumer uses returned slot index");
    }

    reset();
    test(BinkOpenFlic("m") != nullptr, "baseline Ready permits open");
    reset();
    {
        ScopedMutation change(Mutation::Stall);
        test(BinkOpenFlic("m") == nullptr, "consumer rejects Stalled");
        test(std::string(NativeBinkLastError()) == "Movie decoder made no progress",
             "consumer reports stall");
    }
    reset();
    {
        ScopedMutation change(Mutation::DecoderError);
        test(BinkOpenFlic("m") == nullptr, "consumer rejects DecoderError despite a frame");
    }

    constexpr auto auto_flags = BINK_FLIC_OPEN | BINK_FLIC_PLAYING | BINK_FLIC_AUTOCLOSE;
    reset();
    auto* f = play();
    test(f->uiTop == 3 && f->uiLeft == 2 && f->uiFlags == auto_flags, "baseline start");
    reset();
    {
        ScopedMutation change(Mutation::Top);
        f = play();
        test(f->uiTop == 23 && f->uiLeft == 2 && f->uiFlags == auto_flags,
             "consumer uses returned top");
    }
    reset();
    {
        ScopedMutation change(Mutation::Flags);
        f = play();
        test(f->uiTop == 3 &&
                 f->uiFlags == (BINK_FLIC_OPEN | BINK_FLIC_PLAYING | BINK_FLIC_LOOP),
             "consumer ORs returned add_flags");
    }

    reset();
    f = play();
    {
        ScopedMutation change(Mutation::Draw);
        test(NativeBinkPollAt(0) && f->uiFrame == 0 && (f->uiFlags & BINK_FLIC_PLAYING),
             "Wait replaces Draw without advancing");
    }
    test(NativeBinkPollAt(0) && f->uiFrame == 1, "unmutated Draw advances");
    NativeBinkPollAt(1);
    test(!(f->uiFlags & BINK_FLIC_OPEN), "baseline end time closes at 1");

    reset();
    scripts["m"].passes = {{F(5, 1), E}};
    f = play();
    test(NativeBinkPollAt(0) && f->uiFrame == 0, "future frame waits");
    {
        ScopedMutation change(Mutation::TickValue);
        test(NativeBinkPollAt(0) && f->uiFrame == 1, "consumer stores Tick elapsed value");
    }

    reset();
    f = play();
    {
        ScopedMutation change(Mutation::AdvanceValue);
        test(NativeBinkPollAt(0) && f->uiFrame == 1, "first frame for changed end");
    }
    test(NativeBinkPollAt(1) && (f->uiFlags & BINK_FLIC_OPEN), "end delayed");
    test(NativeBinkPollAt(50) && !f->uiFlags, "changed end honored");

    reset();
    f = play();
    {
        ScopedMutation change(Mutation::Frame);
        test(NativeBinkPollAt(0) && f->uiFrame == 7, "changed frame number");
    }
    BinkShutdownVideo();
}
} // namespace bink_check
