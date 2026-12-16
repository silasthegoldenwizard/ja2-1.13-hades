#pragma once

#include "NativeCinematicsBink.h"
#include "native_soundman.h"
#include <array>
#include <cstdio>
#include <cstddef>
#include <cstdint>
#include <cstring>
#include <limits>
#include <vector>

namespace bink_picture {
struct Poll;
inline thread_local Poll* active = nullptr;

namespace detail {
using loading_probe::require;

inline constexpr std::uint32_t pitch = 2568;
inline constexpr std::size_t bytes = 1848960;
inline constexpr std::uint16_t colors[] = {0xf800, 0x07e0, 0x001f};

struct Movie {
    const BINKFLIC* f = nullptr;
    unsigned shown = 0;
    bool automatic = false;
    bool explicitly_closed = false;
    std::uint32_t yes = 0, no = 0;
    UINT32 sound = NO_SAMPLE;
    unsigned playing = 0, ended = 0;
    std::vector<std::uint8_t> first;
};

inline std::array<Movie, 3> movies{};
inline std::size_t count = 0;
inline bool finished = false;
inline thread_local bool scoped = false;
}

inline void opened(const BINKFLIC* f) {
    using namespace detail;
    require(loading_probe::main_thread() && !scoped && !finished);
    require(count < movies.size());
    if (count) {
        const auto& prev = movies[count - 1];
        require(prev.explicitly_closed && prev.automatic && prev.no == 1);
    }
    require(f && f->uiTop == 359 && f->uiLeft == 320 &&
            f->uiFlags == 11 && f->uiFrame == 0 &&
            f->cFilename && f->cFilename[0]);
    movies[count++].f = f;
}

struct Poll {
    explicit Poll(bool enabled) : enabled_(enabled) {
        using namespace detail;
        require(!scoped && !active);
        scoped = true;
        if (!enabled_) return;

        require(loading_probe::main_thread() && !finished);
        require(count);
        {
            movie_ = &movies[count - 1];
            live_ = !movie_->automatic && !movie_->explicitly_closed;
            if (live_) {
                require(movie_->f && movie_->f->uiFlags == 11 &&
                        movie_->f->uiFrame == movie_->shown);
            } else {
                require(movie_->automatic && movie_->no == 0);
            }
        }
        active = this;
    }

    Poll(const Poll&) = delete;
    Poll& operator=(const Poll&) = delete;

    void outcome(UINT32 id, NativeSoundStreamOutcome value) {
        using namespace detail;
        require(loading_probe::main_thread() && active == this && live_ && !done_);
        auto& m = *movie_;
        require(id != NO_SAMPLE && (!m.playing || m.sound == id) && !m.ended);
        m.sound = id;
        if (value == NativeSoundStreamOutcome::Playing)
            ++m.playing;
        else {
            require(value == NativeSoundStreamOutcome::Finished);
            ++m.ended;
        }
    }

    void result(BOOLEAN playing) {
        using namespace detail;
        require(!done_);
        if (enabled_) {
            require(loading_probe::main_thread() && active == this);
            require(playing == static_cast<BOOLEAN>(live_));
            require(step_ == Step::none || step_ == Step::invalidated);

            if (!live_) {
                require(step_ == Step::none);
                ++movie_->no;
            } else {
                auto& m = *movie_;
                require(m.yes < std::numeric_limits<std::uint32_t>::max());
                ++m.yes;
                if (m.f->uiFlags == 0) {
                    require(count <= 2 && m.shown == 3 && step_ == Step::none);
                    m.automatic = true;
                } else {
                    require(m.f->uiFlags == 11);
                    if (step_ == Step::invalidated) ++m.shown;
                    require(m.f->uiFrame == m.shown);
                }
            }
        }
        done_ = true;
    }

    ~Poll() {
        using namespace detail;
        require(scoped && done_);
        if (enabled_) {
            require(loading_probe::main_thread() && active == this && !data_);
            active = nullptr;
        }
        scoped = false;
    }

private:
    friend void locked(UINT32, BYTE*, UINT32);
    friend void unlock(UINT32);
    friend void check_invalidation(INT32, INT32, INT32, INT32);

