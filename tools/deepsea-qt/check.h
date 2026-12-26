// SPDX-License-Identifier: GPL-2.0-or-later
#pragma once

#include <QJsonArray>
#include <QJsonObject>
#include <QMainWindow>

void collectDeepSeaInventory();
QJsonArray describeDeepSeaMenu(QMenu *menu);
bool checkDeepSeaWindow(QMainWindow *window, QJsonObject &report);
