# MaterialOS-Modul M3E: wird in jede App eingebaut – aber nur mit den Teilen, die die App braucht.
#
# Ein Teil besteht immer aus beiden Seiten: einem Rust-Feature (modul/native) und seinen Qt-Dateien
# (QML, Brücke). Die App nennt ihre Teile an genau einer Stelle (m3e_use); daraus wählt der Build
# beide Seiten aus. Nicht gewählte Teile kommen weder übersetzt noch als Datei ins Programm.

# für m3e_use, das aus dem Ordner der App aufgerufen wird
set(M3E_DIR "${CMAKE_CURRENT_SOURCE_DIR}" CACHE INTERNAL "Ordner des Moduls M3E")
find_program(CARGO cargo HINTS "$ENV{HOME}/.cargo/bin" REQUIRED)

# ── Teile anmelden ──

# m3e_part(<name> [QML dateien…] [SOURCES dateien…] [DEPENDS teile…])
# Meldet einen Teil an. <name> ist zugleich der Name des Rust-Features. Pfade relativ zum Ordner des Teils.
function(m3e_part name)
    cmake_parse_arguments(PARSE_ARGV 1 ARG "" "" "QML;SOURCES;DEPENDS")
    get_property(known GLOBAL PROPERTY M3E_PARTS)
    if(name IN_LIST known)
        message(FATAL_ERROR "M3E: Teil „${name}“ ist doppelt angemeldet")
    endif()
    list(TRANSFORM ARG_QML PREPEND "${CMAKE_CURRENT_LIST_DIR}/")
    list(TRANSFORM ARG_SOURCES PREPEND "${CMAKE_CURRENT_LIST_DIR}/")
    set_property(GLOBAL APPEND PROPERTY M3E_PARTS "${name}")
    set_property(GLOBAL PROPERTY M3E_PART_${name}_QML "${ARG_QML}")
    set_property(GLOBAL PROPERTY M3E_PART_${name}_SOURCES "${ARG_SOURCES}")
    set_property(GLOBAL PROPERTY M3E_PART_${name}_DEPENDS "${ARG_DEPENDS}")
endfunction()

# Jeder Teil liegt in modul/teile/<name>/ und meldet sich in seiner teil.cmake an.
file(GLOB M3E_PART_FILES CONFIGURE_DEPENDS "${M3E_DIR}/teile/*/teil.cmake")
foreach(part_file IN LISTS M3E_PART_FILES)
    include("${part_file}")
endforeach()

# ── Teile auswählen ──

# Gewählte Teile samt allem, was sie brauchen (in `out`). Unbekannte Teile brechen den Build ab.
function(_m3e_resolve out)
    get_property(known GLOBAL PROPERTY M3E_PARTS)
    set(resolved "")
    set(pending ${ARGN})
    while(pending)
        list(POP_FRONT pending part)
        if(NOT part IN_LIST known)
            message(FATAL_ERROR "M3E: Teil „${part}“ gibt es nicht")
        endif()
        if(NOT part IN_LIST resolved)
            list(APPEND resolved "${part}")
            get_property(deps GLOBAL PROPERTY M3E_PART_${part}_DEPENDS)
            list(APPEND pending ${deps})
        endif()
    endwhile()
    list(SORT resolved)
    set(${out} "${resolved}" PARENT_SCOPE)
endfunction()

# m3e_use(<ziel> RUST_CRATE <ordner> RUST_LIB <name> PARTS [teile…])
# Baut das Modul in die App <ziel> ein:
# * Rust: die App-Kiste in <ordner> mit den Features der gewählten Teile (m3e/<teil>) → lib<name>.a
# * Qt: ein QML-Modul „M3E“ nur aus den Dateien der gewählten Teile (entfällt, wenn sie keine haben)
function(m3e_use target)
    cmake_parse_arguments(PARSE_ARGV 1 ARG "" "RUST_CRATE;RUST_LIB" "PARTS")
    if(NOT ARG_RUST_CRATE OR NOT ARG_RUST_LIB)
        message(FATAL_ERROR "M3E: m3e_use(${target}) braucht RUST_CRATE und RUST_LIB")
    endif()
    _m3e_resolve(parts ${ARG_PARTS})
    message(STATUS "M3E für ${target}: ${parts}")

    # Rust
    cmake_path(ABSOLUTE_PATH ARG_RUST_CRATE BASE_DIRECTORY "${CMAKE_CURRENT_SOURCE_DIR}" OUTPUT_VARIABLE crate)
    set(cargo_dir "${CMAKE_CURRENT_BINARY_DIR}/${target}_cargo")
    set(rust_lib "${cargo_dir}/release/lib${ARG_RUST_LIB}.a")
    list(TRANSFORM parts PREPEND "m3e/" OUTPUT_VARIABLE features)
    list(JOIN features "," features)
    file(GLOB_RECURSE rust_sources CONFIGURE_DEPENDS "${crate}/src/*.rs" "${M3E_DIR}/native/src/*.rs" "${M3E_DIR}/teile/*.rs")
    add_custom_command(
        OUTPUT "${rust_lib}"
        COMMAND ${CMAKE_COMMAND} -E env CARGO_TARGET_DIR=${cargo_dir}
                ${CARGO} build --release --manifest-path "${crate}/Cargo.toml" --features "${features}"
        DEPENDS ${rust_sources} "${crate}/Cargo.toml" "${M3E_DIR}/native/Cargo.toml"
        COMMENT "Rust bauen (${target}, Teile: ${parts})"
        VERBATIM)
    add_custom_target(${target}_rust DEPENDS "${rust_lib}")
    add_library(${target}_native STATIC IMPORTED)
    set_target_properties(${target}_native PROPERTIES IMPORTED_LOCATION "${rust_lib}")
    add_dependencies(${target}_native ${target}_rust)
    target_link_libraries(${target} PRIVATE ${target}_native)

    # Qt
    # QML der App bei jedem Bauen prüfen (qmllint, streng nach .qmllint.ini): Benutzt sie einen Teil, den sie
    # nicht gewählt hat, scheitert der Build. (Eigenes Ziel – als Abhängigkeit der App ergäbe das einen Kreis.)
    add_custom_target(${target}_check ALL DEPENDS ${target}_qmllint)
    set(qml "")
    set(sources "")
    foreach(part IN LISTS parts)
        get_property(part_qml GLOBAL PROPERTY M3E_PART_${part}_QML)
        get_property(part_sources GLOBAL PROPERTY M3E_PART_${part}_SOURCES)
        list(APPEND qml ${part_qml})
        list(APPEND sources ${part_sources})
    endforeach()
    if(NOT qml AND NOT sources)
        return()
    endif()
    foreach(file IN LISTS qml)
        cmake_path(GET file FILENAME name)
        set_source_files_properties("${file}" PROPERTIES QT_RESOURCE_ALIAS "${name}")
    endforeach()
    qt_add_library(${target}_m3e STATIC)
    qt_add_qml_module(${target}_m3e
        URI M3E
        VERSION 1.0
        # neben dem QML-Modul der App: dort sucht qmllint
        OUTPUT_DIRECTORY "${CMAKE_CURRENT_BINARY_DIR}/M3E"
        QML_FILES ${qml}
        SOURCES ${sources}
    )
    target_include_directories(${target}_m3e PRIVATE ${M3E_DIR})
    target_link_libraries(${target}_m3e PRIVATE ${target}_native)
    target_link_libraries(${target} PRIVATE ${target}_m3eplugin)
endfunction()
