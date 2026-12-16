find_package(Corrosion 0.5 REQUIRED CONFIG)
find_program(P710_CBINDGEN cbindgen REQUIRED)

set(_p710_ini_crate "${CMAKE_CURRENT_LIST_DIR}/../ja2-ini-ffi")
corrosion_import_crate(MANIFEST_PATH "${_p710_ini_crate}/Cargo.toml"
  CRATES ja2_ini_ffi FLAGS --offline --locked)

set(_p710_ini_include "${CMAKE_CURRENT_BINARY_DIR}/generated")
set(_p710_ini_header "${_p710_ini_include}/ja2_ini.h")
add_custom_command(OUTPUT "${_p710_ini_header}"
  COMMAND "${CMAKE_COMMAND}" -E make_directory "${_p710_ini_include}"
  COMMAND "${CMAKE_COMMAND}" -E env CARGO_NET_OFFLINE=true
    "${P710_CBINDGEN}" --config "${_p710_ini_crate}/cbindgen.toml"
    --crate ja2_ini_ffi --output "${_p710_ini_header}" "${_p710_ini_crate}"
  DEPENDS "${_p710_ini_crate}/src/lib.rs" "${_p710_ini_crate}/Cargo.toml"
    "${_p710_ini_crate}/cbindgen.toml"
    "${_p710_ini_crate}/src/layers.rs"
    "${_p710_ini_crate}/src/mount.rs"
    "${_p710_ini_crate}/src/runtime.rs"
    "${_p710_ini_crate}/src/numbers.rs"
    "${_p710_ini_crate}/../ja2-formats/src/ini/numbers.rs"
    "${_p710_ini_crate}/../ja2-formats/src/ini/layers.rs"
    "${_p710_ini_crate}/../ja2-formats/src/ini/mount.rs"
    "${_p710_ini_crate}/../ja2-formats/src/ini/runtime.rs"
    "${_p710_ini_crate}/../ja2-formats/src/ini.rs"
    "${_p710_ini_crate}/../ja2-formats/src/lib.rs"
    "${_p710_ini_crate}/../ja2-formats/Cargo.toml"
    "${_p710_ini_crate}/../Cargo.toml" "${_p710_ini_crate}/../Cargo.lock"
  VERBATIM)
add_custom_target(p710_rust_ini_header DEPENDS "${_p710_ini_header}")
add_dependencies(ja2_ini_ffi p710_rust_ini_header)
target_include_directories(ja2_ini_ffi INTERFACE "${_p710_ini_include}")
