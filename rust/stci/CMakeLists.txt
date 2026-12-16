cmake_minimum_required(VERSION 3.20)
project(stci_comparison LANGUAGES C CXX)
enable_testing()
set(P710_ORACLE_ENGINE "${CMAKE_CURRENT_SOURCE_DIR}/../../engine-source" CACHE PATH
  "Root of the C++ reference used for synthetic fixtures")
add_subdirectory("${P710_ORACLE_ENGINE}/tests/native-core" native EXCLUDE_FROM_ALL)

# The probe includes STCI.cpp to see the file-local header functions.
# Use the remaining native image sources without linking STCI a second time.
get_target_property(image_sources p710_images SOURCES)
list(FILTER image_sources EXCLUDE REGEX "/STCI[.]cpp$")
function(add_stci_probe target test)
  add_executable(${target} oracle.cpp ${image_sources})
  target_compile_features(${target} PRIVATE cxx_std_17)
  target_link_libraries(${target} PRIVATE p710_resources p710_fileman p710_fileman_vfs bfVFS)
  add_test(NAME ${test} COMMAND "${CMAKE_COMMAND}" -E env
    "STCI_ORACLE=$<TARGET_FILE:${target}>"
    "STCI_FIXTURES=${CMAKE_CURRENT_BINARY_DIR}/native/artifacts"
    "CARGO_TARGET_DIR=${CMAKE_CURRENT_BINARY_DIR}/cargo"
    cargo test --manifest-path "${CMAKE_CURRENT_SOURCE_DIR}/../Cargo.toml"
    --offline --locked --test stci -- --ignored --exact native_fixtures)
  set_tests_properties(${test} PROPERTIES FIXTURES_REQUIRED "image_inputs;resource_inputs")
endfunction()

# Keep the independent C++ reference even in the Rust-enabled build.
add_stci_probe(stci_oracle stci.header_parity)
if(P710_RUST_STCI)
  add_stci_probe(stci_rust_oracle stci.rust_loader_parity)
  target_compile_definitions(stci_rust_oracle PRIVATE P710_RUST_STCI)
  target_link_libraries(stci_rust_oracle PRIVATE ja2_stci_ffi)
endif()
