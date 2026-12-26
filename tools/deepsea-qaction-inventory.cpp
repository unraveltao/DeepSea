// SPDX-License-Identifier: GPL-2.0-or-later
// Test-only Qt plugin, loaded explicitly into isolated build processes.
#include "deepsea-qt/check.h"
#include <QAction>
#include <QApplication>
#include <QFile>
#include <QJsonArray>
#include <QJsonDocument>
#include <QJsonObject>
#include <QMainWindow>
#include <QMenu>
#include <QMenuBar>
#include <QPixmap>
#include <QSet>
#include <QTimer>
#include <QWidget>
#include <algorithm>
#include <QTest>

namespace {
QJsonObject describe(const QAction *action)
{
    QJsonArray shortcuts;
    for (const QKeySequence &shortcut : action->shortcuts())
        shortcuts.append(shortcut.toString(QKeySequence::PortableText));
    return {
        {"id", action->objectName()}, {"text", action->text()},
        {"shortcuts", shortcuts}, {"enabled", action->isEnabled()},
        {"visible", action->isVisible()}, {"checkable", action->isCheckable()},
        {"checked", action->isChecked()}, {"separator", action->isSeparator()}
    };
}
QJsonArray menuActions(const QList<QAction *> &actions, QSet<const QMenu *> &ancestors)
{
    QJsonArray result;
    for (const QAction *action : actions) {
        QJsonObject row = describe(action);
        if (const QMenu *menu = action->menu(); menu && !ancestors.contains(menu)) {
            ancestors.insert(menu);
            row.insert("children", menuActions(menu->actions(), ancestors));
            ancestors.remove(menu);
        }
        result.append(row);
    }
    return result;
}
} // namespace

QJsonArray describeDeepSeaMenu(QMenu *menu)
{
    QSet<const QMenu *> ancestors;
    return menuActions(menu->actions(), ancestors);
}

void collectDeepSeaInventory()
{
    QMainWindow *window = nullptr;
    for (QWidget *widget : QApplication::topLevelWidgets()) {
        if (auto candidate = qobject_cast<QMainWindow *>(widget)) {
            if (candidate->objectName() == QStringLiteral("WiresharkMainWindow")) {
                window = candidate;
                break;
            }
        }
    }
    if (!window) {
        qCritical("DeepSea inventory: main window not found");
        QCoreApplication::exit(2);
        return;
    }
    window->resize(1320, 820);
    window->activateWindow();
    QTest::qWait(200);
    const QString screenshot = QString::fromLocal8Bit(qgetenv("DEEPSEA_SCREENSHOT"));
    if (!screenshot.isEmpty()) {
        if (!window->grab().save(screenshot, "PNG")) {
            qCritical("DeepSea inventory: screenshot failed");
            QCoreApplication::exit(5);
            return;
        }
    }
    QSet<const QAction *> actions;
    for (const QAction *action : window->findChildren<QAction *>())
        actions.insert(action);
    for (const QWidget *widget : window->findChildren<QWidget *>())
        for (const QAction *action : widget->actions())
            actions.insert(action);
    QList<const QAction *> sorted = actions.values();
    std::sort(sorted.begin(), sorted.end(), [](const QAction *a, const QAction *b) {
        return a->objectName() == b->objectName()
            ? a->text() < b->text() : a->objectName() < b->objectName();
    });
    QJsonArray flat;
    for (const QAction *action : sorted)
        flat.append(describe(action));
    QSet<const QMenu *> ancestors;
    QJsonObject report {
        {"window", window->objectName()}, {"action_count", flat.size()},
        {"actions", flat},
        {"menu_bar", menuActions(window->menuBar()->actions(), ancestors)}
    };
    const bool ok = checkDeepSeaWindow(window, report);
    QFile output(QString::fromLocal8Bit(qgetenv("DEEPSEA_QACTION_INVENTORY")));
    if (!output.open(QIODevice::WriteOnly | QIODevice::Truncate)
        || output.write(QJsonDocument(report).toJson(QJsonDocument::Indented)) < 0) {
        qCritical("DeepSea inventory: cannot write result");
        QCoreApplication::exit(3);
        return;
    }
    output.close();
    QCoreApplication::exit(ok ? 0 : 6);
}
