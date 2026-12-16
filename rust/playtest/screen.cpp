#include "NativeRuntime.h"
#include "types.h"
#include "local.h"
#include "SDLPresentation.h"
#include <array>
#include <cstdio>
#include <cstdlib>
#ifdef JA2_PROBE_INI
#include "option_probe.h"
#endif

extern int iWindowedMode;
extern int iScreenMode;
extern INT32 bScreenModeCmdLine;

namespace {
std::array<int, 9> geometry() {
    return {iResolution, SCREEN_WIDTH, SCREEN_HEIGHT, iScreenWidthOffset, iScreenHeightOffset,
            xResOffset, yResOffset, xResSize, yResSize};
}
int displayWidth, displayHeight, queries, target, layouts, scalings;
int scaleWidth, scaleHeight, uiScale, requested, borderless, layoutWidth, layoutHeight;
void report(unsigned scale, bool full, int display) {
    std::printf("%d %d %d %d %d %d %d %d %d %u %d %d %d %d\n"
                "%d %d %d %d %d %d %d %d %d\n",
                iResolution, SCREEN_WIDTH, SCREEN_HEIGHT, iScreenWidthOffset, iScreenHeightOffset,
                xResOffset, yResOffset, xResSize, yResSize, scale, full, display, queries, target,
                scalings, scaleWidth, scaleHeight, uiScale, layouts, requested, borderless, layoutWidth, layoutHeight);
#ifdef JA2_PROBE_INI
    option_probe::report();
#endif
    if (std::fflush(stdout) != 0) std::_Exit(123);
}
}

#ifdef JA2_SCREEN_RUST
#include "ja2_blit.h"
extern "C" decltype(ja2_blt_viewport_layout) __real_ja2_blt_viewport_layout;
extern "C" decltype(ja2_blt_viewport_scaled) __real_ja2_blt_viewport_scaled;

extern "C" Ja2ViewportScaled __wrap_ja2_blt_viewport_scaled(int32_t w, int32_t h, int32_t s) {
    ++scalings;
    scaleWidth=w; scaleHeight=h; uiScale=s;
    return __real_ja2_blt_viewport_scaled(w,h,s);
}

extern "C" Ja2ViewportLayout __wrap_ja2_blt_viewport_layout(int32_t id, uint8_t full, int32_t w, int32_t h) {
    ++layouts;
    requested=id; borderless=full; layoutWidth=w; layoutHeight=h;
    return __real_ja2_blt_viewport_layout(id,full,w,h);
}
#endif

extern "C" bool __wrap__ZN3sgp24QueryNativeDisplayBoundsENS_19NativeDisplayTargetER8SDL_Rect(
    sgp::NativeDisplayTarget choice, SDL_Rect& bounds) {
    ++queries;
    target=static_cast<int>(choice);
    if (!displayWidth || !displayHeight) return false;
    bounds={37,-1200,displayWidth,displayHeight};
    return true;
}

extern "C" bool __real__ZN3sgp20ConfigureNativeVideoEjjjjPKcNS_25NativePresentationOptionsE(
    unsigned, unsigned, unsigned, unsigned, const char*, sgp::NativePresentationOptions);

extern "C" bool __wrap__ZN3sgp20ConfigureNativeVideoEjjjjPKcNS_25NativePresentationOptionsE(
    unsigned w, unsigned h, unsigned depth, unsigned scale, const char* name, sgp::NativePresentationOptions options) {
    const auto before=geometry();
    if (iWindowedMode!=1 || iScreenMode!=1 || bScreenModeCmdLine!=TRUE ||
        w!=SCREEN_WIDTH || h!=SCREEN_HEIGHT || depth!=16 ||
        !__real__ZN3sgp20ConfigureNativeVideoEjjjjPKcNS_25NativePresentationOptionsE(w,h,depth,scale,name,options) ||
        geometry()!=before)
        std::_Exit(122);
    report(scale,options.borderless,static_cast<int>(options.display));
    std::_Exit(0);
}

int main(int argc, char** argv) {
    if (argc < 4) return 124;
    displayWidth=std::stoi(argv[1]);
    displayHeight=std::stoi(argv[2]);
    int skip=2;
#ifdef JA2_PROBE_INI
    option_probe::mutation=std::stoul(argv[++skip]);
#endif
    const int result=p710::RunNativeMain(argc-skip,argv+skip);
    report(0,false,0);
    return result;
}
