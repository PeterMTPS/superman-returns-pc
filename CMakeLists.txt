# superman_returns - ReXGlue Recompiled Project
#
# The SDK package provides rexglue_project and the rexglue_setup_* functions.

cmake_minimum_required(VERSION 3.25)
project(superman_returns LANGUAGES CXX)

set(CMAKE_CXX_STANDARD 23)
set(CMAKE_CXX_STANDARD_REQUIRED ON)

if (REXSDK_DIR)
  add_subdirectory("${REXSDK_DIR}" rexglue-sdk)
else ()
  find_package(rexglue 0.14.0 REQUIRED CONFIG)
endif ()
rexglue_project(superman_returns OUTPUT_DIR generated/default)

# Host sources. src/main.cpp stays on the executable.
set(SUPERMANRETURNS_HOST_SOURCES src/superman_returns_hooks.cpp)

# OBJECT and never STATIC, an archive drops the REX_EXPORT symbols.
add_library(superman_returns_common OBJECT ${SUPERMANRETURNS_HOST_SOURCES})
rexglue_setup_host_library(superman_returns_common)

# The Rust layer (rust/), a static library that the C++ shims in src/ call. The launcher passes it
# already compiled, so that players do not need cargo.
set(SR_PORT_LIB "" CACHE FILEPATH "Compiled Rust layer, empty to build it with cargo")
if (SR_PORT_LIB)
  set(RUST_LIB "${SR_PORT_LIB}")
  add_custom_target(superman_port)
else ()
  find_program(CARGO cargo HINTS "$ENV{USERPROFILE}/.cargo/bin" "$ENV{HOME}/.cargo/bin" REQUIRED)
  set(RUST_LIB "${CMAKE_BINARY_DIR}/rust/release/superman_port.lib")
  file(GLOB RUST_INPUTS CONFIGURE_DEPENDS rust/Cargo.toml rust/src/*.rs)
  add_custom_command(
    OUTPUT "${RUST_LIB}"
    COMMAND "${CARGO}" build --release --offline --quiet --lib
            --target-dir "${CMAKE_BINARY_DIR}/rust"
    WORKING_DIRECTORY "${CMAKE_SOURCE_DIR}/rust"
    DEPENDS ${RUST_INPUTS}
    COMMENT "Building the Rust layer"
    VERBATIM)
  add_custom_target(superman_port DEPENDS "${RUST_LIB}")
endif ()

if (WIN32)
  add_executable(superman_returns WIN32 src/main.cpp res/icon.rc)
  set_property(SOURCE res/icon.rc APPEND PROPERTY OBJECT_DEPENDS
    "${CMAKE_SOURCE_DIR}/res/icon.ico")
else ()
  add_executable(superman_returns src/main.cpp)
endif ()

rexglue_setup_target(superman_returns)
target_link_libraries(superman_returns PRIVATE superman_returns_common "${RUST_LIB}")
add_dependencies(superman_returns superman_port)
if (WIN32)
  target_link_libraries(superman_returns PRIVATE dxgi ntdll userenv ws2_32 dbghelp
                        synchronization)
endif ()

if (WIN32)
  # The map turns the addresses of a crash report into guest functions (tools/dev/symbolize.py).
  # The manifest allows paths over 260 characters, which the shader cache needs in deep folders.
  target_link_options(superman_returns PRIVATE
    "LINKER:/MAP:$<TARGET_FILE_DIR:superman_returns>/superman_returns.map"
    "LINKER:/MANIFEST:EMBED"
    "LINKER:/MANIFESTINPUT:${CMAKE_SOURCE_DIR}/res/superman_returns.manifest")
  set_property(TARGET superman_returns APPEND PROPERTY LINK_DEPENDS
    "${CMAKE_SOURCE_DIR}/res/superman_returns.manifest")
endif ()
