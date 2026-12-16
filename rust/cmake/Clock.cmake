find_package(Corrosion 0.5 REQUIRED CONFIG)
find_program(P710_CBINDGEN cbindgen REQUIRED)

set(_p710_clock_crate "${P710_RUST_WORKSPACE}/ja2-clock-ffi")
corrosion_import_crate(MANIFEST_PATH "${_p710_clock_crate}/Cargo.toml"
  CRATES ja2_clock_ffi FLAGS --offline --locked)

set(_p710_clock_include "${CMAKE_CURRENT_BINARY_DIR}/generated")
set(_p710_clock_header "${_p710_clock_include}/ja2_clock.h")
add_custom_command(OUTPUT "${_p710_clock_header}"
  COMMAND "${CMAKE_COMMAND}" -E make_directory "${_p710_clock_include}"
  COMMAND "${CMAKE_COMMAND}" -E env CARGO_NET_OFFLINE=true
    "${P710_CBINDGEN}" --config "${_p710_clock_crate}/cbindgen.toml"
    --crate ja2_clock_ffi --output "${_p710_clock_header}" "${_p710_clock_crate}"
  DEPENDS "${_p710_clock_crate}/src/lib.rs" "${_p710_clock_crate}/Cargo.toml"
    "${_p710_clock_crate}/cbindgen.toml" "${P710_RUST_WORKSPACE}/Cargo.toml"
    "${P710_RUST_WORKSPACE}/Cargo.lock"
  VERBATIM)
add_custom_target(p710_rust_clock_header DEPENDS "${_p710_clock_header}")
add_dependencies(ja2_clock_ffi p710_rust_clock_header)
target_include_directories(ja2_clock_ffi INTERFACE "${_p710_clock_include}")
