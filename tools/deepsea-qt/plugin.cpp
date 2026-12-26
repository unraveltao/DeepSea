// SPDX-License-Identifier: GPL-2.0-or-later
#include "check.h"

#include <QApplication>
#include <QCoreApplication>
#include <QElapsedTimer>
#include <QFileInfo>
#include <QGenericPlugin>
#include <QMainWindow>
#include <QMenuBar>
#include <QTimer>
#include <QWidget>

class DeepSeaQtChecks final : public QGenericPlugin {
    Q_OBJECT
    Q_PLUGIN_METADATA(IID QGenericPluginFactoryInterface_iid FILE "check.json")
public:
    QObject *create(const QString &name, const QString &) override
    {
        if (name != QStringLiteral("deepsea-check")
            || qEnvironmentVariableIsEmpty("DEEPSEA_QACTION_INVENTORY")
            || qEnvironmentVariableIsEmpty("WIRESHARK_CONFIG_DIR")
            || QFileInfo(QCoreApplication::applicationFilePath()).baseName().toLower() != QStringLiteral("wireshark"))
            return nullptr;
        auto *timer = new QTimer;
        auto *elapsed = new QElapsedTimer;
        elapsed->start();
        timer->setInterval(100);
        connect(timer, &QTimer::timeout, timer, [timer, elapsed]() {
            QMainWindow *window = nullptr;
            for (QWidget *widget : QApplication::topLevelWidgets()) {
                if (auto *candidate = qobject_cast<QMainWindow *>(widget)) {
                    if (candidate->objectName() == QStringLiteral("WiresharkMainWindow")) {
                        window = candidate;
                        break;
                    }
                }
            }
            // Wireshark disables its menus and central widget while loading
            // preferences and capture files. Wait until initialization is done
            // so the scenario does not race the startup freeze.
            const bool ready = window && window->menuBar()->isEnabled()
                && window->centralWidget() && window->centralWidget()->isEnabled();
            if (!ready && elapsed->elapsed() < 30000)
                return;
            timer->stop();
            collectDeepSeaInventory();
        });
        timer->start();
        return timer;
    }
};

#include "plugin.moc"
