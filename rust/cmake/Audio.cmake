find_package(Corrosion 0.5 REQUIRED CONFIG)
find_program(P710_CBINDGEN cbindgen REQUIRED)

set(_p710_audio_crate "${CMAKE_CURRENT_LIST_DIR}/../ja2-audio-ffi")
corrosion_import_crate(MANIFEST_PATH "${_p710_audio_crate}/Cargo.toml"
  CRATES ja2_audio_ffi FLAGS --offline --locked)

set(_p710_audio_include "${CMAKE_CURRENT_BINARY_DIR}/generated")
set(_p710_audio_header "${_p710_audio_include}/ja2_audio.h")
add_custom_command(OUTPUT "${_p710_audio_header}"
  COMMAND "${CMAKE_COMMAND}" -E make_directory "${_p710_audio_include}"
  COMMAND "${CMAKE_COMMAND}" -E env CARGO_NET_OFFLINE=true
    "${P710_CBINDGEN}" --config "${_p710_audio_crate}/cbindgen.toml"
    --crate ja2_audio_ffi --output "${_p710_audio_header}" "${_p710_audio_crate}"
  DEPENDS "${_p710_audio_crate}/src/lib.rs" "${_p710_audio_crate}/Cargo.toml"
    "${_p710_audio_crate}/cbindgen.toml"
    "${_p710_audio_crate}/src/ambient.rs"
    "${_p710_audio_crate}/../ja2-core/src/audio/ambient.rs"
    "${_p710_audio_crate}/src/channels.rs"
    "${_p710_audio_crate}/src/refill.rs"
    "${_p710_audio_crate}/src/schedule.rs"
    "${_p710_audio_crate}/src/button.rs"
    "${_p710_audio_crate}/src/cache.rs"
    "${_p710_audio_crate}/src/voice.rs"
    "${_p710_audio_crate}/../ja2-core/src/audio/voice.rs"
    "${_p710_audio_crate}/../ja2-core/src/audio/cache.rs"
    "${_p710_audio_crate}/src/decode.rs"
    "${_p710_audio_crate}/../ja2-core/src/decode.rs"
    "${_p710_audio_crate}/src/media.rs"
    "${_p710_audio_crate}/../ja2-core/src/media.rs"
    "${_p710_audio_crate}/src/levels.rs"
    "${_p710_audio_crate}/../ja2-core/src/audio/levels.rs"
    "${_p710_audio_crate}/src/playlist.rs"
    "${_p710_audio_crate}/../ja2-core/src/audio/playlist.rs"
    "${_p710_audio_crate}/src/position.rs"
    "${_p710_audio_crate}/../ja2-core/src/audio/position.rs"
    "${_p710_audio_crate}/src/music.rs"
    "${_p710_audio_crate}/../ja2-core/src/audio/music.rs"
    "${_p710_audio_crate}/src/movie.rs"
    "${_p710_audio_crate}/../ja2-core/src/movie.rs"
    "${_p710_audio_crate}/../ja2-core/src/audio/button.rs"
    "${_p710_audio_crate}/../ja2-core/src/audio/schedule.rs"
    "${_p710_audio_crate}/../ja2-core/src/audio/refill.rs"
    "${_p710_audio_crate}/../ja2-core/src/audio/channels.rs"
    "${_p710_audio_crate}/../ja2-core/src/audio.rs"
    "${_p710_audio_crate}/../ja2-core/src/lib.rs"
    "${_p710_audio_crate}/../ja2-core/Cargo.toml"
    "${_p710_audio_crate}/../Cargo.toml" "${_p710_audio_crate}/../Cargo.lock"
  VERBATIM)
add_custom_target(p710_rust_audio_header DEPENDS "${_p710_audio_header}")
add_dependencies(ja2_audio_ffi p710_rust_audio_header)
target_include_directories(ja2_audio_ffi INTERFACE "${_p710_audio_include}")
