#pragma once
#include "decode_verify.h"

#include <array>
#include <cstring>
#include <initializer_list>
#include <iostream>
#include <stdexcept>
#include <string>
#include <vector>

extern "C" {
decltype(ja2_audio_decode_frame) __real_ja2_audio_decode_frame;
decltype(ja2_audio_decode_limit) __real_ja2_audio_decode_limit;
decltype(ja2_audio_decode_pcm) __real_ja2_audio_decode_pcm;
decltype(ja2_audio_decode_step) __real_ja2_audio_decode_step;
decltype(ja2_audio_decode_read) __real_ja2_audio_decode_read;
}

namespace decode_test {
using decode_check::I;
using decode_check::U;
using decode_check::Z;

inline void require(bool ok, const char* message) {
    if (!ok) throw std::runtime_error(message);
}

enum Kind { Frame, Limit, Pcm, Step, Read };
using Args = std::array<std::uint64_t, 7>;

struct Event {
    Kind kind;
    Args args;
    bool change = false;
};

struct Trace {
    Z& checks;
    std::vector<Event> events;
    Z next = 0;
    std::array<float, 4> prefix{};
    bool captured = false;
};

inline Trace* trace = nullptr;

struct Bind {
    explicit Bind(Trace& t) {
        require(!trace, "Dispatch verschachtelt");
        trace = &t;
    }
    ~Bind() { trace = nullptr; }
    Bind(const Bind&) = delete;
    Bind& operator=(const Bind&) = delete;
};

inline std::uint64_t arg(I n) { return static_cast<std::uint64_t>(n); }

inline bool observed(bool valid, const char* message, Kind kind, Args args) {
    require(valid, message);
    if (!trace) return false;
    require(trace->next < trace->events.size(), "Zusätzlicher Dispatch-Aufruf");
    const auto& event = trace->events[trace->next];
    require(event.kind == kind, "Falsche Dispatch-Reihenfolge");
    require(event.args == args, "Falsche Dispatch-Eingaben");
    ++trace->next;
    ++trace->checks;
    return event.change;
}
}

extern "C" {
std::uint32_t __wrap_ja2_audio_decode_frame(
    std::int32_t n, std::int32_t rate, std::int32_t channels, std::int32_t format,
    std::uint32_t flags, std::int32_t input_rate, std::int32_t input_format) {
    using namespace decode_test;
    const U actual = __real_ja2_audio_decode_frame(n, rate, channels, format, flags,
                                                  input_rate, input_format);
    const bool valid = decode_check::frame(n, rate, channels, format, flags,
                                           input_rate, input_format, actual);
    if (observed(valid, "Frame-ABI falsch", Frame,
                 {arg(n), arg(rate), arg(channels), arg(format), flags,
                  arg(input_rate), arg(input_format)})) return 0;
    return actual;
}

std::uint32_t __wrap_ja2_audio_decode_limit(std::int32_t required, std::uint32_t drain) {
    using namespace decode_test;
    const U actual = __real_ja2_audio_decode_limit(required, drain);
    if (observed(decode_check::limit(required, drain, actual), "Limit-ABI falsch",
                 Limit, {arg(required), drain})) return 0;
    return actual;
}

std::uint32_t __wrap_ja2_audio_decode_pcm(const float* data, std::size_t samples,
                                         std::size_t frames) {
    using namespace decode_test;
    const U actual = __real_ja2_audio_decode_pcm(data, samples, frames);
    const bool change = observed(decode_check::pcm(data, samples, frames, actual),
                                 "PCM-ABI falsch", Pcm, {samples, frames});
    if (trace && actual == 1 && frames >= 2) {
        std::memcpy(trace->prefix.data(), data, trace->prefix.size() * sizeof(float));
        trace->captured = true;
    }
    return change ? 0u : actual;
}

Ja2AudioDecodeStep __wrap_ja2_audio_decode_step(
    std::uint32_t previous, std::uint32_t status, std::uint32_t flags,
    std::uint32_t work, std::int32_t packet_bytes, std::int32_t packet_stream,
    std::int32_t stream) {
    using namespace decode_test;
    const auto actual = __real_ja2_audio_decode_step(previous, status, flags, work,
                                                     packet_bytes, packet_stream, stream);
    const bool valid = decode_check::step(previous, status, flags, work, packet_bytes,
                                          packet_stream, stream, actual);
    if (observed(valid, "Step-ABI falsch", Step,
                 {previous, status, flags, work, arg(packet_bytes), arg(packet_stream),
                  arg(stream)})) return {14, actual.work};
    return actual;
}

Ja2AudioReadStep __wrap_ja2_audio_decode_read(
    std::uint32_t capacity, std::uint32_t written, std::size_t position,
    std::size_t frames, std::uint32_t flags) {
    using namespace decode_test;
    const auto actual = __real_ja2_audio_decode_read(capacity, written, position, frames,
                                                     flags);
    if (observed(decode_check::read(capacity, written, position, frames, flags, actual),
                 "Read-ABI falsch", Read, {capacity, written, position, frames, flags}))
        return {4, 0};
    return actual;
}
}

