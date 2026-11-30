// Starts Qt and loads the user interface. Nothing more: without these lines no Qt program starts.

#include <QGuiApplication>
#include <QQmlApplicationEngine>

int main(int argc, char *argv[])
{
    QGuiApplication app(argc, argv);
    QQmlApplicationEngine engine;
    // If the user interface cannot be loaded, quit instead of running on without a window.
    QObject::connect(&engine, &QQmlApplicationEngine::objectCreationFailed, &app,
                     [] { QCoreApplication::exit(1); }, Qt::QueuedConnection);
    engine.loadFromModule("Baukasten", "Main");
    return app.exec();
}
