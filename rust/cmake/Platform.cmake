find_package(Corrosion 0.5 REQUIRED CONFIG)
find_program(P710_CBINDGEN cbindgen REQUIRED)

set(_p710_platform_crate "${CMAKE_CURRENT_LIST_DIR}/../ja2-platform-ffi")
corrosion_import_crate(MANIFEST_PATH "${_p710_platform_crate}/Cargo.toml"
  CRATES ja2_platform_ffi FLAGS --offline --locked)

set(_p710_platform_include "${CMAKE_CURRENT_BINARY_DIR}/generated")
set(_p710_platform_header "${_p710_platform_include}/ja2_platform.h")
add_custom_command(OUTPUT "${_p710_platform_header}"
  COMMAND "${CMAKE_COMMAND}" -E make_directory "${_p710_platform_include}"
  COMMAND "${CMAKE_COMMAND}" -E env CARGO_NET_OFFLINE=true
    "${P710_CBINDGEN}" --config "${_p710_platform_crate}/cbindgen.toml"
    --output "${_p710_platform_header}" "${_p710_platform_crate}/src/bindings.rs"
  DEPENDS "${_p710_platform_crate}/src/lib.rs" "${_p710_platform_crate}/Cargo.toml"
    "${_p710_platform_crate}/cbindgen.toml"
    "${_p710_platform_crate}/src/bindings.rs"
    "${_p710_platform_crate}/src/runtime.rs"
    "${_p710_platform_crate}/src/screen.rs"
    "${_p710_platform_crate}/src/fade.rs"
    "${_p710_platform_crate}/src/loading.rs"
    "${_p710_platform_crate}/src/menu.rs"
    "${_p710_platform_crate}/src/widgets.rs"
    "${_p710_platform_crate}/src/intro.rs"
    "${_p710_platform_crate}/src/splash.rs"
    "${_p710_platform_crate}/src/player.rs"
    "${_p710_platform_crate}/src/smkaudio.rs"
    "${_p710_platform_crate}/src/smkplay.rs"
    "${_p710_platform_crate}/src/bink.rs"
    "${_p710_platform_crate}/src/panel.rs"
    "${_p710_platform_crate}/src/progress.rs"
    "${_p710_platform_crate}/../ja2-core/src/platform/action.rs"
    "${_p710_platform_crate}/../ja2-core/src/platform/runtime.rs"
    "${_p710_platform_crate}/../ja2-core/src/platform/screen.rs"
    "${_p710_platform_crate}/../ja2-core/src/platform/fade.rs"
    "${_p710_platform_crate}/../ja2-core/src/platform/loading.rs"
    "${_p710_platform_crate}/../ja2-core/src/platform/menu.rs"
    "${_p710_platform_crate}/../ja2-core/src/platform/widgets.rs"
    "${_p710_platform_crate}/../ja2-core/src/platform/intro.rs"
    "${_p710_platform_crate}/../ja2-core/src/platform/splash.rs"
    "${_p710_platform_crate}/../ja2-core/src/platform/player.rs"
    "${_p710_platform_crate}/../ja2-core/src/platform/smkaudio.rs"
    "${_p710_platform_crate}/../ja2-core/src/platform/smkplay.rs"
    "${_p710_platform_crate}/../ja2-core/src/platform/bink.rs"
    "${_p710_platform_crate}/../ja2-core/src/platform/panel.rs"
    "${_p710_platform_crate}/../ja2-core/src/platform/progress.rs"
    "${_p710_platform_crate}/../ja2-core/src/platform.rs"
    "${_p710_platform_crate}/../ja2-core/src/lib.rs"
    "${_p710_platform_crate}/../ja2-core/Cargo.toml"
    "${_p710_platform_crate}/../Cargo.toml" "${_p710_platform_crate}/../Cargo.lock"
  VERBATIM)
add_custom_target(p710_rust_platform_header DEPENDS "${_p710_platform_header}")
add_dependencies(ja2_platform_ffi p710_rust_platform_header)
target_include_directories(ja2_platform_ffi INTERFACE "${_p710_platform_include}")
