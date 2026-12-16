find_package(Corrosion 0.5 REQUIRED CONFIG)
find_program(P710_CBINDGEN cbindgen REQUIRED)

set(_p710_stci_crate "${P710_RUST_WORKSPACE}/ja2-stci-ffi")
corrosion_import_crate(MANIFEST_PATH "${_p710_stci_crate}/Cargo.toml"
  CRATES ja2_stci_ffi FLAGS --offline --locked)

set(_p710_stci_include "${CMAKE_CURRENT_BINARY_DIR}/generated")
set(_p710_stci_header "${_p710_stci_include}/ja2_stci.h")
add_custom_command(OUTPUT "${_p710_stci_header}"
  COMMAND "${CMAKE_COMMAND}" -E make_directory "${_p710_stci_include}"
  COMMAND "${CMAKE_COMMAND}" -E env CARGO_NET_OFFLINE=true
    "${P710_CBINDGEN}" --config "${_p710_stci_crate}/cbindgen.toml"
    --crate ja2_stci_ffi --output "${_p710_stci_header}" "${_p710_stci_crate}"
  DEPENDS "${_p710_stci_crate}/src/lib.rs" "${_p710_stci_crate}/Cargo.toml"
    "${_p710_stci_crate}/cbindgen.toml" "${P710_RUST_WORKSPACE}/Cargo.toml"
    "${P710_RUST_WORKSPACE}/Cargo.lock"
  VERBATIM)
add_custom_target(p710_rust_stci_header DEPENDS "${_p710_stci_header}")
add_dependencies(ja2_stci_ffi p710_rust_stci_header)
target_include_directories(ja2_stci_ffi INTERFACE "${_p710_stci_include}")
target_compile_definitions(p710_images PRIVATE P710_RUST_STCI)
target_link_libraries(p710_images PRIVATE ja2_stci_ffi)
