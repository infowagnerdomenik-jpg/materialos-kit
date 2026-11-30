// Startet Qt und lädt die Oberfläche. Mehr nicht: Ohne diese Zeilen startet kein Qt-Programm.

#include <QGuiApplication>
#include <QQmlApplicationEngine>

int main(int argc, char *argv[])
{
    QGuiApplication app(argc, argv);
    QQmlApplicationEngine engine;
    engine.loadFromModule("Baukasten", "Main");
    return app.exec();
}
