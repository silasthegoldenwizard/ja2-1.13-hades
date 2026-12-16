find_package(Corrosion 0.5 REQUIRED CONFIG)
find_program(P710_CBINDGEN cbindgen REQUIRED)

set(_p710_tactical_crate "${P710_RUST_WORKSPACE}/ja2-tactical-ffi")
corrosion_import_crate(MANIFEST_PATH "${_p710_tactical_crate}/Cargo.toml"
  CRATES ja2_tactical_ffi FLAGS --offline --locked)

set(_p710_tactical_include "${CMAKE_CURRENT_BINARY_DIR}/generated")
set(_p710_tactical_header "${_p710_tactical_include}/ja2_tactical.h")
add_custom_command(OUTPUT "${_p710_tactical_header}"
  COMMAND "${CMAKE_COMMAND}" -E make_directory "${_p710_tactical_include}"
  COMMAND "${CMAKE_COMMAND}" -E env CARGO_NET_OFFLINE=true
    "${P710_CBINDGEN}" --config "${_p710_tactical_crate}/cbindgen.toml"
    --crate ja2_tactical_ffi --output "${_p710_tactical_header}" "${_p710_tactical_crate}"
  DEPENDS "${_p710_tactical_crate}/src/lib.rs" "${_p710_tactical_crate}/Cargo.toml"
    "${_p710_tactical_crate}/cbindgen.toml" "${P710_RUST_WORKSPACE}/ja2-core/src/lib.rs"
    "${P710_RUST_WORKSPACE}/ja2-core/src/capable_enemy.rs"
    "${P710_RUST_WORKSPACE}/ja2-core/src/counter_force.rs"
    "${P710_RUST_WORKSPACE}/ja2-core/Cargo.toml" "${P710_RUST_WORKSPACE}/Cargo.toml"
    "${P710_RUST_WORKSPACE}/Cargo.lock"
  VERBATIM)
add_custom_target(p710_rust_tactical_header DEPENDS "${_p710_tactical_header}")
add_dependencies(ja2_tactical_ffi p710_rust_tactical_header)
target_include_directories(ja2_tactical_ffi INTERFACE "${_p710_tactical_include}")
