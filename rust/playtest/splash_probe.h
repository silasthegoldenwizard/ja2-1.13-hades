#pragma once

#include <cstddef>
#include <cstdint>
#include <cstring>

namespace splash_probe {

extern "C" void __real__Z19InitJA2SplashScreenv();
extern "C" void __real__Z26DisplaySirtechSplashScreenv();
extern "C" void __real__Z13RefreshScreenPv(void*);

namespace detail {

struct Context {
    std::uint8_t id;
    bool refreshed = false;
};

inline thread_local Context* active = nullptr;

class Scope {
public:
    explicit Scope(std::uint8_t id) : context_{id, false} {
        loading_probe::require(loading_probe::main_thread());
        loading_probe::require(active == nullptr);
        active = &context_;
    }

    ~Scope() noexcept { active = nullptr; }

    Scope(const Scope&) = delete;
    Scope& operator=(const Scope&) = delete;

    void check_refresh() const {
        loading_probe::require(context_.refreshed);
    }

private:
    Context context_;
};

inline void capture(std::uint8_t id) {
    constexpr std::uint32_t pitch = 2568;
    constexpr std::size_t image_size = std::size_t{pitch} * 720;
    constexpr std::size_t packet_size = 1 + 4 + image_size;

    const auto image = fade_probe::snapshot(FRAME_BUFFER);
    loading_probe::require(image.pitch == pitch);
    loading_probe::require(image.bytes.size() == image_size);

    auto* p = loading_probe::insert_packet(loading_probe::trace().size(),
                                           packet_size);
    *p++ = id;
    loading_probe::put32(p, pitch);
    std::memcpy(p, image.bytes.data(), image_size);
}

}  // namespace detail

// Im englischen Profil wird die Fläche vor dem Lua-Logo gelöscht.
extern "C" void __wrap__Z19InitJA2SplashScreenv() {
    const detail::Scope scope{4};
    __real__Z19InitJA2SplashScreenv();
    scope.check_refresh();
}

extern "C" void __wrap__Z26DisplaySirtechSplashScreenv() {
    const detail::Scope scope{5};
    __real__Z26DisplaySirtechSplashScreenv();
    scope.check_refresh();
}

extern "C" void __wrap__Z13RefreshScreenPv(void* arg) {
    if (auto* const context = detail::active) {
        loading_probe::require(arg == nullptr);
        loading_probe::require(!context->refreshed);
        context->refreshed = true;
        detail::capture(context->id);
    }
    __real__Z13RefreshScreenPv(arg);
}

}  // namespace splash_probe
