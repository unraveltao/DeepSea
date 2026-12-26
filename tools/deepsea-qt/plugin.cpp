// SPDX-License-Identifier: GPL-2.0-or-later
#include "check.h"

#include <QCoreApplication>
#include <QFileInfo>
#include <QGenericPlugin>
#include <QTimer>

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
        timer->setSingleShot(true);
        connect(timer, &QTimer::timeout, timer, collectDeepSeaInventory);
        timer->start(1500);
        return timer;
    }
};

#include "plugin.moc"
