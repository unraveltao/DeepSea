# SPDX-License-Identifier: GPL-2.0-or-later
# Standalone Qt test plugin, deliberately not part of the application build.
cmake_minimum_required(VERSION 3.22)
project(DeepSeaQtChecks LANGUAGES CXX)
set(CMAKE_CXX_STANDARD 17)
set(CMAKE_AUTOMOC ON)
find_package(Qt6 6.2 REQUIRED COMPONENTS Widgets Test)
add_library(deepsea_check MODULE plugin.cpp scenarios.cpp ../deepsea-qaction-inventory.cpp)
target_link_libraries(deepsea_check PRIVATE Qt6::Widgets Qt6::Test)
set_target_properties(deepsea_check PROPERTIES
    LIBRARY_OUTPUT_DIRECTORY "${CMAKE_BINARY_DIR}/generic"
    RUNTIME_OUTPUT_DIRECTORY "${CMAKE_BINARY_DIR}/generic")
