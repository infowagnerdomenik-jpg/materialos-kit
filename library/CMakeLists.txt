# MaterialOS library M3E: built into every app – but only with the parts the app needs.
#
# A part always has both sides: Rust (a Cargo feature) and Qt (QML, bridge). The app names its parts in
# exactly one place (m3e_use); the build selects both sides from that. Parts that are not selected are
# neither compiled nor shipped as files.

# for m3e_use, which is called from the app's directory
set(M3E_DIR "${CMAKE_CURRENT_SOURCE_DIR}" CACHE INTERNAL "Directory of the M3E library")
find_program(CARGO cargo HINTS "$ENV{HOME}/.cargo/bin" REQUIRED)

# ── Parts ──
#
# A part lives entirely in library/parts/<name>/: Rust (mod.rs), Qt files and part.cmake.
# Which parts exist and which parts they need is stated in exactly one place – the features of
# library/native/Cargo.toml (`<name> = ["other_part", …]`). The build reads them from there.

execute_process(
    COMMAND ${CARGO} metadata --format-version 1 --no-deps --offline --manifest-path "${M3E_DIR}/native/Cargo.toml"
    OUTPUT_VARIABLE metadata
    ERROR_VARIABLE metadata_error
    RESULT_VARIABLE metadata_result)
if(NOT metadata_result EQUAL 0)
    message(FATAL_ERROR "M3E: cannot read the features of library/native/Cargo.toml:\n${metadata_error}")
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
                # "dep:<crate>" switches on a Rust crate, not a part
                if(NOT dep MATCHES "^dep:")
                    list(APPEND deps "${dep}")
                endif()
            endforeach()
        endif()
        list(APPEND M3E_PARTS "${part}")
        set_property(GLOBAL PROPERTY M3E_PART_${part}_DEPENDS "${deps}")
    endforeach()
endif()
set_property(GLOBAL PROPERTY M3E_PARTS "${M3E_PARTS}")

# m3e_part(<name> [QML files…] [SOURCES files…] [RESOURCES files…] [ICONS names…] [QT modules…])
# Registers a part (from parts/<name>/part.cmake; paths relative to that directory):
# QML files (a file with `pragma Singleton` becomes a singleton), bridge files (C++), other files (e.g. a
# font), the icons the part draws itself, and the Qt modules its bridge needs (e.g. Quick).
# Texts: if the part's directory contains `languages/`, they belong to it (keys `<name>.…`).
function(m3e_part name)
    cmake_parse_arguments(PARSE_ARGV 1 ARG "" "" "QML;SOURCES;RESOURCES;ICONS;QT")
    cmake_path(GET CMAKE_CURRENT_LIST_DIR FILENAME folder)
    if(NOT name STREQUAL folder)
        message(FATAL_ERROR "M3E: parts/${folder}/part.cmake registers \"${name}\" – name and directory must match")
    endif()
    if(NOT EXISTS "${CMAKE_CURRENT_LIST_DIR}/mod.rs")
        message(FATAL_ERROR "M3E: part \"${name}\" has no Rust side (parts/${name}/mod.rs)")
    endif()
    list(TRANSFORM ARG_QML PREPEND "${CMAKE_CURRENT_LIST_DIR}/")
    list(TRANSFORM ARG_SOURCES PREPEND "${CMAKE_CURRENT_LIST_DIR}/")
    list(TRANSFORM ARG_RESOURCES PREPEND "${CMAKE_CURRENT_LIST_DIR}/")
    set_property(GLOBAL APPEND PROPERTY M3E_REGISTERED "${name}")
    set_property(GLOBAL PROPERTY M3E_PART_${name}_QML "${ARG_QML}")
    set_property(GLOBAL PROPERTY M3E_PART_${name}_SOURCES "${ARG_SOURCES}")
    set_property(GLOBAL PROPERTY M3E_PART_${name}_RESOURCES "${ARG_RESOURCES}")
    set_property(GLOBAL PROPERTY M3E_PART_${name}_ICONS "${ARG_ICONS}")
    set_property(GLOBAL PROPERTY M3E_PART_${name}_QT "${ARG_QT}")
    # (For the part "language" itself, languages/ is the list of languages, not texts.)
    if(IS_DIRECTORY "${CMAKE_CURRENT_LIST_DIR}/languages" AND NOT name STREQUAL "language")
        set_property(GLOBAL PROPERTY M3E_PART_${name}_LANGUAGES "${CMAKE_CURRENT_LIST_DIR}/languages")
    endif()
