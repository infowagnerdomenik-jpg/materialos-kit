# Catalog app: the program in which the library is developed and shown.

qt_add_executable(catalog main.cpp)
qt_add_qml_module(catalog
    URI Catalog
    QML_FILES
        Main.qml
        TitleBar.qml
        MainPage.qml
)
target_link_libraries(catalog PRIVATE Qt6::Gui Qt6::Qml)

# Builds the library into the app. What the app uses is set in config/ (see library/config/schemas/).
m3e_use(catalog
    RUST_CRATE native
    RUST_LIB catalog_app
)
