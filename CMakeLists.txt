# MaterialOS Kit: the M3E library (library/) and the catalog app it is developed in (app/).
cmake_minimum_required(VERSION 3.24)
project(materialos_kit VERSION 0.1.0 LANGUAGES CXX)

set(CMAKE_CXX_STANDARD 20)
set(CMAKE_CXX_STANDARD_REQUIRED ON)

find_package(Qt6 6.11 REQUIRED COMPONENTS Gui Qml)
qt_standard_project_setup(REQUIRES 6.11)

add_subdirectory(library)
add_subdirectory(app)