    enum class Step { none, locked, unlocked, invalidated };
    Step step_ = Step::none;
    bool enabled_, live_ = false, done_ = false;
    detail::Movie* movie_ = nullptr;
    const std::uint8_t* data_ = nullptr;
    std::vector<std::uint8_t> expected_;
};

inline void locked(UINT32 id, BYTE* buffer, UINT32 actual_pitch) {
    using namespace detail;
    require(loading_probe::main_thread() && active);
    auto& p = *active;
    require(!p.done_ && p.live_ && p.step_ == Poll::Step::none &&
            id == FRAME_BUFFER && buffer && actual_pitch == pitch &&
            p.movie_->shown < 3);

    sgp::NativeSurfaceView view{};
    require(sgp::LockedNativeSurfaceView(buffer, &view) &&
            view.data == buffer && view.width == 1280 && view.height == 720 &&
            view.pitch == pitch && view.bytes == bytes);

    p.expected_.assign(view.data, view.data + bytes);
    const auto color = colors[p.movie_->shown];
    for (std::size_t y = 359; y < 361; ++y)
        for (std::size_t x = 320; x < 323; ++x)
            std::memcpy(p.expected_.data() + y * pitch + x * 2,
                        &color, sizeof color);

    p.data_ = view.data;
    p.step_ = Poll::Step::locked;
}

inline void unlock(UINT32 id) {
    using namespace detail;
    require(loading_probe::main_thread() && active);
    auto& p = *active;
    require(!p.done_ && p.step_ == Poll::Step::locked && id == FRAME_BUFFER);
    require(std::memcmp(p.data_, p.expected_.data(), bytes) == 0);
    if (p.movie_->shown == 0) {
        require(p.movie_->first.empty());
        p.movie_->first.assign(p.data_, p.data_ + bytes);
    }
    p.data_ = nullptr;
    p.step_ = Poll::Step::unlocked;
}

inline void check_invalidation(INT32 left, INT32 top, INT32 right, INT32 bottom) {
    using detail::require;
    require(loading_probe::main_thread() && active);
    auto& p = *active;
    require(!p.done_ && p.step_ == Poll::Step::unlocked &&
            left == 320 && top == 359 && right == 323 && bottom == 361);
    p.step_ = Poll::Step::invalidated;
}

inline void closed(const BINKFLIC* f) {
    using namespace detail;
    require(loading_probe::main_thread() && !scoped && !finished && count);
    auto& m = movies[count - 1];
    require(f && f == m.f && !m.explicitly_closed);
    if (m.automatic) {
        require(count <= 2 && m.shown == 3 && f->uiFlags == 0);
    } else {
        require(count == 3 && m.shown >= 1 && m.shown <= 3 &&
                f->uiFlags == 11 && f->uiFrame == m.shown);
    }
    m.explicitly_closed = true;
    m.f = nullptr;
}

inline void finish() {
    using namespace detail;
    require(loading_probe::main_thread() && !scoped && !finished);
    for (std::size_t i = 0; i < count; ++i) {
        const auto& m = movies[i];
        require(m.explicitly_closed && !m.f && m.first.size() == bytes &&
                m.shown >= 1 && m.shown <= 3 && m.yes >= m.shown);
        if (i < 2)
            require(m.automatic && m.shown == 3 && m.yes >= 4 && m.no == 1);
        else
            require(!m.automatic && m.no == 0);
    }

    // Die Anzahl der Abfragen hängt von der Uhr ab. Die Erstbilder vergleichen wir direkt im RAM.
    auto* out = std::fopen("binklife.dat", "wx");
    require(out);
    for (std::size_t i = 0; i < count; ++i) {
        const auto& m = movies[i];
        require(std::fprintf(out, "%u %u %u %u %u %u\n", m.shown, unsigned(m.automatic),
                             unsigned(m.yes), unsigned(m.no), m.playing, m.ended) > 0);
        auto* p = loading_probe::insert_packet(loading_probe::trace().size(), 6 + bytes);
        *p++ = 8;
        *p++ = static_cast<std::uint8_t>(i);
        loading_probe::put32(p, pitch);
        std::memcpy(p, m.first.data(), bytes);
    }
    require(std::fclose(out) == 0);
    finished = true;
}
} // namespace bink_picture

extern "C" void __real__Z16InvalidateRegioniiii(INT32, INT32, INT32, INT32);

extern "C" void __wrap__Z16InvalidateRegioniiii(
    INT32 left, INT32 top, INT32 right, INT32 bottom) {
    if (bink_picture::active)
        bink_picture::check_invalidation(left, top, right, bottom);
    __real__Z16InvalidateRegioniiii(left, top, right, bottom);
}

extern "C" NativeSoundStreamOutcome __real__Z27NativeSoundGetStreamOutcomej(UINT32);
extern "C" NativeSoundStreamOutcome __wrap__Z27NativeSoundGetStreamOutcomej(UINT32 id) {
    const auto value = __real__Z27NativeSoundGetStreamOutcomej(id);
    if (bink_picture::active) bink_picture::active->outcome(id, value);
    return value;
}
