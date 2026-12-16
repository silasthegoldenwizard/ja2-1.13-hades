#ifndef JA2_PAINT_CALLS_TRACE_HPP
#define JA2_PAINT_CALLS_TRACE_HPP

#include <cstdint>

namespace paint_calls {
class Trace {
  using U8 = std::uint8_t;
  using U16 = std::uint16_t;
  using U32 = std::uint32_t;
  using U64 = std::uint64_t;
  using I32 = std::int32_t;

  struct Step {
    U8 kind;
    I32 x, y, right, bottom;
    U64 result;
  };
  enum class Phase { start, list, row, height, done };

  Ja2PaintHost original_;
  Step steps_[10]{};
  unsigned used_ = 0;
  bool bad_;
  Phase phase_ = Phase::start;
  U16 height_ = 0, final_height_ = 0, count_ = 0;
  U16 first_ = 0, last_ = 0, delta_ = 0;
  bool seen_ = false, stepped_ = false;

  static I32 signed16(U16 v) {
    return v < 0x8000u ? I32(v) : I32(v) - 65536;
  }
  static bool coords(const Step& s, I32 x = 0, I32 y = 0,
                     I32 r = 0, I32 b = 0) {
    return s.x == x && s.y == y && s.right == r && s.bottom == b;
  }

  // Startkoordinate und Abstand erst nach dem Originalaufruf abgleichen.
  bool row_step(const Step& s) {
    switch (phase_) {
      case Phase::start:
      case Phase::height:
        if (s.kind != 10 || !coords(s) || s.result > 0xffffu) return false;
        if (phase_ == Phase::start) {
          height_ = U16(s.result);
          phase_ = Phase::list;
        } else {
          final_height_ = U16(s.result);
          phase_ = Phase::done;
        }
        return true;
      case Phase::list:
        if (s.kind != 11 || !coords(s) || s.result > 1) return false;
        break;
      case Phase::row: {
        const U16 y = U16(s.y);
        if (s.kind != 12 || !coords(s, 0, y) || s.result > 1 || count_ == UINT16_MAX) return false;
        if (!seen_) {
          first_ = y;
          seen_ = true;
        } else {
          const U16 d = U16(y - last_);
          if (U16(d - height_) > 255u || (stepped_ && d != delta_))
            return false;
          delta_ = d;
          stepped_ = true;
        }
        last_ = y;
        ++count_;
        break;
      }
      case Phase::done:
        return false;
    }
    phase_ = s.result == 1 ? Phase::row : Phase::height;
    return true;
  }

  static U64 forward(void* p, U8 k, I32 x, I32 y, I32 r, I32 b) {
    auto& t = *static_cast<Trace*>(p);
    // Auch bei Prüffehlern an den Originaldienst weiterleiten.
    const U64 v = t.original_.event
        ? t.original_.event(t.original_.context, k, x, y, r, b) : UINT64_MAX;
    if (v > UINT32_MAX) t.bad_ = true;
    if (!t.bad_) {
      const Step s{k, x, y, r, b, v};
      if (k >= 10 || t.phase_ != Phase::start) {
        if (t.used_ != 0 || !t.row_step(s)) t.bad_ = true;
      } else if (t.used_ < 10) {
        t.steps_[t.used_++] = s;
      } else {
        t.bad_ = true;
      }
    }
    return v;
  }

  const Step* take(unsigned& i, U8 k, I32 x = 0, I32 y = 0,
                   I32 r = 0, I32 b = 0) const {
    if (i >= used_) return nullptr;
    const auto& s = steps_[i];
    if (s.kind != k || !coords(s, x, y, r, b)) return nullptr;
    ++i;
    return &s;
  }
  bool zero(unsigned& i, U8 k, I32 x = 0, I32 y = 0,
            I32 r = 0, I32 b = 0) const {
    const auto* s = take(i, k, x, y, r, b);
    return s && s->result == 0;
  }
  bool shadow_at(unsigned& i, U16 x, U16 y) const {
    const auto* s = take(i, 4);
    return s && zero(i, 5, x, y, x + signed16(U16(s->result)) + 1,
                     y + I32(U16(s->result >> 16)) + 1);
  }

public:
  explicit Trace(Ja2PaintHost h) : original_(h), bad_(!h.context || !h.event) {}
  Ja2PaintHost host() { return bad_ ? original_ : Ja2PaintHost{this, &forward}; }

  bool text(U16 x, U16 y, U32 flags, U8 dirty, U8 observed) const {
    if (bad_ || phase_ != Phase::start || observed != 1) return false;
    if (flags & 32u) return used_ == 0;  // Früher Rücksprung, kein Schattenreset.
    unsigned i = 0;
    U16 px = 0, py = 0;
    if (flags == 0 || (flags & 1u)) {
      px = x;
      py = y;
    } else if (flags & 6u) {
      const auto* s = take(i, (flags & 2u) ? U8(1) : U8(2), x, y);
      if (!s) return false;
      px = U16(s->result);
      py = U16(s->result >> 16);
    }
    if (!zero(i, 3)) return false;
    if ((flags & 8u) && !shadow_at(i, U16(px - 1), U16(py - 1))) return false;
    if (dirty && !zero(i, 6, signed16(px), signed16(py))) return false;
    if (!zero(i, 7, px, py)) return false;
    if (flags & 16u) {
      const auto* s = take(i, 8);
      if (!s || !zero(i, 9, px, py, px + I32(U16(s->result)),
                      py + I32(U16(s->result >> 16)))) return false;
    }
    return i == used_;
  }
  bool shadow(U16 x, U16 y, U8 observed) const {
    unsigned i = 0;
    return !bad_ && phase_ == Phase::start && observed == 1 &&
           shadow_at(i, x, y) && i == used_;
  }
  bool rows(U16 y, U8 gap, U32 observed) const {
    return !bad_ && phase_ == Phase::done && (!seen_ || first_ == y) &&
           (!stepped_ || delta_ == U16(U32(height_) + gap)) &&
           observed == 65536u + U16(U32(count_) * (U32(final_height_) + gap));
  }
};
}
#endif
