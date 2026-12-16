#pragma once

namespace light_sprite_check {
inline bool valid(Ja2LightSpriteInput in, Ja2LightSpriteStep out)
{
    if (in.op > 4 || in.phase > 2 || in.enabled > 1 || in.reserved || out.ok != 1)
        return false;
    constexpr uint32_t active = 1, on = 2, erase = 8, roof = 32, fake = 64;
    uint32_t bits = in.flags;
    uint8_t writes = 0;
    const auto expect = [&](int effect, int answer) {
        return out.flags == bits && out.writes == writes && out.effect == effect && out.answer == answer;
    };
    if (in.phase == 2) {
        bits |= erase;
        return in.op >= 2 && expect(3, 1);
    }
    const bool inside = in.x < in.cols && in.y < in.rows;
    if (in.op == 0) {
        if (bits & active) bits |= fake;
        return !in.phase && expect(0, !!(bits & active));
    }
    if (in.phase == 0) {
        if (in.op == 4) {
            if (in.enabled) {
                bits |= on;
                writes = 2;
            } else {
                bits &= ~on;
                bits |= erase;
            }
        }
        if (!(bits & active)) return expect(0, in.op == 4);
        if (in.op == 2 && in.target_x == in.x && in.target_y == in.y) return expect(0, 1);
        if (in.op == 3 && in.enabled == !!(bits & roof)) return expect(0, 0);
        if ((bits & erase) && inside) return expect(1, 0);
    }
    bool draw = inside;
    switch (in.op) {
        case 1:
            bits &= ~(active | erase);
            return expect(0, 1);
        case 2:
            writes = 1;
            draw = in.target_x < in.cols && in.target_y < in.rows;
            break;
        case 3:
            if (in.enabled) bits |= roof;
            else bits &= ~roof;
            break;
    }
    return (bits & on) && draw ? expect(2, 0) : expect(0, 1);
}
}
