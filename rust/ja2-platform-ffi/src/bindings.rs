// Nur diese Module bilden die öffentliche Plattform-ABI für cbindgen.
#[path = "../../ja2-core/src/platform/action.rs"]
mod action;
#[path = "../../ja2-core/src/platform/runtime.rs"]
mod main_action;
#[path = "../../ja2-core/src/platform/screen.rs"]
mod screen_action;
#[path = "../../ja2-core/src/platform/menu.rs"]
mod menu_action;
#[path = "../../ja2-core/src/platform/widgets.rs"]
mod widget_action;
#[path = "../../ja2-core/src/platform/intro.rs"]
mod intro_action;
#[path = "../../ja2-core/src/platform/splash.rs"]
mod splash_action;
#[path = "../../ja2-core/src/platform/player.rs"]
mod player_action;
#[path = "../../ja2-core/src/platform/smkaudio.rs"]
mod smkaudio_action;
#[path = "../../ja2-core/src/platform/smkplay.rs"]
mod smkplay_action;
#[path = "../../ja2-core/src/platform/bink.rs"]
mod bink_action;
#[path = "../../ja2-core/src/platform/panel.rs"]
mod panel_action;
#[path = "lib.rs"]
mod bridge;
