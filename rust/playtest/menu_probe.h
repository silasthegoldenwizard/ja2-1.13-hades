#pragma once
#include "Button System.h"
#include <cstdio>
#include <cstdlib>

extern INT32 iMenuButtons[];
extern INT8 gbHandledMainMenu;
extern BOOLEAN gfMainMenuScreenEntry, gfMainMenuScreenExit, fInitialRender, gfSaveGame;
extern UINT32 guiMainMenuExitScreen;

namespace menu_probe {
static_assert(MAINMENU_SCREEN == 15 && SAVE_LOAD_SCREEN == 17 && GAME_INIT_OPTIONS_SCREEN == 21);

struct Point { int x, y; };
inline Point buttons[6]{};
inline unsigned enabled;
inline unsigned frames, waiting, shade, black, music, visible, entries, renders, transitions;
inline unsigned target, entry, exiting, initial, saving;
inline int choice;

inline void captureButtons()
{
    for (unsigned i = 0; i < 6; ++i) {
        const auto id = iMenuButtons[i];
        if (id < 0 || static_cast<std::size_t>(id) >= ButtonList.size()) std::abort();
        const auto* button = ButtonList[id];
        if (!button || button->UserData[0] != i) std::abort();
        const auto& region = button->Area;
        if (region.RegionTopLeftX >= region.RegionBottomRightX ||
            region.RegionTopLeftY >= region.RegionBottomRightY) std::abort();
        buttons[i] = {(region.RegionTopLeftX + region.RegionBottomRightX) / 2,
                      (region.RegionTopLeftY + region.RegionBottomRightY) / 2};
        if (button->uiFlags & BUTTON_ENABLED) enabled |= 1u << i;
    }
}

struct Before {
    UINT32 fade = guiSplashFrameFade;
    bool entering = gfMainMenuScreenEntry;
    bool render = fInitialRender;

    void after(UINT32 screen) const
    {
        ++frames;
        if (fade) {
            if (screen != MAINMENU_SCREEN) std::abort();
            if (guiSplashFrameFade == fade) ++waiting;
            else if (guiSplashFrameFade != fade - 1) std::abort();
            else if (fade > 2) ++shade;
            else if (fade == 2) ++black;
            else ++music;
            return;
        }
        ++visible;
        if (entering) {
            if (gfMainMenuScreenEntry || gfMainMenuScreenExit) std::abort();
            ++entries;
        }
        if ((entering || render) && !fInitialRender) {
            ++renders;
            captureButtons();
        }
        if (screen != MAINMENU_SCREEN) {
            if (guiMainMenuExitScreen != screen) std::abort();
            ++transitions;
            target = screen;
            entry = gfMainMenuScreenEntry;
            exiting = gfMainMenuScreenExit;
            initial = fInitialRender;
            choice = gbHandledMainMenu;
            saving = gfSaveGame;
        }
    }
};

inline bool finish()
{
    auto* out = std::fopen("menu.dat", "wx");
    if (!out) return false;
    const auto n = std::fprintf(out, "%u %u %u %u %u %u %u %u %u %u %u %u %u %d %u %d %d %d %d %u\n",
                                frames, waiting, shade, black, music, visible, entries, renders,
                                transitions, target, entry, exiting, initial, choice, saving,
                                buttons[0].x, buttons[0].y, buttons[2].x, buttons[2].y, enabled);
    return std::fclose(out) == 0 && n > 0;
}
}