endfunction()

file(GLOB M3E_PART_FILES CONFIGURE_DEPENDS "${M3E_DIR}/parts/*/part.cmake")
foreach(part_file IN LISTS M3E_PART_FILES)
    include("${part_file}")
endforeach()

# Directories and features must match: every part has both, and parts only depend on parts.
get_property(registered GLOBAL PROPERTY M3E_REGISTERED)
foreach(part IN LISTS registered)
    if(NOT part IN_LIST M3E_PARTS)
        message(FATAL_ERROR "M3E: part \"${part}\" has no feature in library/native/Cargo.toml")
    endif()
endforeach()
foreach(part IN LISTS M3E_PARTS)
    if(NOT part IN_LIST registered)
        message(FATAL_ERROR "M3E: feature \"${part}\" has no directory library/parts/${part}/ with part.cmake")
    endif()
    get_property(deps GLOBAL PROPERTY M3E_PART_${part}_DEPENDS)
    foreach(dep IN LISTS deps)
        if(NOT dep IN_LIST M3E_PARTS)
            message(FATAL_ERROR "M3E: part \"${part}\" depends on \"${dep}\" – that is not a part")
        endif()
    endforeach()
endforeach()

# ── Selecting parts ──

# The selected parts plus everything they need (in `out`). Unknown parts stop the build.
function(_m3e_resolve out)
    get_property(known GLOBAL PROPERTY M3E_PARTS)
    set(resolved "")
    set(pending ${ARGN})
    while(pending)
        list(POP_FRONT pending part)
        if(NOT part IN_LIST known)
            message(FATAL_ERROR "M3E: there is no part \"${part}\"")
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

# ── The configuration tool ──
#
# m3e-config reads the app's configuration (config/*.toml), checks it against the schemas in
# library/config/schemas/ and writes what the build needs. It is built once per build directory.

function(_m3e_config target config_dir out_dir)
    set(tool_dir "${CMAKE_BINARY_DIR}/m3e-config")
    execute_process(
        COMMAND ${CMAKE_COMMAND} -E env CARGO_TARGET_DIR=${tool_dir}
                ${CARGO} build --release --quiet --manifest-path "${M3E_DIR}/config/Cargo.toml"
        RESULT_VARIABLE result
        ERROR_VARIABLE error)
    if(NOT result EQUAL 0)
        message(FATAL_ERROR "M3E: building m3e-config failed:\n${error}")
    endif()
    execute_process(
        COMMAND "${tool_dir}/release/m3e-config${CMAKE_EXECUTABLE_SUFFIX}" "${config_dir}" "${M3E_DIR}" "${out_dir}"
        RESULT_VARIABLE result
        ERROR_VARIABLE error)
    if(NOT result EQUAL 0)
        message(FATAL_ERROR "M3E: the configuration of ${target} has mistakes:\n${error}")
    endif()
    # configure again whenever the configuration, a schema or the tool changes
    file(GLOB_RECURSE inputs CONFIGURE_DEPENDS "${config_dir}/*.toml" "${M3E_DIR}/config/schemas/*.toml" "${M3E_DIR}/config/src/*.rs")
    set_property(DIRECTORY APPEND PROPERTY CMAKE_CONFIGURE_DEPENDS ${inputs} "${M3E_DIR}/config/Cargo.toml" "${M3E_DIR}/native/Cargo.toml")
endfunction()

