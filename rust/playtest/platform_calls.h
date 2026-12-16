#pragma once

#include <cmath>
#include "../ja2-platform-ffi/tests/smk_play_check.h"
#include "../ja2-platform-ffi/tests/bink_verify.h"
#include "../ja2-platform-ffi/tests/smk_check.h"

namespace platform_calls {
inline bool playerService(uint8_t previous, uint32_t types, uint8_t shutdown,
                          PlayerService actual) {
    constexpr PlayerService next[3][4] = {
        {PlayerService_End, PlayerService_Smk, PlayerService_Bink, PlayerService_Smk},
        {PlayerService_End, PlayerService_End, PlayerService_Bink, PlayerService_Bink},
        {PlayerService_End, PlayerService_End, PlayerService_End, PlayerService_End}
    };
    if (previous == PlayerService_Begin && shutdown != 0)
        return actual == PlayerService_Stop;
    const unsigned row = previous == PlayerService_Begin || previous == PlayerService_Stop
                       ? 0u : previous == PlayerService_Smk ? 1u : 2u;
    return actual == next[row][types & 3u];
}

inline bool playerState(uint32_t current, uint8_t smk, uint8_t bink,
                        PlayerState actual) {
    constexpr PlayerState next[3][4] = {
        {PlayerState_Idle, PlayerState_Invalid, PlayerState_Invalid, PlayerState_Invalid},
        {PlayerState_Invalid, PlayerState_Smk, PlayerState_Invalid, PlayerState_Invalid},
        {PlayerState_Invalid, PlayerState_Invalid, PlayerState_Bink, PlayerState_Invalid}
    };
    const unsigned flags = (smk != 0 ? 1u : 0u) | (bink != 0 ? 2u : 0u);
    return actual == (current < 3u ? next[current][flags] : PlayerState_Invalid);
}

inline bool playerOpen(uint8_t previous, uint8_t value, PlayerOpen actual) {
    constexpr PlayerOpen next[15][2] = {
        {PlayerOpen_Poll,      PlayerOpen_Poll},
        {PlayerOpen_Stop,      PlayerOpen_Reject},
        {PlayerOpen_Empty,     PlayerOpen_Empty},
        {PlayerOpen_Suffix,    PlayerOpen_Reject},
        {PlayerOpen_CheckSmk,  PlayerOpen_CheckSmk},
        {PlayerOpen_CheckBink, PlayerOpen_Smk},
        {PlayerOpen_NoSuffix,  PlayerOpen_Bink},
        {PlayerOpen_Unknown,   PlayerOpen_FirstBink},
        {PlayerOpen_Reject,    PlayerOpen_Success},
        {PlayerOpen_Reject,    PlayerOpen_Success},
        {PlayerOpen_NextSmk,   PlayerOpen_Success},
        {PlayerOpen_Reject,    PlayerOpen_Success},
        {PlayerOpen_Reject,    PlayerOpen_Reject},
        {PlayerOpen_Reject,    PlayerOpen_Reject},
        {PlayerOpen_Reject,    PlayerOpen_Reject}
    };
    return actual == (previous < 15u ? next[previous][value != 0] : PlayerOpen_Reject);
}

inline bool splash(uint16_t previous, uint8_t english, uint8_t testing,
                   uint8_t loaded, Ja2SplashPlan actual)
{
    auto action = SplashAction_Done;
    uint16_t repeats = 0;
    switch (previous) {
    case SplashAction_Begin:
        action = english ? SplashAction_Clear
                         : testing ? SplashAction_Notice : SplashAction_Image;
        break;
    case SplashAction_Clear:
        action = SplashAction_Present;
        break;
    case SplashAction_Notice:
        if (loaded) {
            action = SplashAction_Wait;
            repeats = 900;
        }
        break;
    case SplashAction_Wait:
        action = SplashAction_Image;
        break;
    case SplashAction_Image:
        if (loaded) action = SplashAction_Present;
        break;
    default:
        break;
    }
    return actual.action == action && actual.repeats == repeats;
}

inline bool logo(uint32_t previous, uint8_t loaded, uint16_t width,
                 uint16_t height, Ja2LogoPlan actual)
{
    auto action = LogoAction_Done;
    switch (previous) {
    case LogoAction_Begin:
        action = LogoAction_Primary;
        break;
    case LogoAction_Primary:
        action = loaded ? LogoAction_Draw : LogoAction_Fallback;
        break;
    case LogoAction_Fallback:
        action = loaded ? LogoAction_Draw : LogoAction_Failure;
        break;
    default:
        break;
    }

    const auto center = [](uint16_t size, uint16_t base) -> int32_t {
        const uint32_t s = size, b = base;
        const bool negative = s < b;
        const uint32_t magnitude = negative ? b - s : s - b;
        const int32_t half = static_cast<int32_t>(magnitude / 2);
        return negative ? -half : half;
    };
    const bool draw = action == LogoAction_Draw;
    return actual.action == action &&
           actual.x == (draw ? center(width, 640) : 0) &&
           actual.y == (draw ? center(height, 480) : 0);
}

inline bool boot(uint8_t phase, uint8_t english, uint8_t finished, Ja2BootPlan actual)
{
    auto action = BootAction_Idle;
    unsigned next = phase;
    switch (phase) {
        case 255:
            if (english != 0 && finished == 0) {
                action = BootAction_Intro;
                break;
            }
            [[fallthrough]];
        case 0: action = BootAction_Header;     next = 1; break;
        case 1: action = BootAction_Initialize; next = 2; break;
        case 2: action = BootAction_Menu;       next = 3; break;
        case 3: action = BootAction_Pause;      next = 4; break;
        case 4: action = BootAction_New;                   break;
    }
    return actual.action == action && actual.next == next;
}

inline bool introFrame(uint8_t previous, uint8_t entry, uint8_t exit, IntroFrame actual)
{
    switch (previous) {
        case IntroFrame_Done:   return actual == (entry != 0 ? IntroFrame_Enter : IntroFrame_Input);
        case IntroFrame_Enter:  return actual == IntroFrame_Input;
        case IntroFrame_Input:  return actual == IntroFrame_Update;
        case IntroFrame_Update: return actual == IntroFrame_Queue;
        case IntroFrame_Queue:  return actual == IntroFrame_End;
        case IntroFrame_End:    return actual == (exit != 0 ? IntroFrame_Leave : IntroFrame_Return);
        case IntroFrame_Leave:  return actual == IntroFrame_Return;
        default:                return actual == IntroFrame_Done;
    }
}

inline bool introMedia(uint8_t previous, int32_t value, int8_t mode, IntroMedia actual)
{
    switch (previous) {
        case IntroMedia_Enter:
            return actual == (value == 0 && mode != 1 ? IntroMedia_Prepare : IntroMedia_Initialize);
        case IntroMedia_Initialize: return actual == IntroMedia_First;
        case IntroMedia_First:      return actual == (value == -1 ? IntroMedia_Prepare : IntroMedia_PlayFirst);
        case IntroMedia_Update:     return actual == (value != 0 ? IntroMedia_Done : IntroMedia_Poll);
        case IntroMedia_Poll:       return actual == (value != 0 ? IntroMedia_Invalidate : IntroMedia_Next);
        case IntroMedia_Next:       return actual == (value == -1 ? IntroMedia_Finish : IntroMedia_PlayNext);
        case IntroMedia_PlayNext:
        case IntroMedia_Finish:     return actual == IntroMedia_Invalidate;
        case IntroMedia_Start:      return actual == (value == -1 ? IntroMedia_Done : IntroMedia_Open);
        case IntroMedia_Open:       return actual == (value == 0 ? IntroMedia_Done : IntroMedia_Validate);
        case IntroMedia_Validate:   return actual == (value == 0 ? IntroMedia_Prepare : IntroMedia_Done);
        default:                    return actual == IntroMedia_Done;
    }
}

inline bool introEvent(uint16_t event, uint32_t param, uint8_t testing, IntroEvent actual)
{
    switch (event) {
        case 8: case 16: case 64: case 128: case 256: case 512:
            return actual == IntroEvent_Mouse;
        case 2:
            if (param == 27) return actual == IntroEvent_Exit;
            if (param == 32) return actual == IntroEvent_Stop;
            if (param == 105 && testing != 0) return actual == IntroEvent_Redraw;
            break;
    }
    return actual == IntroEvent_Ignore;
}

inline bool menuToggle(uint8_t create, uint8_t present, MenuToggle actual)
{
    const bool want = create != 0;
    const bool have = present != 0;
    return actual == (want == have ? MenuToggle_Idle
                                   : want ? MenuToggle_Create : MenuToggle_Remove);
}

inline bool menuOrigin(uint16_t width, uint16_t height, uint32_t x, uint32_t y,
                       uint32_t spacing, Ja2MenuOrigin actual)
{
    const auto px = static_cast<uint32_t>(static_cast<uint64_t>(width) * x);
    const auto py = static_cast<uint32_t>(static_cast<uint64_t>(height) * y);
    return actual.x == px / 640u && actual.y == py / 480u &&
           actual.spacing == spacing;
}

inline bool menuPictures(uint8_t demo, const Ja2MenuPictures& actual)
{
    static constexpr Ja2MenuPicture expected[6] = {
        {0,  0,  0,  1,  2, -1,  0},
        {1,  0,  0,  1,  2, -1,  0},
        {2,  6,  3,  4,  5, -1,  3},
        {2,  7,  7,  8,  9, -1,  7},
        {2, 13, 10, 11, 12, -1, 10},
        {2, 14, 14, 15, 16, -1, 15}
    };
    static constexpr Ja2MenuPicture demoFirst = {0, 17, 17, 18, 19, -1, 0};

    bool equal = true;
    for (unsigned i = 0; i < 6; ++i) {
        const auto& e = (i == 0 && demo != 0) ? demoFirst : expected[i];
        const auto& a = actual.slots[i];
        equal &= (a.source == e.source);
        equal &= (a.gray == e.gray);
        equal &= (a.normal == e.normal);
        equal &= (a.hover == e.hover);
        equal &= (a.pressed == e.pressed);
        equal &= (a.highlight == e.highlight);
        equal &= (a.width_slot == e.width_slot);
    }
    return equal;
}

inline bool menuGeometry(uint32_t x, uint32_t y, uint32_t spacing, uint8_t index,
                         uint16_t width, uint8_t foreign, Ja2MenuGeometry actual)
{
    const auto signedLow16 = [](uint64_t value) -> int32_t {
        const auto low = static_cast<int32_t>(value & 0xffffu);
        return low < 32768 ? low : low - 65536L;
    };
    const uint64_t normalTop = static_cast<uint32_t>(
        static_cast<uint64_t>(y) + static_cast<uint64_t>(index) * spacing);
    const uint64_t left = static_cast<uint32_t>(
        static_cast<uint64_t>(x) - width / 2u);
    const uint64_t top = foreign != 0 ? static_cast<uint64_t>(index) * 18u
                                      : normalTop;
    const auto backTop = static_cast<uint32_t>(normalTop - 1u);

    return actual.left == signedLow16(left) &&
           actual.top == signedLow16(top) &&
           actual.back_top == signedLow16(backTop) &&
           actual.back_width == signedLow16(static_cast<uint64_t>(width) + 1u) &&
           actual.back_height == 23;
}

inline bool menuFrame(uint8_t previous, uint32_t now, uint32_t started,
                      uint32_t fade, uint8_t flags, MenuFrame out) {
    MenuFrame expected = MenuFrame_Done;
    switch (previous) {
    case MenuFrame_Done: {
        const auto deadline = static_cast<uint32_t>(static_cast<uint64_t>(started) + 4000u);
        expected = deadline > now ? MenuFrame_Wait
                 : fade != 0 ? MenuFrame_Tick : MenuFrame_Cursor;
        break;
    }
    case MenuFrame_Tick:
        expected = fade > 2 ? MenuFrame_Shade
                 : fade > 1 ? MenuFrame_Black : MenuFrame_Music;
        break;
    case MenuFrame_Shade:
    case MenuFrame_Black:
    case MenuFrame_Music: expected = MenuFrame_Splash; break;
    case MenuFrame_Cursor:
        expected = (flags & 1u) ? MenuFrame_Enter
                 : (flags & 2u) ? MenuFrame_Draw : MenuFrame_Buttons;
        break;
    case MenuFrame_Enter:
        expected = (flags & 2u) ? MenuFrame_Draw : MenuFrame_Buttons;
        break;
    case MenuFrame_Draw:    expected = MenuFrame_Buttons; break;
    case MenuFrame_Buttons: expected = MenuFrame_Keys; break;
    case MenuFrame_Keys:    expected = MenuFrame_Choose; break;
    case MenuFrame_Choose:
        expected = (flags & 4u) ? MenuFrame_Leave
                 : (flags & 8u) ? MenuFrame_Rearm : MenuFrame_Return;
        break;
    case MenuFrame_Leave:
        expected = (flags & 8u) ? MenuFrame_Rearm : MenuFrame_Return;
        break;
    case MenuFrame_Rearm: expected = MenuFrame_Return; break;
    default: break;
    }
    return out == expected;
}

inline bool menuKey(uint16_t event, uint32_t param, MenuKey out) {
    if (event != 2) return out == MenuKey_Ignore;
    switch (param) {
    case 'n': return out == MenuKey_New;
    case 'm': return out == MenuKey_Multi;
    case 'c': return out == MenuKey_Load;
    case 'o': return out == MenuKey_Options;
    case 's': return out == MenuKey_Credits;
    case 'q': return out == MenuKey_Quit;
    case 'i': return out == MenuKey_Intro;
    default:  return out == MenuKey_Ignore;
    }
}

inline bool menuButton(uint32_t id, uint32_t flags, int32_t reason, Ja2MenuButton out) {
    const int low = static_cast<int>(id & 0xffu);
    const int choice = low < 128 ? low : low - 256;
    const auto bits = static_cast<uint32_t>(reason);
    const bool enabled = (flags & 1u) != 0;
    const bool release = enabled && (bits & 8u) != 0;
    const bool press = enabled && (bits & 4u) != 0;
    const int redraws = ((bits & 64u) != 0) + ((bits & 128u) != 0);
    return out.choice == choice && out.release == release
        && out.press == press && out.redraws == redraws;
}

inline bool menuChoice(uint8_t previous, int8_t choice, uint8_t network,
                       uint8_t alt, MenuChoice out) {
    switch (previous) {
    case MenuChoice_Stop:
        switch (choice) {
        case 0: return out == MenuChoice_NewSlots;
        case 1: return out == MenuChoice_Join;
        case 2: return out == MenuChoice_LoadSlots;
        default: return out == MenuChoice_Stop;
        }
    case MenuChoice_Deferred:
        switch (choice) {
        case 2: return out == MenuChoice_Saved;
        case 3: return out == MenuChoice_Options;
        case 4: return out == MenuChoice_Credits;
        case 5: return out == MenuChoice_Quit;
        default: return out == MenuChoice_Stop;
        }
    case MenuChoice_NewSlots:
        return out == (network != 0 ? MenuChoice_ResetNew : MenuChoice_StartNew);
    case MenuChoice_Join:
        return out == MenuChoice_StartJoin;
    case MenuChoice_LoadSlots:
        if (network != 0) return out == MenuChoice_ResetLoad;
        return out == (alt != 0 ? MenuChoice_AltLoad : MenuChoice_Settings);
    case MenuChoice_ResetNew:
        return out == MenuChoice_StartNew;
    case MenuChoice_ResetLoad:
        return out == (alt != 0 ? MenuChoice_AltLoad : MenuChoice_Settings);
    case MenuChoice_StartNew:
    case MenuChoice_StartJoin:
    case MenuChoice_AltLoad:
        return out == MenuChoice_Settings;
    default:
        return out == MenuChoice_Stop;
    }
}

inline bool menuStyle(uint8_t previous, uint8_t expansion, MenuService out) {
    if (previous >= MenuService_Restart) return out == MenuService_Done;
    if (previous == MenuService_Rebel)
        return out == (expansion != 0 ? MenuService_Expansion : MenuService_Sight);
    return static_cast<unsigned>(out) == static_cast<unsigned>(previous) + 1u;
}

inline unsigned panelBucket(PanelAction v) {
    const auto n = static_cast<uint32_t>(v);
    if (n <= 8u) return static_cast<unsigned>(n);
    if (n >= 21u && n <= 28u) return static_cast<unsigned>(n - 12u);
    return 17u;
}

inline bool panelShades(uint8_t red, uint8_t green, uint8_t blue,
                        Ja2PanelShades out) {
    const auto rgb = [](uint32_t r, uint32_t g, uint32_t b) -> uint32_t {
        return r | (g << 8) | (b << 16);
    };
    const auto light = [](uint8_t v) -> uint32_t {
        const double x = static_cast<double>(v) * 1.33;
        return x >= 255.0 ? 255u : static_cast<uint32_t>(x);
    };
    const auto dark = [](uint8_t v) -> uint32_t {
        return static_cast<uint32_t>(static_cast<double>(v) * 0.75);
    };
    return out.normal == rgb(red, green, blue)
        && out.light == rgb(light(red), light(green), light(blue))
        && out.dark == rgb(dark(red), dark(green), dark(blue));
}

inline bool panelPaint(Ja2PanelInput s, Ja2PanelCommand out) {
    if (s.spare != 0) return false;

    const int32_t l = s.left, t = s.top, r = s.right, b = s.bottom;
    const int32_t pl = s.panel_left, pt = s.panel_top;
    const int32_t pr = s.panel_right, pb = s.panel_bottom;
    const int32_t offset = s.offset;

    const auto rgb = [](uint32_t red, uint32_t green, uint32_t blue) -> uint32_t {
        return red | (green << 8) | (blue << 16);
    };
    const auto signed16 = [](int32_t v) -> int32_t {
        const int32_t n = static_cast<uint16_t>(v);
        return n < 32768 ? n : n - 65536;
    };
    const auto hint = [&]() -> Ja2PanelCommand {
        if (s.hints != 0 && s.hint != 0)
            return {PanelAction_Hint, 0, static_cast<uint16_t>(b + offset - 100), 0, 0, 0};
        return {PanelAction_Stop, 0, 0, 0, 0, 0};
    };
    const auto message = [&]() -> Ja2PanelCommand {
        return {PanelAction_Message, l, b + offset, 0, 0, 0};
    };

    Ja2PanelCommand expected{PanelAction_Stop, 0, 0, 0, 0, 0};
    switch (s.previous) {
    case 0:
    case 4:
    case 5:
        if (s.previous == 0 && s.panel != 0)
            expected = {PanelAction_PanelLight, pl, pt, pr, pb, 0};
        else if (s.previous == 4 && s.title != 0)
            expected = {PanelAction_Title, 0, static_cast<uint16_t>(pt + offset), 0, 0, 0};
        else if (s.display == 0 || s.message == 0)
            expected = hint();
        else if (s.restore != 0)
            expected = {PanelAction_Restore, signed16(l), signed16(b), signed16(r - l), offset, 0};
        else
            expected = message();
        break;
    case 1:
        expected = {PanelAction_PanelDark, pl + 1, pt + 1, pr, pb, 0};
        break;
    case 2:
        expected = {PanelAction_PanelCenter, pl + 1, pt + 1, pr - 1, pb - 1, 0};
        break;
    case 3:
        expected = {PanelAction_InvalidatePanel, pl, pt, pr, pb, 0};
        break;
    case 6:
        expected = message();
        break;
    case 7:
        expected = hint();
        break;
    case 20:
        if (s.border != 0)
            expected = {PanelAction_Border, l, t, r, b, rgb(160, 160, 160)};
        else
            expected = {PanelAction_Fill, l, t, s.end, b, rgb(s.red, s.green, s.blue)};
        break;
    case 22:
        expected = {PanelAction_Inset, l + 2, t + 2, r - 2, b - 2, 0};
        break;
    case 23:
        expected = {PanelAction_InnerFill, l + 2, t + 2, s.end, b - 2, rgb(72, 155, 24)};
        break;
    case 21:
    case 24:
        expected = {PanelAction_InvalidateBar, l, t, r, b, 0};
        break;
    case 25:
        expected = {PanelAction_Queue, 0, 0, 0, 0, 0};
        break;
    case 26:
        expected = {PanelAction_End, 0, 0, 0, 0, 0};
        break;
    case 27:
        expected = {PanelAction_Refresh, 0, 0, 0, 0, 0};
        break;
    default:
        break;
    }

    return out.action == expected.action
        && out.left == expected.left && out.top == expected.top
        && out.right == expected.right && out.bottom == expected.bottom
        && out.rgb == expected.rgb;
}

inline bool progressRect(uint16_t width, uint16_t height, float aspect, uint32_t mode, Ja2ProgressRect r) {
    if (r.valid != 1 || width != 1280 || height != 720 || mode > 2 ||
        !(aspect >= 0.0f && aspect <= 65535.0f)) return false;
    const bool match = mode == 1 || (mode == 2 && aspect > float(width) / height);
    const int32_t span = match ? static_cast<int32_t>(height * aspect + 0.5f) : width;
    const int32_t x = (width - span) / 2;
    return r.left == static_cast<int32_t>(x + span * 162.0f / 640.0f + 0.5f) &&
           r.right == static_cast<int32_t>(x + span * 478.0f / 640.0f + 0.5f) &&
           r.top == static_cast<int32_t>(height * 427.0f / 480.0f + 0.5f) &&
           r.bottom == static_cast<int32_t>(height * 443.0f / 480.0f + 0.5f);
}

inline bool progressFill(double start, double end, uint32_t percentage, uint16_t left, uint16_t right,
                         Ja2ProgressFill f) {
    const double actual = start + (end - start) * percentage * 0.01;
    const double last = std::round(actual * 100.0);
    const double edge = left + std::round(actual * (right - left));
    if (f.valid != 1 || !(last >= INT32_MIN && last <= INT32_MAX && edge >= INT32_MIN && edge <= INT32_MAX))
        return false;
    return f.last == static_cast<int32_t>(last) * 0.01 &&
           f.end == (edge < left ? left : edge > right ? right : static_cast<int32_t>(edge));
}

inline bool progressDelay(uint8_t enabled, uint32_t seconds, uint16_t hint, Ja2ProgressDelay d) {
    const bool wait = enabled && seconds && hint;
    return d.wait == wait && d.millis == (wait ? seconds * 1000u : 0u);
}

inline bool loadingRender(uint8_t phase, uint8_t value, uint8_t action) {
    constexpr uint8_t failed[] = {1, 4, 4, 7, 7, 6, 7, 0};
    constexpr uint8_t passed[] = {3, 2, 5, 7, 7, 6, 7, 0};
    return phase < 8 && (value ? passed : failed)[phase] == action;
}

inline bool loadingRect(uint16_t width, uint16_t height, float aspect, uint32_t mode, Ja2LoadingRect r) {
    if (!width || width > 32768 || !height || height > 32768 ||
        !(aspect >= 1.0f / 65535.0f && aspect <= 65535.0f) || mode > 2)
        return false;
    int32_t left = 0;
    if (mode == 1 || (mode == 2 && aspect > static_cast<float>(width) / height)) {
        const volatile float scaled = height * aspect;
        left = (static_cast<int32_t>(width) - static_cast<int32_t>(scaled + 0.5f)) / 2;
    }
    return r.left == left && r.right == width - left && r.bottom == height;
}

inline bool loadingId(uint8_t phase, uint8_t sector, int8_t depth, uint8_t night, uint8_t value,
                      Ja2LoadingChoice step) {
    if ((step.action && step.id) || step.id > 48 || step.action > 5) return false;
    switch (phase) {
    case 0:
        if (value) return step.action == 1;
        if (depth) return !step.action && step.id >= 18 && step.id <= 20;
        if (sector == 8) return step.action == 3;
        return (!step.action && step.id <= 42) || step.action == 4;
    case 1:
        return value ? step.action == 2 : !step.action && step.id == (depth ? 48 : night ? 44 : 43);
    case 2:
        return !step.action && step.id == (value ? 45 : night ? 44 : 43);
    case 3:
        return !step.action && step.id == (value ? 17 : night ? 36 : 35);
    case 4:
        return !value ? step.action == 5 : !step.action && step.id >= 1 && step.id <= 16;
    case 5:
        return !step.action && step.id == (night ? 11 : 2) + (value != 0);
    default:
        return false;
    }
}

inline bool loadingSource(uint8_t id, uint8_t named, Ja2LoadingSource step) {
    const unsigned route = !named || id < 43 || id > 48 ? 0u : id == 45 ? 1u : id == 48 ? 2u : 3u;
    return step.route == route && step.fixed == (id <= 42 ? id : 0);
}

inline bool loadingField(uint8_t id, uint8_t alternate, uint8_t hasFormat, Ja2LoadingField step) {
    if (alternate && (id == 43 || id == 44)) id += 3;
    return step.id == id && step.use_format == (alternate && hasFormat) &&
           step.field == (id == 43 ? 1 : id == 46 ? 2 : id == 44 || id == 47 ? 3 : 0);
}

inline bool loadingCandidate(uint32_t resolution, uint8_t attempt, Ja2LoadingCandidate step) {
    const unsigned index = (resolution < 25 ? resolution : 25u) + attempt / 2;
    if (index > 25 || step.format != 1 + attempt % 2 || step.probe != (index < 25 || attempt % 2 == 0))
        return false;
    if (step.length > 10 || (step.length == 0) != (index == 0 || index == 25)) return false;
    for (unsigned i = 0; i < 10; ++i)
        if ((step.suffix[i] == 0) != (i >= step.length)) return false;
    return true;
}

inline bool fadeRequest(uint8_t incoming, uint8_t requested, Ja2FadeRequest step) {
    if (!requested) return !step.begin && !step.kind && !step.delay && !step.value;
    return step.begin == 1 && step.kind == (incoming ? 12 : 5) && step.delay == 5 && step.value == 35;
}

inline bool fadeCallback(uint8_t incoming, uint8_t done, uint8_t hook, Ja2FadeCallback step) {
    return step.consume == (done != 0) && step.invoke == (done && hook) &&
           step.clear == (done && (incoming || hook)) && step.success == step.clear;
}

inline bool fadeSetup(int8_t kind, Ja2FadeSetup step) {
    return (kind == 12 || kind == 5) && step.active == 1 && step.prepare == (kind == 12) &&
           step.shown == -1 && step.limit == (kind == 12 ? 8 : 10);
}

inline bool fadeStep(int16_t count, int16_t limit, int8_t kind, Ja2FadeStep step) {
    const auto next = static_cast<int16_t>(count + 1);
    return step.count == next && step.finish == (next > limit) && step.black == (next > limit && kind == 5);
}

inline bool screenStep(uint8_t phase, uint32_t first, uint32_t second, uint8_t flags, Ja2ScreenStep step) {
    constexpr uint32_t error = 3, game = 5, map = 9, laptop = 10, message = 14, chat = 28;
    const auto overlay = [](uint32_t id) { return id == message || id == chat; };
    if (phase == 0) {
        if (flags > 7 || step.error != (flags & 1u) || step.message != ((flags >> 1) & 1u) ||
            step.chat != ((flags >> 2) & 1u)) return false;
        if (step.error) first = error;
        if (step.message) second = message;
        if (step.chat) second = chat;
        if (second == 0xffffu) return step.action == ScreenAction_Dispatch;
        if (first != second) {
            if (first == map && !overlay(second)) return step.action == ScreenAction_EndMap;
            if (first == laptop) return step.action == ScreenAction_ExitLaptop;
        }
        return step.action == ScreenAction_Pending;
    }
    if (flags || step.error || step.message || step.chat) return false;
    switch (phase) {
    case 1:
    case 2: return step.action == (first != second ? ScreenAction_Notify : ScreenAction_Keep);
    case 3: return step.action == (overlay(first) || overlay(second) ? ScreenAction_Keep : ScreenAction_ResetHelp);
    case 4: return step.action == (first == map && second != UINT32_MAX ? ScreenAction_StopRain : ScreenAction_Keep);
    case 5:
        if (first == message) return step.action == ScreenAction_Keep;
        if (first == game) return step.action == (second == UINT32_MAX ? ScreenAction_StartSteady : ScreenAction_Keep);
        return step.action == (second == UINT32_MAX ? ScreenAction_StopFire : ScreenAction_StopSteadyAndFire);
    default: return false;
    }
}

inline unsigned screenBucket(uint8_t phase, ScreenAction action) {
    switch (phase) {
    case 0: return unsigned(action) - unsigned(ScreenAction_Dispatch);
    case 1: return 4u + (action == ScreenAction_Notify);
    case 2: return 6u + (action == ScreenAction_Notify);
    case 3: return 8u + (action == ScreenAction_ResetHelp);
    case 4: return 10u + (action == ScreenAction_StopRain);
    case 5: return action == ScreenAction_Keep ? 12u : 13u + unsigned(action) - unsigned(ScreenAction_StartSteady);
    default: return 16;
    }
}

inline bool mainStep(uint8_t phase, uint8_t value, uint8_t failed, Ja2MainStep step) {
    if (failed || step.failed) return false;
    switch (phase) {
    case 0: return !value && step.action == MainAction_Validate;
    case 1: return !value && step.action == MainAction_Setup;
    case 2: return value <= 1 && step.action == (value ? MainAction_Splash : MainAction_Activate);
    case 3: return value <= 1 && step.action == (value ? MainAction_Frame : MainAction_Finish);
    case 4: return value == 3 && step.action == MainAction_Shutdown;
    case 5: return !value && step.action == MainAction_Restore;
    case 6: return !value && step.action == MainAction_Done;
    default: return false;
    }
}


inline bool matches(uint8_t previous, uint8_t answer, PlatformAction observed) {
    if (previous < PlatformAction_Boot || previous > PlatformAction_CreateFrame ||
        previous == PlatformAction_FailArguments)
        return false;
    const auto branch = [&](PlatformAction yes, PlatformAction no) {
        return answer <= 1 && observed == (answer ? yes : no);
    };
    switch (previous) {
    case PlatformAction_CheckArguments:
        return branch(PlatformAction_FailArguments, PlatformAction_Validate);
    case PlatformAction_CheckStructure:
        return branch(PlatformAction_LoadStructure, PlatformAction_CheckXml);
    case PlatformAction_CheckXml:
        return branch(PlatformAction_CheckExport, PlatformAction_Splash);
    case PlatformAction_CheckExport:
        return branch(PlatformAction_Export, PlatformAction_Import);
    case PlatformAction_CheckNoSound:
        return branch(PlatformAction_DisableSound, PlatformAction_Sound);
    case PlatformAction_CheckShuttingDown:
        return branch(PlatformAction_Done, PlatformAction_MarkStopped);
    case PlatformAction_CheckGameClock:
        return branch(PlatformAction_StopGameClock, PlatformAction_CheckStreams);
    case PlatformAction_CheckStreams:
        return branch(PlatformAction_ServiceStreams, PlatformAction_CheckGame);
    case PlatformAction_CheckGame:
        return branch(PlatformAction_StopGame, PlatformAction_CheckAttempt);
    case PlatformAction_CheckAttempt:
        return branch(PlatformAction_CloseLua, PlatformAction_CheckSound);
    case PlatformAction_CheckSound:
        return branch(PlatformAction_StopSound, PlatformAction_CheckMusic);
    case PlatformAction_CheckMusic:
        return branch(PlatformAction_StopMusic, PlatformAction_CheckFonts);
    case PlatformAction_CheckFonts:
        return branch(PlatformAction_StopFonts, PlatformAction_CheckClock);
    case PlatformAction_CheckClock:
        return branch(PlatformAction_StopClock, PlatformAction_CheckInput);
    case PlatformAction_CheckInput:
        return branch(PlatformAction_StopInput, PlatformAction_CheckVideo);
    case PlatformAction_CheckVideo:
        return branch(PlatformAction_StopVideo, PlatformAction_StopSurfaces);
    case PlatformAction_CheckObjects:
        return branch(PlatformAction_StopObjects, PlatformAction_CheckFile);
    case PlatformAction_CheckFile:
        return branch(PlatformAction_StopFile, PlatformAction_CheckVfs);
    case PlatformAction_CheckVfs:
        return branch(PlatformAction_FlushLog, PlatformAction_CheckMemory);
    case PlatformAction_CheckMemory:
        return branch(PlatformAction_StopMemory, PlatformAction_CheckDebug);
    case PlatformAction_CheckDebug:
        return branch(PlatformAction_StopDebug, PlatformAction_Done);
    case PlatformAction_CheckClockExists:
        return branch(PlatformAction_Done, PlatformAction_CreateClock);
    case PlatformAction_Game:
    case PlatformAction_StopDebug:
    case PlatformAction_CreateFrame:
        return answer == 2 && observed == PlatformAction_Done;
    default:
        return answer == 2 && observed == previous + 1;
    }
}
}
