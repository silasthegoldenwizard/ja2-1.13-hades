//! Entscheidungen des Videoplayers ohne Übertragung von Zeigern oder Dateinamen.

use ja2_core::platform::player::{self, PlayerOpen, PlayerService, PlayerState};

#[no_mangle]
pub extern "C" fn ja2_platform_player_service(
    previous: u8,
    types: u32,
    shutdown: u8,
) -> PlayerService {
    player::service(previous, types, shutdown)
}

#[no_mangle]
pub extern "C" fn ja2_platform_player_state(current: u32, smk: u8, bink: u8) -> PlayerState {
    player::state(current, smk, bink)
}

#[no_mangle]
pub extern "C" fn ja2_platform_player_open(previous: u8, value: u8) -> PlayerOpen {
    player::open(previous, value)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn forwards_integer_arguments() {
        assert_eq!(ja2_platform_player_service(0, 2, 0), PlayerService::Bink);
        assert_eq!(ja2_platform_player_service(0, 2, 2), PlayerService::Stop);
        assert_eq!(ja2_platform_player_state(2, 0, 2), PlayerState::Bink);
        assert_eq!(ja2_platform_player_open(1, 2), PlayerOpen::Reject);
        assert_eq!(ja2_platform_player_open(1, 0), PlayerOpen::Stop);
    }

    #[test]
    fn handles_integer_extremes() {
        assert_eq!(
            ja2_platform_player_service(u8::MAX, u32::MAX, u8::MAX),
            PlayerService::End
        );
        assert_eq!(
            ja2_platform_player_state(u32::MAX, u8::MAX, u8::MAX),
            PlayerState::Invalid
        );
        assert_eq!(
            ja2_platform_player_open(u8::MAX, u8::MAX),
            PlayerOpen::Reject
        );
    }
}
