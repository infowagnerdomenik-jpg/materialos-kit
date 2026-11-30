# Baukasten app: the test program in which the library is developed.

qt_add_executable(baukasten main.cpp)
qt_add_qml_module(baukasten
    URI Baukasten
    QML_FILES
        Main.qml
        TitleBar.qml
        MainPage.qml
)
target_link_libraries(baukasten PRIVATE Qt6::Gui Qt6::Qml)

# The one place where the app names the parts of the library it uses.
m3e_use(baukasten
    RUST_CRATE native
    RUST_LIB baukasten_app
    PARTS window typography
)
