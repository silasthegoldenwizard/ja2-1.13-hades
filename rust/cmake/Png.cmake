find_package(Corrosion 0.5 REQUIRED CONFIG)
find_program(P710_CBINDGEN cbindgen REQUIRED)

set(_p710_png_crate "${CMAKE_CURRENT_LIST_DIR}/../ja2-png-ffi")
corrosion_import_crate(MANIFEST_PATH "${_p710_png_crate}/Cargo.toml"
  CRATES ja2_png_ffi FLAGS --offline --locked)

set(_p710_png_include "${CMAKE_CURRENT_BINARY_DIR}/generated")
set(_p710_png_header "${_p710_png_include}/ja2_png.h")
add_custom_command(OUTPUT "${_p710_png_header}"
  COMMAND "${CMAKE_COMMAND}" -E make_directory "${_p710_png_include}"
  COMMAND "${CMAKE_COMMAND}" -E env CARGO_NET_OFFLINE=true
    "${P710_CBINDGEN}" --config "${_p710_png_crate}/cbindgen.toml"
    --crate ja2_png_ffi --output "${_p710_png_header}" "${_p710_png_crate}"
  DEPENDS "${_p710_png_crate}/src/lib.rs" "${_p710_png_crate}/Cargo.toml"
    "${_p710_png_crate}/cbindgen.toml"
    "${_p710_png_crate}/../ja2-formats/src/png.rs"
    "${_p710_png_crate}/../ja2-core/src/palette.rs"
    "${_p710_png_crate}/../ja2-formats/src/lib.rs"
    "${_p710_png_crate}/../ja2-formats/Cargo.toml"
    "${_p710_png_crate}/../Cargo.toml" "${_p710_png_crate}/../Cargo.lock"
  VERBATIM)
add_custom_target(p710_rust_png_header DEPENDS "${_p710_png_header}")
add_dependencies(ja2_png_ffi p710_rust_png_header)
target_include_directories(ja2_png_ffi INTERFACE "${_p710_png_include}")