# Rust target for the platform being built: (target triple or empty for the host, environment for cargo).
function(_m3e_rust_target out_triple out_env)
    set(triple "")
    set(env "")
    if(ANDROID)
        if(ANDROID_ABI STREQUAL "arm64-v8a")
            set(triple aarch64-linux-android)
        elseif(ANDROID_ABI STREQUAL "x86_64")
            set(triple x86_64-linux-android)
        else()
            message(FATAL_ERROR "M3E: Android ABI ${ANDROID_ABI} is not supported (arm64-v8a, x86_64)")
        endif()
        # cargo links with the NDK's clang for the app's minimum API level
        string(TOUPPER "${triple}" var)
        string(REPLACE "-" "_" var "${var}")
        set(bin "${ANDROID_NDK}/toolchains/llvm/prebuilt/linux-x86_64/bin")
        set(env "CARGO_TARGET_${var}_LINKER=${bin}/${triple}${M3E_ANDROID_MIN_SDK}-clang"
                "AR_${triple}=${bin}/llvm-ar" "CC_${triple}=${bin}/${triple}${M3E_ANDROID_MIN_SDK}-clang")
    elseif(WIN32 AND MINGW)
        set(triple x86_64-pc-windows-gnu)
        find_program(M3E_MINGW_GCC x86_64-w64-mingw32-gcc REQUIRED)
        set(env "CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER=${M3E_MINGW_GCC}")
    endif()
    set(${out_triple} "${triple}" PARENT_SCOPE)
    set(${out_env} "${env}" PARENT_SCOPE)
endfunction()

# Android: the oldest version the library supports – Android 14 (API level 34).
set(M3E_ANDROID_MIN_SDK 34 CACHE INTERNAL "")
set(M3E_ANDROID_TARGET_SDK 36 CACHE INTERNAL "")

