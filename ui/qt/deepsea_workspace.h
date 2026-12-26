// SPDX-License-Identifier: GPL-2.0-or-later
#pragma once

class DisplayFilterEntry;
class WiresharkMainWindow;
class QMenuBar;
class QWidget;
enum class DeepSeaPane { ProtocolDetails, PacketBytes };
QWidget *createDeepSeaPane(WiresharkMainWindow *window, QWidget *viewer, DeepSeaPane type);
namespace Ui { class WiresharkMainWindow; }

// Extend the existing window only when the built-in DeepSea theme is active.
void installDeepSeaWorkspace(WiresharkMainWindow *window, Ui::WiresharkMainWindow *ui,
                             DisplayFilterEntry *filter);
void showDeepSeaCommands(QMenuBar *menuBar);
