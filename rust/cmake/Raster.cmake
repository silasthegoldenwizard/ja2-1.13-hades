find_package(Corrosion 0.5 REQUIRED CONFIG)
find_program(P710_CBINDGEN cbindgen REQUIRED)

set(_p710_raster_crate "${CMAKE_CURRENT_LIST_DIR}/../ja2-raster-ffi")
corrosion_import_crate(MANIFEST_PATH "${_p710_raster_crate}/Cargo.toml"
  CRATES ja2_raster_ffi FLAGS --offline --locked)

set(_p710_raster_include "${CMAKE_CURRENT_BINARY_DIR}/generated")
set(_p710_raster_header "${_p710_raster_include}/ja2_raster.h")
add_custom_command(OUTPUT "${_p710_raster_header}"
  COMMAND "${CMAKE_COMMAND}" -E make_directory "${_p710_raster_include}"
  COMMAND "${CMAKE_COMMAND}" -E env CARGO_NET_OFFLINE=true
    "${P710_CBINDGEN}" --config "${_p710_raster_crate}/cbindgen.toml"
    --crate ja2_raster_ffi --output "${_p710_raster_header}" "${_p710_raster_crate}"
  DEPENDS "${_p710_raster_crate}/src/lib.rs" "${_p710_raster_crate}/Cargo.toml"
    "${_p710_raster_crate}/cbindgen.toml"
    "${_p710_raster_crate}/../ja2-formats/src/pcx_tga.rs"
    "${_p710_raster_crate}/../ja2-formats/src/lib.rs"
    "${_p710_raster_crate}/../ja2-formats/Cargo.toml"
    "${_p710_raster_crate}/../Cargo.toml" "${_p710_raster_crate}/../Cargo.lock"
  VERBATIM)
add_custom_target(p710_rust_raster_header DEPENDS "${_p710_raster_header}")
add_dependencies(ja2_raster_ffi p710_rust_raster_header)
target_include_directories(ja2_raster_ffi INTERFACE "${_p710_raster_include}")
