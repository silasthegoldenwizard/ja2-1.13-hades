find_package(Corrosion 0.5 REQUIRED CONFIG)
find_program(P710_CBINDGEN cbindgen REQUIRED)

set(_p710_input_crate "${CMAKE_CURRENT_LIST_DIR}/../ja2-input-ffi")
corrosion_import_crate(MANIFEST_PATH "${_p710_input_crate}/Cargo.toml"
  CRATES ja2_input_ffi FLAGS --offline --locked)

set(_p710_input_include "${CMAKE_CURRENT_BINARY_DIR}/generated")
set(_p710_input_header "${_p710_input_include}/ja2_input.h")
add_custom_command(OUTPUT "${_p710_input_header}"
  COMMAND "${CMAKE_COMMAND}" -E make_directory "${_p710_input_include}"
  COMMAND "${CMAKE_COMMAND}" -E env CARGO_NET_OFFLINE=true
    "${P710_CBINDGEN}" --config "${_p710_input_crate}/cbindgen.toml"
    --crate ja2_input_ffi --output "${_p710_input_header}" "${_p710_input_crate}"
  DEPENDS "${_p710_input_crate}/src/lib.rs" "${_p710_input_crate}/src/ring.rs"
    "${_p710_input_crate}/src/clip.rs"
    "${_p710_input_crate}/src/confine.rs"
    "${_p710_input_crate}/src/coords.rs"
    "${_p710_input_crate}/src/control.rs"
    "${_p710_input_crate}/src/caption.rs"
    "${_p710_input_crate}/src/canvas.rs"
    "${_p710_input_crate}/src/decor.rs"
    "${_p710_input_crate}/src/flow.rs"
    "${_p710_input_crate}/src/parts.rs"
    "${_p710_input_crate}/src/pictures.rs"
    "${_p710_input_crate}/src/sweep.rs"
    "${_p710_input_crate}/src/style.rs"
    "${_p710_input_crate}/src/pick.rs"
    "${_p710_input_crate}/src/region.rs"
    "${_p710_input_crate}/src/registry.rs"
    "${_p710_input_crate}/src/focus.rs"
    "${_p710_input_crate}/src/help.rs" "${_p710_input_crate}/src/keyboard.rs" "${_p710_input_crate}/Cargo.toml"
    "${_p710_input_crate}/cbindgen.toml"
    "${_p710_input_crate}/../ja2-core/src/input.rs"
    "${_p710_input_crate}/../ja2-core/src/input/buttons.rs"
    "${_p710_input_crate}/../ja2-core/src/input/buttons/control.rs"
    "${_p710_input_crate}/../ja2-core/src/input/buttons/caption.rs"
    "${_p710_input_crate}/../ja2-core/src/input/buttons/canvas.rs"
    "${_p710_input_crate}/../ja2-core/src/input/buttons/decor.rs"
    "${_p710_input_crate}/../ja2-core/src/input/buttons/flow.rs"
    "${_p710_input_crate}/../ja2-core/src/input/buttons/parts.rs"
    "${_p710_input_crate}/../ja2-core/src/input/buttons/pictures.rs"
    "${_p710_input_crate}/../ja2-core/src/input/buttons/sweep.rs"
    "${_p710_input_crate}/../ja2-core/src/input/buttons/style.rs"
    "${_p710_input_crate}/../ja2-core/src/input/clip.rs"
    "${_p710_input_crate}/../ja2-core/src/input/confine.rs"
    "${_p710_input_crate}/../ja2-core/src/input/coords.rs"
    "${_p710_input_crate}/../ja2-core/src/input/focus.rs"
    "${_p710_input_crate}/../ja2-core/src/input/help.rs"
    "${_p710_input_crate}/../ja2-core/src/input/keyboard.rs"
    "${_p710_input_crate}/../ja2-core/src/input/layout.rs"
    "${_p710_input_crate}/../ja2-core/src/input/mouse.rs"
    "${_p710_input_crate}/../ja2-core/src/input/pick.rs"
    "${_p710_input_crate}/../ja2-core/src/input/queue.rs"
    "${_p710_input_crate}/../ja2-core/src/input/region.rs"
    "${_p710_input_crate}/../ja2-core/src/input/registry.rs"
    "${_p710_input_crate}/../ja2-core/src/lib.rs"
    "${_p710_input_crate}/../ja2-core/Cargo.toml"
    "${_p710_input_crate}/../Cargo.toml" "${_p710_input_crate}/../Cargo.lock"
  VERBATIM)
add_custom_target(p710_rust_input_header DEPENDS "${_p710_input_header}")
add_dependencies(ja2_input_ffi p710_rust_input_header)
target_include_directories(ja2_input_ffi INTERFACE "${_p710_input_include}")
