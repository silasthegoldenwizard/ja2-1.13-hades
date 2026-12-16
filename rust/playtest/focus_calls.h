#pragma once

namespace focus_calls {

inline bool check(Ja2InputFocus state, uint8_t op, Ja2InputFocusPlan got) {
    if (got.valid != 1 || op > 7 ||
        (state.active | state.focused | state.terminal | state.bound) > 1) return false;
    bool focused = state.focused, terminal = state.terminal, forward = false;
    uint8_t release = 0;
    bool unbind = false;
    if (op == 7) {
        release = 2;
        unbind = true;
        focused = terminal = false;
    } else if (op == 5 || op == 6) {
        focused = state.focused && op == 5;
        terminal = false;
    } else if (state.active) {
        switch (op) {
        case 0: forward = focused && !terminal; break;
        case 1: case 2:
            unbind = op == 1;
            release = unbind ? 2 : 1;
            focused = false;
            terminal = true;
            break;
        case 3:
            if (focused) release = 2;
            focused = false;
            break;
        case 4:
            if (!terminal) focused = true;
            break;
        }
    }
    return got.focus == focused && got.terminal == terminal && got.release == release &&
           got.unbind == unbind && got.forward == forward && got.binding == (forward && state.bound);
}

}
