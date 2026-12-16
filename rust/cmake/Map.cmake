find_package(Corrosion 0.5 REQUIRED CONFIG)
find_program(P710_CBINDGEN cbindgen REQUIRED)

set(_p710_map_crate "${CMAKE_CURRENT_LIST_DIR}/../ja2-map-ffi")
corrosion_import_crate(MANIFEST_PATH "${_p710_map_crate}/Cargo.toml"
  CRATES ja2_map_ffi FLAGS --offline --locked)

set(_p710_map_include "${CMAKE_CURRENT_BINARY_DIR}/generated")
set(_p710_map_header "${_p710_map_include}/ja2_map.h")
add_custom_command(OUTPUT "${_p710_map_header}"
  COMMAND "${CMAKE_COMMAND}" -E make_directory "${_p710_map_include}"
  COMMAND "${CMAKE_COMMAND}" -E env CARGO_NET_OFFLINE=true
    "${P710_CBINDGEN}" --config "${_p710_map_crate}/cbindgen.toml"
    --crate ja2_map_ffi --output "${_p710_map_header}" "${_p710_map_crate}"
  DEPENDS "${_p710_map_crate}/src/lib.rs" "${_p710_map_crate}/Cargo.toml"
    "${_p710_map_crate}/cbindgen.toml"
    "${_p710_map_crate}/src/display.rs"
    "${_p710_map_crate}/../ja2-core/src/map/display.rs"
    "${_p710_map_crate}/src/geometry.rs"
    "${_p710_map_crate}/../ja2-core/src/map/geometry.rs"
    "${_p710_map_crate}/src/time.rs"
    "${_p710_map_crate}/../ja2-core/src/map/time.rs"
    "${_p710_map_crate}/src/messages.rs"
    "${_p710_map_crate}/../ja2-core/src/map/messages.rs"
    "${_p710_map_crate}/src/highlight.rs"
    "${_p710_map_crate}/../ja2-core/src/map/highlight.rs"
    "${_p710_map_crate}/src/panel.rs"
    "${_p710_map_crate}/../ja2-core/src/map/panel.rs"
    "${_p710_map_crate}/src/selection.rs"
    "${_p710_map_crate}/../ja2-core/src/map/selection.rs"
    "${_p710_map_crate}/src/roster.rs"
    "${_p710_map_crate}/../ja2-core/src/map/roster.rs"
    "${_p710_map_crate}/../ja2-core/src/map.rs"
    "${_p710_map_crate}/../ja2-core/src/lib.rs"
    "${_p710_map_crate}/../ja2-core/Cargo.toml"
    "${_p710_map_crate}/../Cargo.toml" "${_p710_map_crate}/../Cargo.lock"
  VERBATIM)
add_custom_target(p710_rust_map_header DEPENDS "${_p710_map_header}")
add_dependencies(ja2_map_ffi p710_rust_map_header)
target_include_directories(ja2_map_ffi INTERFACE "${_p710_map_include}")
