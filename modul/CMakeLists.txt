# MaterialOS-Modul M3E: wird in jede App eingebaut – aber nur mit den Teilen, die die App braucht.
#
# Ein Teil besteht immer aus beiden Seiten: Rust (ein Feature) und Qt (QML, Brücke). Die App nennt ihre Teile an genau einer Stelle (m3e_use); daraus wählt der Build
# beide Seiten aus. Nicht gewählte Teile kommen weder übersetzt noch als Datei ins Programm.

# für m3e_use, das aus dem Ordner der App aufgerufen wird
set(M3E_DIR "${CMAKE_CURRENT_SOURCE_DIR}" CACHE INTERNAL "Ordner des Moduls M3E")
find_program(CARGO cargo HINTS "$ENV{HOME}/.cargo/bin" REQUIRED)

# ── Teile ──
#
# Ein Teil liegt komplett in modul/teile/<name>/: Rust (mod.rs), Qt-Dateien und teil.cmake.
# Welche Teile es gibt und welche sie brauchen, steht nur an einer Stelle – in den Features von
# modul/native/Cargo.toml (`<name> = ["anderer_teil", …]`). Der Build liest sie von dort.

execute_process(
    COMMAND ${CARGO} metadata --format-version 1 --no-deps --offline --manifest-path "${M3E_DIR}/native/Cargo.toml"
    OUTPUT_VARIABLE metadata
    ERROR_VARIABLE metadata_error
    RESULT_VARIABLE metadata_result)
if(NOT metadata_result EQUAL 0)
    message(FATAL_ERROR "M3E: Features aus modul/native/Cargo.toml nicht lesbar:\n${metadata_error}")
endif()
set_property(DIRECTORY APPEND PROPERTY CMAKE_CONFIGURE_DEPENDS "${M3E_DIR}/native/Cargo.toml")

string(JSON feature_count LENGTH "${metadata}" packages 0 features)
set(M3E_PARTS "")
if(feature_count GREATER 0)
    math(EXPR last "${feature_count} - 1")
    foreach(i RANGE ${last})
        string(JSON part MEMBER "${metadata}" packages 0 features ${i})
        string(JSON dep_count LENGTH "${metadata}" packages 0 features ${part})
        set(deps "")
        if(dep_count GREATER 0)
            math(EXPR dep_last "${dep_count} - 1")
            foreach(j RANGE ${dep_last})
                string(JSON dep GET "${metadata}" packages 0 features ${part} ${j})
                list(APPEND deps "${dep}")
            endforeach()
        endif()
        list(APPEND M3E_PARTS "${part}")
        set_property(GLOBAL PROPERTY M3E_PART_${part}_DEPENDS "${deps}")
    endforeach()
endif()
set_property(GLOBAL PROPERTY M3E_PARTS "${M3E_PARTS}")

# m3e_part(<name> [QML dateien…] [SOURCES dateien…])
# Meldet die Qt-Dateien eines Teils an (aus teile/<name>/teil.cmake; Pfade relativ zu diesem Ordner).
function(m3e_part name)
    cmake_parse_arguments(PARSE_ARGV 1 ARG "" "" "QML;SOURCES")
    cmake_path(GET CMAKE_CURRENT_LIST_DIR FILENAME folder)
    if(NOT name STREQUAL folder)
        message(FATAL_ERROR "M3E: teile/${folder}/teil.cmake meldet „${name}“ an – Name und Ordner müssen gleich sein")
    endif()
    if(NOT EXISTS "${CMAKE_CURRENT_LIST_DIR}/mod.rs")
        message(FATAL_ERROR "M3E: Teil „${name}“ hat keine Rust-Seite (teile/${name}/mod.rs)")
    endif()
    list(TRANSFORM ARG_QML PREPEND "${CMAKE_CURRENT_LIST_DIR}/")
    list(TRANSFORM ARG_SOURCES PREPEND "${CMAKE_CURRENT_LIST_DIR}/")
    set_property(GLOBAL APPEND PROPERTY M3E_REGISTERED "${name}")
    set_property(GLOBAL PROPERTY M3E_PART_${name}_QML "${ARG_QML}")
    set_property(GLOBAL PROPERTY M3E_PART_${name}_SOURCES "${ARG_SOURCES}")
endfunction()

file(GLOB M3E_PART_FILES CONFIGURE_DEPENDS "${M3E_DIR}/teile/*/teil.cmake")
foreach(part_file IN LISTS M3E_PART_FILES)
    include("${part_file}")
endforeach()

# Ordner und Features müssen zusammenpassen: jeder Teil hat beides, und Teile brauchen nur Teile.
get_property(registered GLOBAL PROPERTY M3E_REGISTERED)
foreach(part IN LISTS registered)
    if(NOT part IN_LIST M3E_PARTS)
        message(FATAL_ERROR "M3E: Teil „${part}“ hat kein Feature in modul/native/Cargo.toml")
    endif()
endforeach()
foreach(part IN LISTS M3E_PARTS)
    if(NOT part IN_LIST registered)
        message(FATAL_ERROR "M3E: Feature „${part}“ hat keinen Ordner modul/teile/${part}/ mit teil.cmake")
    endif()
    get_property(deps GLOBAL PROPERTY M3E_PART_${part}_DEPENDS)
    foreach(dep IN LISTS deps)
        if(NOT dep IN_LIST M3E_PARTS)
            message(FATAL_ERROR "M3E: Teil „${part}“ braucht „${dep}“ – das ist kein Teil")
        endif()
    endforeach()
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
        DEPENDS ${rust_sources} "${crate}/Cargo.toml" "${M3E_DIR}/native/Cargo.toml" "${M3E_DIR}/native/build.rs"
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
    # Brücken-Dateien liegen in ihren Teil-Ordnern; Qt bindet sie nur über den Dateinamen ein.
    # Deshalb müssen die Dateinamen über alle Teile eindeutig sein.
    set(include_dirs "")
    set(file_names "")
    foreach(file IN LISTS sources qml)
        cmake_path(GET file FILENAME name)
        if(name IN_LIST file_names)
            message(FATAL_ERROR "M3E: Dateiname „${name}“ kommt in mehreren Teilen vor – Namen müssen eindeutig sein")
        endif()
        list(APPEND file_names "${name}")
    endforeach()
    foreach(file IN LISTS sources)
        cmake_path(GET file PARENT_PATH dir)
        list(APPEND include_dirs "${dir}")
    endforeach()
    list(REMOVE_DUPLICATES include_dirs)
    target_include_directories(${target}_m3e PRIVATE ${include_dirs})
    target_link_libraries(${target}_m3e PRIVATE ${target}_native)
    target_link_libraries(${target} PRIVATE ${target}_m3eplugin)
endfunction()
