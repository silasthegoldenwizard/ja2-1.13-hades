#pragma once
#include <atomic>
#include <cstdint>
#include <cstring>

namespace button_audio {
struct Route {
    uint32_t action=0, sample=0, playback=0;
    bool called=false;
};
thread_local Route pending;
std::atomic<unsigned long long> samples{}, files{}, completed{}, errors{};

inline void begin(Ja2AudioRequest plan) {
    if(pending.action) ++errors;
    if(plan.action==8 || plan.action==9) {
        pending={plan.action,plan.sample,0,false};
        if(plan.action==8) ++samples;
        else ++files;
    }
}

template<typename F>
uint32_t observe(uint32_t action,bool match,uint32_t rate,uint32_t volume,uint32_t loops,uint32_t pan,F forward) {
    if(!pending.action || pending.called) return forward();
    if(action!=pending.action || !match || rate!=UINT32_MAX || volume!=15 || loops!=1 || pan!=128) ++errors;
    pending.called=true;
    pending.playback=forward();
    return pending.playback;
}

inline void finish(uint32_t playback,uint32_t result) {
    if(!pending.called || pending.playback!=playback || result!=(playback==UINT32_MAX ? 6u : 7u)) ++errors;
    else ++completed;
    pending={};
}
}

extern "C" uint32_t __real__Z13PlayJA2Samplejjjjj(uint32_t,uint32_t,uint32_t,uint32_t,uint32_t);
extern "C" uint32_t __wrap__Z13PlayJA2Samplejjjjj(uint32_t sample,uint32_t rate,uint32_t volume,uint32_t loops,uint32_t pan) {
    return button_audio::observe(8,sample==button_audio::pending.sample,rate,volume,loops,pan,
        [&] { return __real__Z13PlayJA2Samplejjjjj(sample,rate,volume,loops,pan); });
}
extern "C" uint32_t __real__Z21PlayJA2SampleFromFilePKcjjjj(const char*,uint32_t,uint32_t,uint32_t,uint32_t);
extern "C" uint32_t __wrap__Z21PlayJA2SampleFromFilePKcjjjj(const char* path,uint32_t rate,uint32_t volume,uint32_t loops,uint32_t pan) {
    return button_audio::observe(9,button_audio::pending.action==9 && path && !std::strcmp(path,"Sounds\\Disabled Button.wav"),
        rate,volume,loops,pan,[&] { return __real__Z21PlayJA2SampleFromFilePKcjjjj(path,rate,volume,loops,pan); });
}
