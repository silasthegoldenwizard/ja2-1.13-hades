#ifndef DECODED_PROBE_H
#define DECODED_PROBE_H

#include "native_audio_decoder.h"

#include <cmath>
#include <cstddef>
#include <cstdint>
#include <cstring>
#include <limits>
#include <memory>
#include <string>

namespace decoded_probe {

constexpr std::size_t limit = 16u * 1024u * 1024u;
constexpr std::size_t header_size = 11;
static_assert(NativeAudioDecoder::OutputRate == 48000 && NativeAudioDecoder::OutputChannels == 2);
static_assert(sizeof(float) == 4 && std::numeric_limits<float>::is_iec559);

class Scope;
inline thread_local Scope* active = nullptr;
inline thread_local std::unique_ptr<std::uint8_t[]> buffer;
inline thread_local std::size_t used = 0;

inline void put_le32(std::uint8_t* out, std::uint32_t value) {
    for (unsigned i = 0; i < 4; ++i) {
        out[i] = static_cast<std::uint8_t>(value & 0xffu);
        value >>= 8;
    }
}

class Scope {
public:
    Scope(const void* bytes, UINT32 size, unsigned film, unsigned track)
        : bytes_(bytes), size_(size), film_(film), track_(track),
          start_(used), end_(used) {
        loading_probe::require(loading_probe::main_thread() && active == nullptr && film <= 255 && track < 7);
        active = this;
    }

    Scope(const Scope&) = delete;
    Scope& operator=(const Scope&) = delete;
    ~Scope() { active = nullptr; }

    bool matches(const void* bytes, UINT32 size) const {
        return bytes == bytes_ && size == size_;
    }

    bool reads(const NativeAudioDecoder* decoder) const {
        return decoder_ != nullptr && decoder_ == decoder;
    }

    void opened(NativeAudioDecoder* decoder) {
        loading_probe::require(!done_ && !opened_ && decoder != nullptr);
        reserve(header_size);
        opened_ = true;
        decoder_ = decoder;
    }

    void read(const float* stereo, UINT32 capacity,
              const NativeAudioDecoder::ReadResult& result) {
        // Ab EOF wird die Decoderadresse nicht mehr benötigt.
        if (result.eof) {
            decoder_ = nullptr;
            eof_ = true;
        }
        loading_probe::require(!result.error && result.frames <= capacity);
        loading_probe::require(result.frames == capacity || result.eof);
        loading_probe::require(calls_ < std::numeric_limits<std::uint32_t>::max());
        ++calls_;

        const std::size_t samples = std::size_t{result.frames} * 2;
        const std::size_t bytes = samples * sizeof(float);
        if (bytes == 0) return;

        const auto at = end_;
        reserve(bytes);
        for (std::size_t i = 0; i < samples; ++i) {
            const float value = stereo[i];
            loading_probe::require(std::isfinite(value));
            if (value != 0.0f) nonzero_ = true;
        }
        std::memcpy(buffer.get() + at, stereo, bytes);
    }

    void done(bool started) {
        loading_probe::require(active == this && !done_);
        if (!started) {
            loading_probe::require(!opened_ && calls_ == 0);
        } else {
            loading_probe::require(opened_ && eof_ && calls_ != 0 && nonzero_);
            auto* out = buffer.get() + start_;
            out[0] = 9;
            out[1] = static_cast<std::uint8_t>(film_);
            out[2] = static_cast<std::uint8_t>(track_);
            put_le32(out + 3, calls_);
            put_le32(out + 7, static_cast<std::uint32_t>(end_ - start_ - header_size));
            // Erst nach erfolgreicher Prüfung wird das Paket sichtbar.
            used = end_;
        }
        done_ = true;
    }

private:
    void reserve(std::size_t bytes) {
        loading_probe::require(end_ <= limit && bytes <= limit - end_);
        if (!buffer) buffer.reset(new std::uint8_t[limit]);
        end_ += bytes;
    }

    const void* bytes_;
    UINT32 size_;
    unsigned film_, track_;
    std::size_t start_, end_;
    NativeAudioDecoder* decoder_ = nullptr;
    std::uint32_t calls_ = 0;
    bool opened_ = false, eof_ = false, nonzero_ = false, done_ = false;
};

// Im Hauptthread nach allen Tag-6-Paketen aufrufen.
inline void finish() {
    loading_probe::require(loading_probe::main_thread() && active == nullptr);
    if (used != 0) {
        auto* out = loading_probe::insert_packet(loading_probe::trace().size(), used);
        loading_probe::require(out != nullptr);
        std::memcpy(out, buffer.get(), used);
    }
    used = 0;
    buffer.reset();
}

#define DECODED_PROBE_OPEN \
    "_ZN18NativeAudioDecoder10OpenMemoryEPKvjRNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEE"
#define DECODED_PROBE_READ "_ZN18NativeAudioDecoder10ReadFramesEPfj"

using DecoderPtr = std::unique_ptr<NativeAudioDecoder>;
using ReadResult = NativeAudioDecoder::ReadResult;

DecoderPtr real_open(const void*, UINT32, std::string&)
    asm("__real_" DECODED_PROBE_OPEN);
DecoderPtr wrap_open(const void*, UINT32, std::string&)
    asm("__wrap_" DECODED_PROBE_OPEN);
ReadResult real_read(NativeAudioDecoder*, float*, UINT32)
    asm("__real_" DECODED_PROBE_READ);
ReadResult wrap_read(NativeAudioDecoder*, float*, UINT32)
    asm("__wrap_" DECODED_PROBE_READ);

DecoderPtr wrap_open(const void* bytes, UINT32 size, std::string& error) {
    auto* scope = active;
    const bool target = scope && scope->matches(bytes, size);
    auto decoder = real_open(bytes, size, error);
    if (target) scope->opened(decoder.get());
    return decoder;
}

ReadResult wrap_read(NativeAudioDecoder* self, float* stereo, UINT32 capacity) {
    auto* scope = active;
    const bool target = scope && scope->reads(self);
    if (target) {
        loading_probe::require(stereo != nullptr &&
                               capacity == 2048 && capacity <= NativeAudioDecoder::MaxReadFrames);
    }
    const auto result = real_read(self, stereo, capacity);
    if (target) scope->read(stereo, capacity, result);
    return result;
}

#undef DECODED_PROBE_OPEN
#undef DECODED_PROBE_READ

} // namespace decoded_probe

#endif
