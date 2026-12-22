// The few things that need KDE or Qt classes Rust has no bindings for: starting a
// QApplication with KDE's style, and switching between light and dark.

#include <KColorSchemeManager>
#include <QApplication>
#include <QIcon>
#include <QQmlApplicationEngine>
#include <QQuickStyle>
#include <QTimer>
#include <QQuickWindow>

static KColorSchemeManager *schemes = nullptr;

extern "C" void sulfur_set_theme(int mode)
{
    if (!schemes) {
        return;
    }
    // An invalid index means "follow the system".
    QModelIndex index;
    if (mode != 0) {
        index = schemes->indexForSchemeId(mode == 1 ? QStringLiteral("BreezeLight") : QStringLiteral("BreezeDark"));
    }
    schemes->activateScheme(index);
}

extern "C" int sulfur_run(int argc, char **argv)
{
    QApplication app(argc, argv);
    QApplication::setApplicationName(QStringLiteral("sulfur"));
    QApplication::setApplicationDisplayName(QStringLiteral("Sulfur"));
    QApplication::setOrganizationDomain(QStringLiteral("yeeboein.github.io"));
    QApplication::setDesktopFileName(QStringLiteral("io.github.yeeboein.sulfur"));
    QApplication::setWindowIcon(QIcon::fromTheme(QStringLiteral("io.github.yeeboein.sulfur")));
    if (qEnvironmentVariableIsEmpty("QT_QUICK_CONTROLS_STYLE")) {
        QQuickStyle::setStyle(QStringLiteral("org.kde.desktop"));
    }
    schemes = new KColorSchemeManager(&app);
    schemes->setAutosaveChanges(false); // Sulfur remembers the choice itself

    QQmlApplicationEngine engine;
    QObject::connect(&engine, &QQmlApplicationEngine::objectCreationFailed, &app, [] { QCoreApplication::exit(1); }, Qt::QueuedConnection);
    engine.load(QUrl(QStringLiteral("qrc:/qt/qml/io/github/yeeboein/sulfur/qml/Main.qml")));
    return app.exec();
}
