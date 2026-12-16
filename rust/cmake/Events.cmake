find_package(Corrosion 0.5 REQUIRED CONFIG)
find_program(P710_CBINDGEN cbindgen REQUIRED)

set(_p710_event_crate "${CMAKE_CURRENT_LIST_DIR}/../ja2-event-ffi")
corrosion_import_crate(MANIFEST_PATH "${_p710_event_crate}/Cargo.toml"
  CRATES ja2_event_ffi FLAGS --offline --locked)

set(_p710_event_include "${CMAKE_CURRENT_BINARY_DIR}/generated")
set(_p710_event_header "${_p710_event_include}/ja2_event.h")
add_custom_command(OUTPUT "${_p710_event_header}"
  COMMAND "${CMAKE_COMMAND}" -E make_directory "${_p710_event_include}"
  COMMAND "${CMAKE_COMMAND}" -E env CARGO_NET_OFFLINE=true
    "${P710_CBINDGEN}" --config "${_p710_event_crate}/cbindgen.toml"
    --crate ja2_event_ffi --output "${_p710_event_header}" "${_p710_event_crate}"
  DEPENDS "${_p710_event_crate}/src/lib.rs" "${_p710_event_crate}/Cargo.toml"
    "${_p710_event_crate}/cbindgen.toml"
    "${_p710_event_crate}/src/tick.rs"
    "${_p710_event_crate}/src/wire.rs"
    "${_p710_event_crate}/src/control.rs"
    "${_p710_event_crate}/src/environment.rs"
    "${_p710_event_crate}/src/atmosphere.rs"
    "${_p710_event_crate}/../ja2-core/src/events/atmosphere.rs"
    "${_p710_event_crate}/src/forecast.rs"
    "${_p710_event_crate}/../ja2-core/src/events/forecast.rs"
    "${_p710_event_crate}/src/lightning.rs"
    "${_p710_event_crate}/../ja2-core/src/events/lightning.rs"
    "${_p710_event_crate}/src/weather.rs"
    "${_p710_event_crate}/../ja2-core/src/events/weather.rs"
    "${_p710_event_crate}/src/compression.rs"
    "${_p710_event_crate}/src/overlay.rs"
    "${_p710_event_crate}/src/record.rs"
    "${_p710_event_crate}/src/advance.rs"
    "${_p710_event_crate}/src/route.rs"
    "${_p710_event_crate}/src/world.rs"
    "${_p710_event_crate}/../ja2-core/src/events/tick.rs"
    "${_p710_event_crate}/../ja2-core/src/events/wire.rs"
    "${_p710_event_crate}/../ja2-core/src/events/control.rs"
    "${_p710_event_crate}/../ja2-core/src/events/compression.rs"
    "${_p710_event_crate}/../ja2-core/src/events/overlay.rs"
    "${_p710_event_crate}/../ja2-core/src/events/record.rs"
    "${_p710_event_crate}/../ja2-core/src/events/advance.rs"
    "${_p710_event_crate}/src/notice.rs"
    "${_p710_event_crate}/../ja2-core/src/events/notice.rs"
    "${_p710_event_crate}/src/standing.rs"
    "${_p710_event_crate}/../ja2-core/src/events/standing.rs"
    "${_p710_event_crate}/../ja2-core/src/events/route.rs"
    "${_p710_event_crate}/../ja2-core/src/events/world.rs"
    "${_p710_event_crate}/../ja2-core/src/events.rs"
    "${_p710_event_crate}/../ja2-core/src/lib.rs"
    "${_p710_event_crate}/../ja2-core/Cargo.toml"
    "${_p710_event_crate}/../Cargo.toml" "${_p710_event_crate}/../Cargo.lock"
  VERBATIM)
add_custom_target(p710_rust_event_header DEPENDS "${_p710_event_header}")
add_dependencies(ja2_event_ffi p710_rust_event_header)
target_include_directories(ja2_event_ffi INTERFACE "${_p710_event_include}")
