#pragma once

namespace tile_light_check {
inline bool valid(Ja2TileLightInput input, Ja2TileLightResult result)
{
    if (input.op > 3 || input.flags > 3 || result.ok != 1) return false;
    const bool fake = input.flags & 1;
    const bool editor = input.flags & 2;
    if (!fake && input.fake) return false;
    if (input.op >= 2 && (fake || input.sum || input.maximum)) return false;
    if (input.op == 2 && input.natural) return false;
    if (input.op == 3 && input.amount) return false;

    unsigned sum = 0, maximum = 0, extra = input.fake;
    unsigned natural = input.op == 2 ? input.amount : input.natural;
    unsigned shade = natural;
    if (input.op < 2) {
        const auto adjust = [&](unsigned old) {
            if (input.op == 0) return (old + input.amount) & 255u;
            return old >= input.amount ? old - input.amount : 0u;
        };
        sum = adjust(input.sum);
        if (fake) extra = adjust(extra);
        if (input.op == 0)
            maximum = input.maximum < input.amount ? input.amount : input.maximum;
        else
            maximum = input.maximum > sum ? sum : input.maximum;
        shade = natural <= maximum ? 1 : natural - maximum;
        if (shade > 15) shade = 15;
    }
    return result.sum == sum && result.maximum == maximum && result.fake == extra &&
           result.natural == natural && result.shade == shade &&
           result.redraw == (!editor && input.shade != shade) &&
           result.clear_fake_after == (input.op == 3);
}
}
