find_package(Corrosion 0.5 REQUIRED CONFIG)
find_program(P710_CBINDGEN cbindgen REQUIRED)

set(_p710_slf_crate "${P710_RUST_WORKSPACE}/ja2-slf-ffi")
corrosion_import_crate(MANIFEST_PATH "${_p710_slf_crate}/Cargo.toml"
  CRATES ja2_slf_ffi FLAGS --offline --locked)

set(_p710_rust_include "${CMAKE_CURRENT_BINARY_DIR}/generated")
set(_p710_rust_header "${_p710_rust_include}/ja2_rust.h")
add_custom_command(OUTPUT "${_p710_rust_header}"
  COMMAND "${CMAKE_COMMAND}" -E make_directory "${_p710_rust_include}"
  COMMAND "${CMAKE_COMMAND}" -E env CARGO_NET_OFFLINE=true
    "${P710_CBINDGEN}" --config "${_p710_slf_crate}/cbindgen.toml"
    --crate ja2_slf_ffi --output "${_p710_rust_header}" "${_p710_slf_crate}"
  DEPENDS "${_p710_slf_crate}/src/lib.rs" "${_p710_slf_crate}/Cargo.toml"
    "${_p710_slf_crate}/cbindgen.toml" "${_p710_slf_crate}/ABI.md"
    "${P710_RUST_WORKSPACE}/Cargo.toml" "${P710_RUST_WORKSPACE}/Cargo.lock"
  VERBATIM)
add_custom_target(p710_rust_slf_header DEPENDS "${_p710_rust_header}")
add_dependencies(bfVFS p710_rust_slf_header)
target_include_directories(bfVFS PRIVATE "${_p710_rust_include}")
target_compile_definitions(bfVFS PRIVATE P710_RUST_SLF)
target_link_libraries(bfVFS PRIVATE ja2_slf_ffi)
