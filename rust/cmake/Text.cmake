find_package(Corrosion 0.5 REQUIRED CONFIG)
find_program(P710_CBINDGEN cbindgen REQUIRED)

set(_p710_text_crate "${P710_RUST_WORKSPACE}/ja2-text-ffi")
corrosion_import_crate(MANIFEST_PATH "${_p710_text_crate}/Cargo.toml"
  CRATES ja2_text_ffi FLAGS --offline --locked)

set(_p710_text_include "${CMAKE_CURRENT_BINARY_DIR}/generated")
set(_p710_text_header "${_p710_text_include}/ja2_text.h")
add_custom_command(OUTPUT "${_p710_text_header}"
  COMMAND "${CMAKE_COMMAND}" -E make_directory "${_p710_text_include}"
  COMMAND "${CMAKE_COMMAND}" -E env CARGO_NET_OFFLINE=true
    "${P710_CBINDGEN}" --config "${_p710_text_crate}/cbindgen.toml"
    --crate ja2_text_ffi --output "${_p710_text_header}" "${_p710_text_crate}"
  DEPENDS "${_p710_text_crate}/src/lib.rs" "${_p710_text_crate}/Cargo.toml"
    "${_p710_text_crate}/cbindgen.toml" "${_p710_text_crate}/README.md"
    "${_p710_text_crate}/src/font_ffi.rs"
    "${P710_RUST_WORKSPACE}/ja2-formats/src/font.rs"
    "${P710_RUST_WORKSPACE}/ja2-formats/src/font/glyph.rs"
    "${P710_RUST_WORKSPACE}/ja2-formats/src/font/markup.rs"
    "${P710_RUST_WORKSPACE}/ja2-formats/src/font/panel.rs"
    "${P710_RUST_WORKSPACE}/ja2-formats/src/lib.rs"
    "${P710_RUST_WORKSPACE}/ja2-formats/src/encrypted_text.rs"
    "${P710_RUST_WORKSPACE}/ja2-formats/src/native_format.rs"
    "${P710_RUST_WORKSPACE}/ja2-formats/src/native_text.rs"
    "${P710_RUST_WORKSPACE}/ja2-formats/src/xml_list.rs"
    "${P710_RUST_WORKSPACE}/ja2-formats/src/xml_map.rs"
    "${P710_RUST_WORKSPACE}/ja2-formats/src/xml_pair.rs"
    "${P710_RUST_WORKSPACE}/ja2-formats/src/xml_record.rs"
    "${P710_RUST_WORKSPACE}/ja2-formats/src/xml_table.rs"
    "${P710_RUST_WORKSPACE}/ja2-formats/src/xml_text.rs"
    "${P710_RUST_WORKSPACE}/ja2-formats/Cargo.toml"
    "${P710_RUST_WORKSPACE}/Cargo.toml" "${P710_RUST_WORKSPACE}/Cargo.lock"
  VERBATIM)
add_custom_target(p710_rust_text_header DEPENDS "${_p710_text_header}")
add_dependencies(ja2_text_ffi p710_rust_text_header)
target_include_directories(ja2_text_ffi INTERFACE "${_p710_text_include}")
