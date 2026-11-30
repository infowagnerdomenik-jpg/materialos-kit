# MaterialOS Baukasten – Grundgerüst: ein Qt-Programm mit einem Rust-Teil.
cmake_minimum_required(VERSION 3.24)
project(baukasten VERSION 0.1.0 LANGUAGES CXX)

set(CMAKE_CXX_STANDARD 20)
set(CMAKE_CXX_STANDARD_REQUIRED ON)

find_package(Qt6 6.11 REQUIRED COMPONENTS Gui Qml)
qt_standard_project_setup(REQUIRES 6.11)

# ── Rust ──
# cargo baut native/ zu einer statischen Bibliothek; die Bauergebnisse bleiben im Build-Ordner.
find_program(CARGO cargo HINTS "$ENV{HOME}/.cargo/bin" REQUIRED)
set(BAUKASTEN_RUST_LIB "${CMAKE_BINARY_DIR}/cargo/release/libbaukasten_native.a")
file(GLOB_RECURSE BAUKASTEN_RUST_SOURCES CONFIGURE_DEPENDS "${CMAKE_SOURCE_DIR}/native/src/*.rs")
add_custom_command(
    OUTPUT "${BAUKASTEN_RUST_LIB}"
    COMMAND ${CMAKE_COMMAND} -E env CARGO_TARGET_DIR=${CMAKE_BINARY_DIR}/cargo
            ${CARGO} build --release --manifest-path "${CMAKE_SOURCE_DIR}/native/Cargo.toml"
    DEPENDS ${BAUKASTEN_RUST_SOURCES} "${CMAKE_SOURCE_DIR}/native/Cargo.toml"
    COMMENT "Rust-Teil bauen"
    VERBATIM)
add_custom_target(baukasten_rust DEPENDS "${BAUKASTEN_RUST_LIB}")
add_library(baukasten_native STATIC IMPORTED)
set_target_properties(baukasten_native PROPERTIES IMPORTED_LOCATION "${BAUKASTEN_RUST_LIB}")
add_dependencies(baukasten_native baukasten_rust)

# ── Qt ──
qt_add_executable(baukasten app/main.cpp)
qt_add_qml_module(baukasten
    URI Baukasten
    QML_FILES app/Main.qml
)
target_link_libraries(baukasten PRIVATE Qt6::Gui Qt6::Qml baukasten_native)
