#pragma once
#include <cstdint>

namespace motion_calls {

inline bool matches(std::uint32_t phase, const Ja2MotionInput& input,
                    const Ja2MotionPlan& observed) noexcept {
    Ja2MotionPlan expected{};
    if (phase != Ja2MotionStart) {
        expected.flags = input.flags;
        expected.manual = input.manual != 0;
        expected.active = input.active != 0;
    }

    const bool at_rest = input.inertia == 0 && input.pending == 0;
    const auto stop = [&]() noexcept {
        return input.inertia != 0 ? Ja2MotionStop : Ja2MotionFinish;
    };
    const auto cancel = [&]() noexcept {
        return input.pending == 1 ? Ja2MotionCancel : stop();
    };
    const auto proceed = [&]() noexcept {
        if (!expected.active)
            return cancel();

        auto speed = input.speed;
        if (input.subtile) {
            if (speed >= 5)
                return Ja2MotionInvalid;
            if (input.inertia > input.threshold) {
                ++speed;
                if (speed > input.speed_end)
                    speed = input.speed_end;
            }
        }
        const auto index = input.shift ? std::uint8_t{3} : speed;
        if (index >= 5)
            return Ja2MotionInvalid;
        expected.speed = speed;
        expected.index = index;
        return Ja2MotionProbe;
    };
    const auto direction = [&](bool pressed, std::uint32_t flag) noexcept {
        if (pressed) {
            expected.flags |= flag;
            expected.active = 1;
        }
    };
    const auto edges = [&]() noexcept {
        direction(input.mouse_y == 0, 1);
        direction(input.mouse_y >= static_cast<int>(input.height) - 1, 2);
        direction(input.mouse_x >= static_cast<int>(input.width) - 1, 4);
        direction(input.mouse_x == 0, 8);
        return proceed();
    };
    const auto manual = [&]() noexcept {
        if (!expected.manual)
            return proceed();
        direction(input.up != 0, 1);
        direction(input.down != 0, 2);
        direction(input.right != 0, 4);
        direction(input.left != 0, 8);
        if (input.mouse_disabled)
            return proceed();
        return at_rest ? Ja2MotionStartReady : edges();
    };

    switch (phase) {
    case Ja2MotionStart:
        if (input.adjust || input.ignore == 1 || input.ctrl || input.alt) {
            expected.action = Ja2MotionEnd;
            break;
        }
        expected.manual = input.ignore != 2 && !input.locked;
        expected.action = input.ignore == 3 ? manual() : Ja2MotionLocate;
        break;
    case Ja2MotionLocate:
        expected.action = input.success ? Ja2MotionFollow
                          : !input.first ? Ja2MotionRestoreSpeed : manual();
        break;
    case Ja2MotionFollow:
        expected.action = Ja2MotionDrop;
        if (input.success) {
            expected.active = 1;
            expected.manual = 0;
            expected.action = proceed();
        }
        break;
    case Ja2MotionDrop:
    case Ja2MotionRestoreSpeed:
        expected.action = manual();
        break;
    case Ja2MotionStartReady:
        expected.action = input.success ? Ja2MotionResetStart : proceed();
        break;
    case Ja2MotionResetStart:
        expected.action = edges();
        break;
    case Ja2MotionProbe:
        expected.action = input.success ? Ja2MotionNextReady : cancel();
        break;
    case Ja2MotionNextReady:
        expected.action = input.success ? Ja2MotionResetNext : Ja2MotionEnd;
        break;
    case Ja2MotionResetNext:
        expected.action = at_rest ? Ja2MotionBegin : Ja2MotionMove;
        if (!at_rest) {
            expected.inertia = static_cast<std::uint8_t>(input.inertia + 1);
            expected.restore = expected.inertia == 1;
        }
        break;
    case Ja2MotionMove:
        expected.action = input.full ? Ja2MotionRedraw : Ja2MotionEnd;
        break;
    case Ja2MotionCancel:
        expected.action = stop();
        break;
    case Ja2MotionStop:
        expected.action = Ja2MotionFinish;
        break;
    default:
        return false;
    }

    return expected.action != Ja2MotionInvalid &&
           observed.action == expected.action && observed.flags == expected.flags &&
           observed.manual == expected.manual && observed.active == expected.active &&
           observed.speed == expected.speed && observed.index == expected.index &&
           observed.inertia == expected.inertia && observed.restore == expected.restore &&
           observed.reserved == expected.reserved;
}

inline bool observe(std::uint32_t phase, const Ja2MotionInput& input,
                    const Ja2MotionPlan& observed) noexcept {
    thread_local Ja2MotionAction expected = Ja2MotionStart;
    const bool ordered = phase == expected;
    switch (observed.action) {
    case Ja2MotionEnd:
    case Ja2MotionBegin:
    case Ja2MotionRedraw:
    case Ja2MotionFinish:
        expected = Ja2MotionStart;
        break;
    default:
        expected = observed.action;
        break;
    }
    return ordered && matches(phase, input, observed);
}

}
