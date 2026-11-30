// Startet Qt und lädt die Oberfläche. Mehr nicht: Ohne diese Zeilen startet kein Qt-Programm.

#include <QGuiApplication>
#include <QQmlApplicationEngine>

int main(int argc, char *argv[])
{
    QGuiApplication app(argc, argv);
    QQmlApplicationEngine engine;
    // Lässt sich die Oberfläche nicht laden, beenden statt ohne Fenster weiterzulaufen.
    QObject::connect(&engine, &QQmlApplicationEngine::objectCreationFailed, &app,
                     [] { QCoreApplication::exit(1); }, Qt::QueuedConnection);
    engine.loadFromModule("Baukasten", "Main");
    return app.exec();
}
