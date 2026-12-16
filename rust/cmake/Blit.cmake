find_package(Corrosion 0.5 REQUIRED CONFIG)
find_program(P710_CBINDGEN cbindgen REQUIRED)

set(_p710_blit_crate "${CMAKE_CURRENT_LIST_DIR}/../ja2-blit-ffi")
corrosion_import_crate(MANIFEST_PATH "${_p710_blit_crate}/Cargo.toml"
  CRATES ja2_blit_ffi FLAGS --offline --locked)

set(_p710_blit_include "${CMAKE_CURRENT_BINARY_DIR}/generated")
set(_p710_blit_header "${_p710_blit_include}/ja2_blit.h")
add_custom_command(OUTPUT "${_p710_blit_header}"
  COMMAND "${CMAKE_COMMAND}" -E make_directory "${_p710_blit_include}"
  COMMAND "${CMAKE_COMMAND}" -E env CARGO_NET_OFFLINE=true
    "${P710_CBINDGEN}" --config "${_p710_blit_crate}/cbindgen.toml"
    --crate ja2_blit_ffi --output "${_p710_blit_header}" "${_p710_blit_crate}"
  DEPENDS "${_p710_blit_crate}/src/lib.rs" "${_p710_blit_crate}/src/etrle.rs"
    "${_p710_blit_crate}/src/scroll.rs" "${_p710_blit_crate}/src/scroll_ffi.rs"
    "${_p710_blit_crate}/src/cursor.rs" "${_p710_blit_crate}/src/cursor_ffi.rs"
    "${_p710_blit_crate}/src/viewport.rs" "${_p710_blit_crate}/src/video.rs"
    "${_p710_blit_crate}/src/surface/image.rs"
    "${_p710_blit_crate}/src/surface.rs" "${_p710_blit_crate}/src/surface_ffi.rs"
    "${_p710_blit_crate}/Cargo.toml"
    "${_p710_blit_crate}/cbindgen.toml" "${_p710_blit_crate}/../Cargo.toml"
    "${_p710_blit_crate}/../Cargo.lock"
  VERBATIM)
add_custom_target(p710_rust_blit_header DEPENDS "${_p710_blit_header}")
add_dependencies(ja2_blit_ffi p710_rust_blit_header)
target_include_directories(ja2_blit_ffi INTERFACE "${_p710_blit_include}")

function(p710_add_blit_comparison target)
  add_executable(${target} "${_p710_blit_crate}/tests/compare.cpp")
  target_compile_features(${target} PRIVATE cxx_std_17)
  target_link_libraries(${target} PRIVATE ja2_blit_ffi
    p710_raw_blitters p710_world_blitters p710_background p710_render p710_resources
    p710_images p710_fileman p710_fileman_vfs bfVFS)
endfunction()
