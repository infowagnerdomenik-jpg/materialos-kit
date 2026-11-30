# Baukasten-App: das Testprogramm, in dem das Modul entsteht.

qt_add_executable(baukasten main.cpp)
qt_add_qml_module(baukasten
    URI Baukasten
    QML_FILES
        Main.qml
        Leiste.qml
        Hauptseite.qml
)
target_link_libraries(baukasten PRIVATE Qt6::Gui Qt6::Qml)

# Die einzige Stelle, an der die App ihre Teile des Moduls nennt.
m3e_use(baukasten
    RUST_CRATE native
    RUST_LIB baukasten_app
    PARTS fenster schrift
)
