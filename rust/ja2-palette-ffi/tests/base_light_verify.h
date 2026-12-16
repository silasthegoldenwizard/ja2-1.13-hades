#pragma once

namespace base_light_check {
inline bool base(uint8_t op, uint8_t ambient, uint8_t amount, Ja2BaseLight result)
{
    if (op > 2 || result.ok != 1) return false;
    if (op == 0) {
        const int tile = amount < 1 ? 1 : amount > 15 ? 15 : amount;
        return ambient == 0 && result.ambient == amount && result.tile == tile;
    }
    const int value = op == 1 ? ambient - amount : ambient + amount;
    const int expected = op == 1 ? (value < 1 ? 1 : value) : (value > 15 ? 15 : value);
    return result.ambient == expected && result.tile == amount;
}

inline bool level(uint8_t natural, uint8_t sum, uint8_t fake, int32_t bonus, uint8_t result)
{
    const int64_t value = natural - (sum - fake) + static_cast<int64_t>(bonus);
    return result == (value < 1 ? 1 : value > 15 ? 15 : value);
}

inline bool bounds(int16_t x, int16_t y, int32_t cols, int32_t rows,
                   uint8_t improved, Ja2LightBounds result)
{
    if (cols <= 0 || rows <= 0 || int64_t(cols) * rows > INT32_MAX || improved > 1)
        return false;
    int xl = 0, xh = -1, yl = 0, yh = -1;
    for (int d = improved ? -2 : 0; d <= (improved ? 1 : 0); ++d) {
        if (x + d >= 0 && x + d < cols) {
            if (xh < xl) xl = d;
            xh = d;
        }
        if (y + d >= 0 && y + d < rows) {
            if (yh < yl) yl = d;
            yh = d;
        }
    }
    if (xl > xh || yl > yh)
        return result.x_lo == 0 && result.x_hi == -1 && result.y_lo == 0 && result.y_hi == -1;
    return result.x_lo == xl && result.x_hi == xh && result.y_lo == yl && result.y_hi == yh;
}
}