namespace decode_test {
inline Z abi() {
    Z checks = 0;
    const auto test = [&](bool ok, const char* message) {
        require(ok, message);
        ++checks;
    };
    constexpr I imin = std::numeric_limits<I>::min();
    constexpr I imax = std::numeric_limits<I>::max();
    constexpr U umax = std::numeric_limits<U>::max();
    constexpr Z zmax = std::numeric_limits<Z>::max();

    for (I n : {imin, -1, 0, 1, 2, 32767, 32768, 32769, imax})
    for (I rate : {imin, 0, 7999, 8000, 48000, 192000, 192001, imax})
    for (I channels : {-1, 0, 1, 2, 7, 8, 9, imax})
    for (I format : {-1, 0, 3, 8, imax})
    for (U flags : {0u, 1u, 2u, 3u, 4u, umax})
    for (I input_rate : {0, rate, 44100})
    for (I input_format : {-1, format, 8}) {
        const U actual = __real_ja2_audio_decode_frame(n, rate, channels, format, flags,
                                                       input_rate, input_format);
        test(decode_check::frame(n, rate, channels, format, flags, input_rate,
                                 input_format, actual), "Frame-Matrix falsch");
    }

    for (I required : {imin, -129, -1, 0, 1, 127, 128, 129, 65535, 65536, 65537, imax})
    for (U drain : {0u, 1u, 2u, 3u, umax})
        test(decode_check::limit(required, drain, __real_ja2_audio_decode_limit(
                                    required, drain)), "Limit-Matrix falsch");

    std::vector<float> data(131072, -0.25f);
    const auto test_pcm = [&](const float* p, Z samples, Z frames) {
        test(decode_check::pcm(p, samples, frames, __real_ja2_audio_decode_pcm(
                                  p, samples, frames)), "PCM-Matrix falsch");
    };
    for (Z samples : std::initializer_list<Z>{0, 1, 2, 3, 4, 5, 6, 131070, 131071,
                                             131072, 131073, 131074, zmax})
    for (Z frames : std::initializer_list<Z>{0, 1, 2, samples / 2, samples / 2 + 1, zmax}) {
        test_pcm(data.data(), samples, frames);
        test_pcm(nullptr, samples, frames);
    }
    const auto* raw = reinterpret_cast<const unsigned char*>(data.data());
    const auto* misaligned = reinterpret_cast<const float*>(raw + 1);
    const auto top = std::numeric_limits<std::uintptr_t>::max();
    const auto* overflowing = reinterpret_cast<const float*>(top - top % alignof(float));
    for (Z frames : {Z{0}, Z{1}}) {
        test_pcm(misaligned, 2, frames);
        test_pcm(overflowing, 2, frames);
    }

    for (float bad : {std::numeric_limits<float>::infinity(),
                      -std::numeric_limits<float>::infinity(),
                      std::numeric_limits<float>::quiet_NaN()})
    for (Z index : std::initializer_list<Z>{0, 1, 2, 3, 131070, 131071}) {
        data[index] = bad;
        test_pcm(data.data(), data.size(), 0);
        test_pcm(data.data(), data.size(), index / 2);
        test_pcm(data.data(), data.size(), index / 2 + 1);
        test_pcm(data.data(), data.size(), data.size() / 2);
        data[index] = -0.25f;
    }

    const auto test_step = [&](U p, U s, U f, U w, I n, I ps, I stream) {
        const auto actual = __real_ja2_audio_decode_step(p, s, f, w, n, ps, stream);
        test(decode_check::step(p, s, f, w, n, ps, stream, actual), "Step-Matrix falsch");
    };
    for (U p : {0u, 1u, 2u, 3u, 4u, 5u, 6u, 7u, 8u, 9u, 10u, 11u, 12u, 23u, umax})
    for (U s : {0u, 1u, 2u, 3u, 4u, umax})
    for (U f = 0; f <= 128; ++f)
    for (U w : {0u, 1u, 65534u, 65535u, 65536u, 65537u, umax})
        test_step(p, s, f, w, 0, 0, 0);
    test_step(0, 0, umax, 0, 0, 0, 0);

    constexpr I audio = 2 * 1024 * 1024;
    constexpr I foreign = 32 * 1024 * 1024;
    for (I n : {imin, -1, 0, 1, audio - 1, audio, audio + 1,
                foreign - 1, foreign, foreign + 1, imax})
    for (I ps : {imin, -1, 0, 1, imax})
    for (I stream : {-1, 0, 1, imax})
    for (U s : {0u, 1u, 2u, 3u})
    for (U f : {0u, 64u, 127u})
        test_step(8, s, f, 65536, n, ps, stream);

    for (U capacity : {0u, 1u, 2u, 16383u, 16384u, 16385u, umax})
    for (U written : {0u, 1u, 2u, 16383u, 16384u, capacity, umax})
    for (Z frames : std::initializer_list<Z>{0, 1, 2, 16384, 65535, 65536, 65537, zmax})
    for (Z position : std::initializer_list<Z>{0, 1, 2, 16383, 65535, frames, zmax})
    for (U flags : {0u, 1u, 2u, 3u, 4u, 5u, 6u, 7u, 8u, 9u, 10u, 11u,
                    12u, 13u, 14u, 15u, 16u, umax}) {
        const auto actual = __real_ja2_audio_decode_read(capacity, written, position,
                                                         frames, flags);
        test(decode_check::read(capacity, written, position, frames, flags, actual),
             "Read-Matrix falsch");
    }
    return checks;
}

enum class Change { None, Frame, Limit, Pcm, Step, Read };

inline void dispatch_case(Z& checks, Change change) {
    Fixture f(nullptr);
    Trace t{checks, {}};
    const auto r = [&](U written, Z position, Z frames, U flags, bool mutate = false) {
        t.events.push_back({Read, {2, written, position, frames, flags}, mutate});
    };
    const auto s = [&](U prev, U status, U flags, U work, I bytes = 0,
                       I packet_stream = 0, bool mutate = false) {
        t.events.push_back({Step, {prev, status, flags, work, arg(bytes),
                                  arg(packet_stream), 0}, mutate});
    };

    const bool early_finish = change == Change::Step;
    const bool failure = change == Change::Frame || change == Change::Limit ||
                         change == Change::Pcm;
    r(0, 0, 0, 2);
    s(0, 0, 0, 0, 0, 0, early_finish);
    if (early_finish) {
        r(0, 0, 0, 6);
    } else {
        if (change == Change::None) {
            f.script.rx(Again, 3);
            f.script.demux(7, 57);
            f.script.demux(0, 4096);
            f.script.sends.add({false, 0});
            s(1, 2, 0, 1);
            s(8, 0, 0, 1, 57, 7);
            s(10, 0, 0, 1);
            s(1, 2, 0, 2);
            s(8, 0, 0, 2, 4096);
            s(11, 0, 1, 2);
            s(1, 2, 1, 3);
            s(4, 0, 1, 3);
            s(5, 0, 0, 3);
        }
        const U work = change == Change::None ? 4u : 1u;
        f.script.decoded();
        s(1, 0, 0, work);
        t.events.push_back({Frame, {4, 48000, 2, arg(AV_SAMPLE_FMT_FLT), 0,
                                    0, arg(AV_SAMPLE_FMT_NONE)}, change == Change::Frame});
        if (change != Change::Frame) {
            f.script.setup();
            t.events.push_back({Limit, {5, 0}, change == Change::Limit});
            if (change == Change::Limit) {
                f.script.bounds.add({4, 5});
            } else {
                f.script.pcm(4, 5, 3);
                t.events.push_back({Pcm, {10, 3}, change == Change::Pcm});
            }
        }
        const U configured = change == Change::Frame ? 0u : 16u;
        s(2, failure ? 3u : 0u, configured | (failure && change != Change::Pcm ? 0u : 32u), work);
        if (failure) {
            r(0, 0, change == Change::Pcm ? 3 : 0, 11);
        } else {
            r(0, 0, 3, 2, change == Change::Read);
            if (change != Change::Read) r(2, 2, 3, 2);
        }
    }

    const Bind binding(t);
    std::array<float, 4> output{{-999.f, -999.f, -999.f, -999.f}};
    const auto untouched = output;
    const auto result = f.player.ReadFrames(output.data(), 2);
    require(t.next == t.events.size(), "Dispatch-Aufruf fehlt");
    require(result.error == failure && result.eof == early_finish,
            "Dispatch-Endzustand falsch");
    require(f.d.error.empty() == !failure && f.d.finished == early_finish,
            "Decoderzustand falsch");

    const auto calls = [&](Script::Call c) { return f.script.calls[c]; };
    const bool mixed = !early_finish && change != Change::Frame && change != Change::Limit;
    require(calls(Script::ReceiveCall) ==
                (early_finish ? 0u : change == Change::None ? 4u : 1u) &&
            calls(Script::FrameUnref) == (early_finish ? 0u : 1u) &&
            calls(Script::Allocate) == (!early_finish && change != Change::Frame ? 1u : 0u) &&
            calls(Script::OutSamples) == (!early_finish && change != Change::Frame ? 1u : 0u) &&
            calls(Script::Convert) == (mixed ? 1u : 0u) && t.captured == mixed,
            "FFmpeg-Wirkung falsch");

    if (change == Change::None) {
        require(result.frames == 2 && f.d.stagePosition == 2 && f.d.stageFrames == 3 &&
                std::memcmp(output.data(), t.prefix.data(), output.size() * sizeof(float)) == 0,
                "Kopierwirkung falsch");
        require(f.script.reads.empty() && f.script.sends.empty() &&
                !f.d.packetPending && !f.script.packet.live, "Paketbesitz falsch");
    } else {
        require(result.frames == 0 && output == untouched && f.d.stagePosition == 0,
                "Mutation schrieb Audio");
        require(f.d.stageFrames == (mixed ? 3u : 0u),
                "Staging nach Mutation falsch");
    }
    f.done(early_finish ? 0u : 1u, change == Change::None ? 2u : 0u);
}
}

inline int run_decode_check(const std::string& mode) {
    using decode_test::Change;
    std::size_t checks = 0;
    if (mode == "--abi") checks = decode_test::abi();
    else if (mode == "--dispatch") {
        for (auto change : {Change::None, Change::Frame, Change::Limit, Change::Pcm,
                            Change::Step, Change::Read})
            decode_test::dispatch_case(checks, change);
    } else throw std::runtime_error("Unbekannter Modus");
    std::cout << "PASS: " << checks << " audio decode " << mode.substr(2) << " checks\n";
    return 0;
}