# m3e_use(<target> RUST_CRATE <dir> RUST_LIB <name>)
# Builds the library into the app <target>. Everything else comes from the app's configuration, by convention
# next to its CMakeLists.txt:
# * config/   – app details, parts, icons (TOML, checked against library/config/schemas/)
# * languages/ – the app's own texts (<tag>.txt, keys `app.…`), if the app has any
# From that:
# * Rust: the app crate in <dir> with the features of the selected parts (m3e/<part>) → lib<name>.a
# * Qt: a QML module "M3E" made only of the files of the selected parts
# * Icons: only those registered by the app and its parts
# * Texts: only those of the selected parts and of the app
function(m3e_use target)
    cmake_parse_arguments(PARSE_ARGV 1 ARG "" "RUST_CRATE;RUST_LIB" "")
    if(NOT ARG_RUST_CRATE OR NOT ARG_RUST_LIB)
        message(FATAL_ERROR "M3E: m3e_use(${target}) needs RUST_CRATE and RUST_LIB")
    endif()
    if(ARG_UNPARSED_ARGUMENTS)
        message(FATAL_ERROR "M3E: m3e_use(${target}): unknown arguments ${ARG_UNPARSED_ARGUMENTS} – parts, icons and texts come from config/")
    endif()
    set(config_out "${CMAKE_CURRENT_BINARY_DIR}/${target}_config")
    _m3e_config(${target} "${CMAKE_CURRENT_SOURCE_DIR}/config" "${config_out}")
    include("${config_out}/config.cmake")

    # every app has the part "app" (its id, name and version)
    _m3e_resolve(parts app ${M3E_CONFIG_PARTS})
    message(STATUS "M3E for ${target} (${M3E_CONFIG_APP_ID} ${M3E_CONFIG_APP_VERSION}): ${parts}")

    set(icons ${M3E_CONFIG_ICONS})
    foreach(part IN LISTS parts)
        get_property(part_icons GLOBAL PROPERTY M3E_PART_${part}_ICONS)
        list(APPEND icons ${part_icons})
    endforeach()
    list(REMOVE_DUPLICATES icons)
    list(SORT icons)
    if(icons AND NOT "icons" IN_LIST parts)
        message(FATAL_ERROR "M3E: ${target} registers icons (${icons}) but does not select the part \"icons\"")
    endif()
    list(JOIN icons "," icons_env)

    set(languages "")
    foreach(part IN LISTS parts)
        get_property(dir GLOBAL PROPERTY M3E_PART_${part}_LANGUAGES)
        if(dir)
            list(APPEND languages "${part}=${dir}")
        endif()
    endforeach()
    if(IS_DIRECTORY "${CMAKE_CURRENT_SOURCE_DIR}/languages")
        list(APPEND languages "app=${CMAKE_CURRENT_SOURCE_DIR}/languages")
    endif()
    if(languages AND NOT "language" IN_LIST parts)
        message(FATAL_ERROR "M3E: ${target} has texts (${languages}) but does not select the part \"language\"")
    endif()
    list(JOIN languages "|" languages_env)
    set(language_files "")
    foreach(item IN LISTS languages)
        string(REGEX REPLACE "^[^=]*=" "" dir "${item}")
        file(GLOB files CONFIGURE_DEPENDS "${dir}/*.txt")
        list(APPEND language_files ${files})
    endforeach()

    # Rust
    cmake_path(ABSOLUTE_PATH ARG_RUST_CRATE BASE_DIRECTORY "${CMAKE_CURRENT_SOURCE_DIR}" OUTPUT_VARIABLE crate)
    set(cargo_dir "${CMAKE_CURRENT_BINARY_DIR}/${target}_cargo")
    _m3e_rust_target(triple cargo_env)
    if(triple)
        set(rust_lib "${cargo_dir}/${triple}/release/lib${ARG_RUST_LIB}.a")
        set(cargo_target --target ${triple})
    else()
        set(rust_lib "${cargo_dir}/release/lib${ARG_RUST_LIB}.a")
        set(cargo_target "")
    endif()
    list(TRANSFORM parts PREPEND "m3e/" OUTPUT_VARIABLE features)
    list(JOIN features "," features)
    file(GLOB_RECURSE rust_sources CONFIGURE_DEPENDS "${crate}/src/*.rs" "${M3E_DIR}/native/src/*.rs" "${M3E_DIR}/parts/*.rs" "${M3E_DIR}/config/src/*.rs")
    file(GLOB_RECURSE config_files CONFIGURE_DEPENDS "${CMAKE_CURRENT_SOURCE_DIR}/config/*.toml" "${M3E_DIR}/config/schemas/*.toml")
    add_custom_command(
        OUTPUT "${rust_lib}"
        COMMAND ${CMAKE_COMMAND} -E env CARGO_TARGET_DIR=${cargo_dir} M3E_ICONS=${icons_env}
                "M3E_LANGUAGES=${languages_env}" "M3E_APP_CONFIG=${CMAKE_CURRENT_SOURCE_DIR}/config" ${cargo_env}
                ${CARGO} build --release --manifest-path "${crate}/Cargo.toml" --features "${features}" ${cargo_target}
        DEPENDS ${rust_sources} ${language_files} ${config_files} "${crate}/Cargo.toml" "${M3E_DIR}/native/Cargo.toml" "${M3E_DIR}/native/build.rs"
        COMMENT "Building Rust (${target}, parts: ${parts}; icons: ${icons})"
        VERBATIM)
    add_custom_target(${target}_rust DEPENDS "${rust_lib}")
    add_library(${target}_native STATIC IMPORTED)
    set_target_properties(${target}_native PROPERTIES IMPORTED_LOCATION "${rust_lib}")
    add_dependencies(${target}_native ${target}_rust)
    target_link_libraries(${target} PRIVATE ${target}_native)
    # what Rust's standard library needs from the system
    if(ANDROID)
        target_link_libraries(${target} PRIVATE log dl m)
    elseif(WIN32)
        target_link_libraries(${target} PRIVATE ws2_32 userenv bcrypt ntdll synchronization)
    elseif(UNIX)
        target_link_libraries(${target} PRIVATE dl pthread m)
    endif()

    # Android: package from library/android (manifest, Gradle, styles), filled from config/app.toml
    if(ANDROID)
        set(package_dir "${CMAKE_CURRENT_BINARY_DIR}/${target}_android")
        file(REMOVE_RECURSE "${package_dir}")
        file(COPY "${M3E_DIR}/android/" DESTINATION "${package_dir}")
        # filled in by m3e-config: manifest and styles with the app's icon, the icon resources
        file(COPY "${config_out}/android/" DESTINATION "${package_dir}")
        set_property(DIRECTORY APPEND PROPERTY CMAKE_CONFIGURE_DEPENDS "${M3E_DIR}/android/AndroidManifest.xml" "${M3E_DIR}/android/build.gradle")
        set_target_properties(${target} PROPERTIES
            QT_ANDROID_PACKAGE_SOURCE_DIR "${package_dir}"
            QT_ANDROID_PACKAGE_NAME "${M3E_CONFIG_APP_ID}"
            QT_ANDROID_APP_NAME "${M3E_CONFIG_APP_NAME}"
            QT_ANDROID_VERSION_NAME "${M3E_CONFIG_APP_VERSION}"
            QT_ANDROID_VERSION_CODE "${M3E_CONFIG_APP_VERSION_CODE}"
            QT_ANDROID_MIN_SDK_VERSION ${M3E_ANDROID_MIN_SDK}
            QT_ANDROID_TARGET_SDK_VERSION ${M3E_ANDROID_TARGET_SDK}
            # libraries packed (smaller download; Android unpacks them when installing)
            QT_ANDROID_LEGACY_PACKAGING ON)
        # only what the program needs: no debugging, network, image format or offscreen plugins
        qt_import_plugins(${target} EXCLUDE_BY_TYPE qmltooling imageformats iconengines tls networkinformation
                          EXCLUDE Qt6::QOffscreenIntegrationPlugin)
        target_link_options(${target} PRIVATE $<$<CONFIG:Release>:-s>)
    endif()

    # Qt
    # Check the app's QML on every build (qmllint, strict per .qmllint.ini): if it uses a part it did not
    # select, the build fails. (A separate target – as a dependency of the app it would form a cycle.)
    add_custom_target(${target}_check ALL DEPENDS ${target}_qmllint)
    set(qml "")
    set(sources "")
    set(resources "")
    foreach(part IN LISTS parts)
        foreach(kind qml sources resources)
            string(TOUPPER "${kind}" property)
            get_property(files GLOBAL PROPERTY M3E_PART_${part}_${property})
            list(APPEND ${kind} ${files})
        endforeach()
    endforeach()
    # the app's round icon (made by m3e-config) for the window
    if(M3E_CONFIG_APP_HAS_ICON AND "app" IN_LIST parts)
        list(APPEND resources "${config_out}/icon/desktop.svg")
    endif()
    if(NOT qml AND NOT sources AND NOT resources)
        return()
    endif()

    # All files sit flat in the module under their names (and Qt includes bridge files by name only) –
    # names must be unique across all parts.
    set(file_names "")
    foreach(file IN LISTS qml sources resources)
        cmake_path(GET file FILENAME name)
        if(name IN_LIST file_names)
            message(FATAL_ERROR "M3E: file name \"${name}\" appears in more than one part – names must be unique")
        endif()
        list(APPEND file_names "${name}")
    endforeach()
    foreach(file IN LISTS qml resources)
        cmake_path(GET file FILENAME name)
        if(file STREQUAL "${config_out}/icon/desktop.svg")
            set(name "m3e-app-icon.svg")
        endif()
        set_source_files_properties("${file}" PROPERTIES QT_RESOURCE_ALIAS "${name}")
    endforeach()
    foreach(file IN LISTS qml)
        file(STRINGS "${file}" singleton REGEX "^pragma Singleton")
        if(singleton)
            set_source_files_properties("${file}" PROPERTIES QT_QML_SINGLETON_TYPE TRUE)
        endif()
    endforeach()

    set(qt_modules "")
    foreach(part IN LISTS parts)
        get_property(modules GLOBAL PROPERTY M3E_PART_${part}_QT)
        list(APPEND qt_modules ${modules})
    endforeach()
    list(REMOVE_DUPLICATES qt_modules)

    qt_add_library(${target}_m3e STATIC)
    qt_add_qml_module(${target}_m3e
        URI M3E
        VERSION 1.0
        # next to the app's QML module: qmllint looks there
        OUTPUT_DIRECTORY "${CMAKE_CURRENT_BINARY_DIR}/M3E"
        QML_FILES ${qml}
        SOURCES ${sources}
        RESOURCES ${resources}
    )
    set(include_dirs "")
    foreach(file IN LISTS sources)
        cmake_path(GET file PARENT_PATH dir)
        list(APPEND include_dirs "${dir}")
    endforeach()
    list(REMOVE_DUPLICATES include_dirs)
    target_include_directories(${target}_m3e PRIVATE ${include_dirs})
    target_link_libraries(${target}_m3e PRIVATE ${target}_native)
    if(qt_modules)
        find_package(Qt6 REQUIRED COMPONENTS ${qt_modules})
        list(TRANSFORM qt_modules PREPEND "Qt6::")
        target_link_libraries(${target}_m3e PRIVATE ${qt_modules})
    endif()
    target_link_libraries(${target} PRIVATE ${target}_m3eplugin)
endfunction()
