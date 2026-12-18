find_package(Corrosion 0.5 REQUIRED CONFIG)
find_program(P710_CBINDGEN cbindgen REQUIRED)

set(_p710_palette_crate "${P710_RUST_WORKSPACE}/ja2-palette-ffi")
corrosion_import_crate(MANIFEST_PATH "${_p710_palette_crate}/Cargo.toml"
  CRATES ja2_palette_ffi FLAGS --offline --locked)

set(_p710_palette_include "${CMAKE_CURRENT_BINARY_DIR}/generated")
set(_p710_palette_header "${_p710_palette_include}/ja2_palette.h")
add_custom_command(OUTPUT "${_p710_palette_header}"
  COMMAND "${CMAKE_COMMAND}" -E make_directory "${_p710_palette_include}"
  COMMAND "${CMAKE_COMMAND}" -E env CARGO_NET_OFFLINE=true
    "${P710_CBINDGEN}" --config "${_p710_palette_crate}/cbindgen.toml"
    --crate ja2_palette_ffi --output "${_p710_palette_header}" "${_p710_palette_crate}"
  DEPENDS "${_p710_palette_crate}/src/lib.rs" "${_p710_palette_crate}/Cargo.toml"
    "${_p710_palette_crate}/cbindgen.toml" "${P710_RUST_WORKSPACE}/ja2-core/src/lib.rs"
    "${P710_RUST_WORKSPACE}/ja2-core/src/palette.rs"
    "${P710_RUST_WORKSPACE}/ja2-core/src/base_light.rs"
    "${P710_RUST_WORKSPACE}/ja2-core/src/light_color.rs"
    "${P710_RUST_WORKSPACE}/ja2-core/src/light_creation.rs"
    "${P710_RUST_WORKSPACE}/ja2-core/src/light_face.rs"
    "${P710_RUST_WORKSPACE}/ja2-core/src/light_layers.rs"
    "${P710_RUST_WORKSPACE}/ja2-core/src/light_pass.rs"
    "${P710_RUST_WORKSPACE}/ja2-core/src/light_path.rs"
    "${P710_RUST_WORKSPACE}/ja2-core/src/light_ray.rs"
    "${P710_RUST_WORKSPACE}/ja2-core/src/light_sprite.rs"
    "${P710_RUST_WORKSPACE}/ja2-core/src/light_structure.rs"
    "${P710_RUST_WORKSPACE}/ja2-core/src/light_template.rs"
    "${P710_RUST_WORKSPACE}/ja2-core/src/light_transfer.rs"
    "${P710_RUST_WORKSPACE}/ja2-core/src/rgb_distribution.rs"
    "${P710_RUST_WORKSPACE}/ja2-core/src/shade_bank.rs"
    "${P710_RUST_WORKSPACE}/ja2-core/src/object_palette.rs"
    "${P710_RUST_WORKSPACE}/ja2-core/src/shade_surfaces.rs"
    "${P710_RUST_WORKSPACE}/ja2-core/src/shade_cache.rs"
    "${P710_RUST_WORKSPACE}/ja2-core/src/wall_pass.rs"
    "${P710_RUST_WORKSPACE}/ja2-core/src/light_tile.rs"
    "${P710_RUST_WORKSPACE}/ja2-core/src/tile_light.rs"
    "${_p710_palette_crate}/src/base_light.rs"
    "${_p710_palette_crate}/src/light_color.rs"
    "${_p710_palette_crate}/src/light_creation.rs"
    "${_p710_palette_crate}/src/light_face.rs"
    "${_p710_palette_crate}/src/light_layers.rs"
    "${_p710_palette_crate}/src/light_pass.rs"
    "${_p710_palette_crate}/src/light_path.rs"
    "${_p710_palette_crate}/src/light_ray.rs"
    "${_p710_palette_crate}/src/light_sprite.rs"
    "${_p710_palette_crate}/src/light_template.rs"
    "${_p710_palette_crate}/src/light_transfer.rs"
    "${_p710_palette_crate}/src/rgb_distribution.rs"
    "${_p710_palette_crate}/src/shade_bank.rs"
    "${_p710_palette_crate}/src/object_palette.rs"
    "${_p710_palette_crate}/src/shade_surfaces.rs"
    "${_p710_palette_crate}/src/shade_cache.rs"
    "${_p710_palette_crate}/src/wall_pass.rs"
    "${_p710_palette_crate}/src/light_world.rs"
    "${P710_RUST_WORKSPACE}/ja2-core/Cargo.toml" "${P710_RUST_WORKSPACE}/Cargo.toml"
    "${P710_RUST_WORKSPACE}/Cargo.lock"
  VERBATIM)
add_custom_target(p710_rust_palette_header DEPENDS "${_p710_palette_header}")
add_dependencies(ja2_palette_ffi p710_rust_palette_header)
target_include_directories(ja2_palette_ffi INTERFACE "${_p710_palette_include}")
