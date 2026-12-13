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

if (WIN32)
  add_executable(superman_returns WIN32 src/main.cpp)
else ()
  add_executable(superman_returns src/main.cpp)
endif ()

rexglue_setup_target(superman_returns)
target_link_libraries(superman_returns PRIVATE superman_returns_common)
