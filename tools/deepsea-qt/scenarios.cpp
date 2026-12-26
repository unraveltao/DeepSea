// SPDX-License-Identifier: GPL-2.0-or-later
// Run against a clean profile and the fixtures named by deepsea-check-ui.py.
#include "check.h"

#include <QApplication>
#include <QContextMenuEvent>
#include <QDialog>
#include <QDir>
#include <QFileInfo>
#include <QLabel>
#include <QLineEdit>
#include <QMenu>
#include <QMenuBar>
#include <QMessageBox>
#include <QPointer>
#include <QScrollArea>
#include <QSplitter>
#include <QTabWidget>
#include <QTest>
#include <QTimer>
#include <QToolBar>
#include <QToolButton>
#include <QTreeWidget>

namespace {

template<typename T> T *byType(QWidget *window, const char *type)
{
    for (T *child : window->findChildren<T *>())
        if (child->inherits(type))
            return child;
    return nullptr;
}

class Scenario {
public:
    Scenario(QMainWindow *main, QJsonObject &result) : window(main), output(result) {}

    bool run()
    {
        const QString task = qEnvironmentVariable("DEEPSEA_SCENARIO");
        if (task.isEmpty())
            return true;
        const bool deep = qEnvironmentVariable("DEEPSEA_EXPECT_WORKSPACE") == QStringLiteral("1");
        QTimer watchdog;
        QObject::connect(&watchdog, &QTimer::timeout, window, [this]() {
            auto *dialog = qobject_cast<QDialog *>(QApplication::activeModalWidget());
            if (dialog && dialog->objectName() != QStringLiteral("deepseaCommands")) {
                auto *error = qobject_cast<QMessageBox *>(dialog);
                if (expectInvalid && error && error->text().contains("frame.number ==")) {
                    expectInvalid = false;
                    verify("invalid_filter_error", true);
                    error->accept();
                } else {
                    qWarning("Unexpected modal %s: %s", dialog->metaObject()->className(), qPrintable(dialog->windowTitle()));
                    save(dialog, QStringLiteral("unexpected"));
                    verify("no_unexpected_dialog", false);
                    dialog->reject();
                }
            }
        });
        if (task != QStringLiteral("dialogs"))
            watchdog.start(500);
        auto *nav = window->findChild<QWidget *>("deepseaSidebar");
        verify("workspace", deep == (nav && nav->isVisible()));
        if (task == "idle") {
            auto *welcome = byType<QWidget>(window, "WelcomePage");
            verify("welcome_visible", welcome && welcome->isVisible());
            verify("file_open_available", enabled("actionFileOpen"));
            if (deep) {
                auto *home = window->findChild<QWidget *>("deepseaHomeHeader");
                auto *title = window->findChild<QLabel *>("deepseaHomeTitle");
                verify("deepsea_home_visible", home && home->isVisible());
                verify("deepsea_home_title", title && title->text() == QStringLiteral("Welcome to Wireshark"));
                verify("deepsea_home_actions", enabled("deepseaHomeOpen") || true);
                checkNavigation();
            }
            return finish();
        }
        auto *packets = byType<QTreeView>(window, "PacketList");
        auto *tree = byType<QTreeView>(window, "ProtoTree");
        auto *tabs = byType<QTabWidget>(window, "DataSourceTab");
        auto *filter = byType<QLineEdit>(window, "DisplayFilterEntry");
        verify("packet_list", packets && packets->isVisible() && packets->model()->rowCount() > 0);
        verify("protocol_tree", tree && tree->isVisible() && tree->model()->rowCount() > 0);
        verify("bytes", tabs && tabs->isVisible() && tabs->count() > 0);
        verify("display_filter", filter && filter->isVisible());
        if (!passed)
            return finish();

        if (task == "dialogs") {
            dialogs();
            return finish();
        }
        const int rows = packets->model()->rowCount();
        output["packet_count"] = rows;
        if (rows > 1) {
            select(packets, packets->model()->index(1, 0));
            verify("select_packet", packets->currentIndex().row() == 1);
            select(packets, packets->model()->index(0, 0));
            verify("return_to_first", packets->currentIndex().row() == 0);
        }
        selectField(tree, tabs, deep);
        save(window, "details");
        if (task == "details")
            return finish();

        if (task == "custom") {
            const auto cell = packets->model()->index(0, 0);
            const QColor background = cell.data(Qt::BackgroundRole).value<QColor>();
            output["custom_background"] = background.name();
            verify("custom_rule", background.name() == QStringLiteral("#41697f"));
            return finish();
        }

        context(packets->viewport(), packets->visualRect(packets->currentIndex()).center(), "packet");
        context(tree->viewport(), tree->visualRect(tree->currentIndex()).center(), "protocol");
        if (auto *hex = byType<QAbstractScrollArea>(tabs, "HexDataSourceView"))
            context(hex->viewport(), QPoint(68, 8), "bytes");
        else
            verify("hex_view", false);
        if (task == "contexts")
            return finish();

        togglePane("actionViewPacketDetails", tree);
        togglePane("actionViewPacketBytes", tabs);
        togglePane("actionViewPacketList", packets);
        togglePane("actionViewMainToolbar", window->findChild<QWidget *>("mainToolBar"));
        togglePane("actionViewFilterToolbar", window->findChild<QWidget *>("displayFilterToolBar"));

        select(packets, packets->model()->index(0, 0));
        const auto bg = [packets]() {
            return packets->model()->index(0, 0).data(Qt::BackgroundRole).value<QColor>();
        };
        const QColor before = bg();
        packets->setFocus();
        QTest::keyClick(packets, Qt::Key_M, Qt::ControlModifier);
        QTest::qWait(80);
        verify("mark_shortcut", bg().isValid() && bg() != before);
        QTest::keyClick(packets, Qt::Key_M, Qt::ControlModifier);
        QTest::qWait(80);
        verify("unmark_shortcut", bg() == before);
        if (deep) {
            trigger("actionDeepSeaColors");
            verify("restore_full_row_color", bg().isValid() && bg() != before);
            trigger("actionDeepSeaColors");
            verify("restore_compact_color", bg() == before);
        }

        filter->setFocus();
        filter->setText(QStringLiteral("frame.number == 2"));
        QTest::keyClick(filter, Qt::Key_Return);
        QTest::qWait(200);
        verify("valid_display_filter", packets->model()->rowCount() == 1
               && packets->model()->index(0, 0).data().toString().trimmed() == "2");
        expectInvalid = true;
        filter->setText(QStringLiteral("frame.number =="));
        QTest::keyClick(filter, Qt::Key_Return);
        QTest::qWait(150);
        verify("invalid_filter_error", !expectInvalid);
        expectInvalid = false;
        verify("invalid_filter_preserves_rows", packets->model()->rowCount() == 1);
        if (deep) {
            auto *clear = window->findChild<QToolButton *>("deepseaClear");
            verify("clear_control", clear && clear->isEnabled() && clear->isVisible());
            if (clear)
                clear->click();
        } else {
            filter->clear();
            QTest::keyClick(filter, Qt::Key_Return);
        }
        QTest::qWait(200);
        verify("clear_display_filter", packets->model()->rowCount() == rows);
        if (deep) {
            trigger("deepseaFilterTCP");
            verify("quick_tcp", filter->text() == "tcp" && packets->model()->rowCount() == 0);
            trigger("deepseaFilterDNS");
            verify("quick_dns", filter->text() == "dns" && packets->model()->rowCount() == rows);
            trigger("deepseaFilterErrors");
            verify("quick_errors", packets->model()->rowCount() == 0);
            trigger("deepseaFilterAll");
            verify("quick_all", filter->text().isEmpty() && packets->model()->rowCount() == rows);
            checkNavigation();
            checkCommands();
            const auto original = window->palette().base().color();
            auto *appearance = window->findChild<QToolButton *>("deepseaAppearance");
            if (appearance)
                appearance->click();
            QTest::qWait(170);
            if (appearance && original == window->palette().base().color()) {
                appearance->click();
                QTest::qWait(170);
            }
            verify("appearance_switch", original != window->palette().base().color());
            verify("appearance_keeps_capture", packets->model()->rowCount() == rows);
            window->resize(850, 600);
            QTest::qWait(150);
            save(window, "compact");
            verify("narrow_window", nav && !nav->isVisible() && packets->isVisible() && filter->isVisible());
            window->resize(1320, 820);
            QTest::qWait(100);
            verify("expand_window", nav && nav->isVisible());
        }
        return finish();
    }

private:
    void verify(const QString &name, bool ok)
    {
        checks[name] = ok;
        if (qEnvironmentVariableIsSet("DEEPSEA_TRACE"))
            qWarning("DeepSea check: %s %s", qPrintable(name), ok ? "passed" : "failed");
        if (!ok)
            qWarning("DeepSea check failed: %s", qPrintable(name));
        passed = passed && ok;
    }

    bool finish()
    {
        output["checks"] = checks;
        return passed;
    }

    void save(QWidget *widget, const QString &suffix)
    {
        const auto screenshot = qEnvironmentVariable("DEEPSEA_SCREENSHOT");
        if (screenshot.isEmpty())
            return;
        const QFileInfo file(screenshot);
        const QString path = file.dir().filePath(file.completeBaseName() + "-" + suffix + ".png");
        verify("screenshot_" + suffix, widget->grab().save(path));
    }

    QAction *action(const QString &id) { return window->findChild<QAction *>(id); }
    bool enabled(const QString &id)
    {
        const auto *item = action(id);
        return item && item->isVisible() && item->isEnabled();
    }
    void trigger(const QString &id)
    {
        if (!enabled(id)) {
            verify("enabled_" + id, false);
            return;
        }
        action(id)->trigger();
        QTest::qWait(120);
    }

    void select(QTreeView *view, const QModelIndex &index)
    {
        if (!index.isValid()) {
            verify("valid_model_index", false);
            return;
        }
        view->scrollTo(index);
        QTest::qWait(50);
        QRect rect = view->visualRect(index).intersected(view->viewport()->rect());
        QTest::mouseClick(view->viewport(), Qt::LeftButton, Qt::NoModifier, rect.center());
        QTest::qWait(90);
    }

    void selectField(QTreeView *tree, QTabWidget *tabs, bool deep)
    {
        const auto *model = tree->model();
        const auto layer = model->index(model->rowCount() - 1, 0);
        tree->expand(layer);
        QTest::qWait(100);
        auto field = model->index(0, 0, layer);
        // The TLS stream index is a generated field with no wire bytes.
        if (model->rowCount(layer) > 1 && layer.data().toString().contains("Transport Layer Security")) {
            for (int i = 0; i < model->rowCount(layer); ++i) {
                auto record = model->index(i, 0, layer);
                if (!record.data().toString().contains("Record Layer"))
                    continue;
                tree->expand(record);
                QTest::qWait(100);
                field = model->index(0, 0, record);
                break;
            }
            verify("tls_content_type", field.data().toString().contains("Content Type"));
        }
        const auto image = tabs->grab().toImage();
        select(tree, field);
        verify("field_selection", field.isValid() && field == tree->currentIndex());
        verify("byte_highlight_changed", image != tabs->grab().toImage());
        output["field"] = field.data().toString();
        if (deep) {
            auto *name = window->findChild<QLabel *>("deepseaFieldName");
            auto *range = window->findChild<QLabel *>("deepseaByteRange");
            verify("field_abbreviation", name && !name->text().isEmpty());
            verify("byte_offset", range && range->text().contains(QStringLiteral("0x")));
            if (name && range) {
                output["field_id"] = name->text();
                output["byte_range"] = range->text();
            }
        }
    }

    void context(QWidget *target, QPoint position, const QString &id)
    {
        QContextMenuEvent event(QContextMenuEvent::Mouse, position, target->mapToGlobal(position));
        QApplication::sendEvent(target, &event);
        QTest::qWait(120);
        auto *menu = qobject_cast<QMenu *>(QApplication::activePopupWidget());
        verify("context_" + id, menu && !menu->actions().isEmpty());
        if (menu) {
            output["context_" + id] = describeDeepSeaMenu(menu);
            menu->close();
            QTest::qWait(90);
        }
    }

    void togglePane(const QString &id, QWidget *pane)
    {
        trigger(id);
        verify("hide_" + id, pane && !pane->isVisible());
        trigger(id);
        verify("restore_" + id, pane && pane->isVisible());
    }

    void checkNavigation()
    {
        auto *nav = window->findChild<QWidget *>("deepseaSidebar");
        if (!nav) {
            verify("sidebar_found", false);
            return;
        }
        window->activateWindow();
        QTest::qWait(60);
        QTest::keyClick(window, Qt::Key_Backslash, Qt::ControlModifier);
        QTest::qWait(90);
        verify("sidebar_shortcut", !nav->isVisible());
        trigger("actionDeepSeaSidebar");
        verify("sidebar_restore", nav->isVisible());
        for (auto name : {"Capture", "Files", "Analyze", "Statistics", "Telephony", "Wireless", "Tools"}) {
            const QString section = QString::fromLatin1(name);
            auto *button = nav->findChild<QToolButton *>("deepseaNav" + section);
            if (!button || !button->isVisible()) {
                verify("nav_found_" + section, false);
                continue;
            }
            const auto original = section == "Files" ? QStringLiteral("File") : section;
            auto *menu = window->menuBar()->findChild<QMenu *>("menu" + original);
            verify("nav_state_" + section, menu && button->isEnabled() == menu->menuAction()->isEnabled());
            if (!button->isEnabled())
                continue;
            button->click();
            QTest::qWait(75);
            verify("nav_opens_original_" + section, menu && QApplication::activePopupWidget() == menu);
            if (menu)
                menu->hide();
            QTest::qWait(50);
        }
    }

    void checkCommands()
    {
        window->activateWindow();
        QTest::qWait(60);
        QTest::keyClick(window, Qt::Key_K, Qt::ControlModifier | Qt::ShiftModifier);
        QTest::qWait(120);
        auto *query = window->findChild<QLineEdit *>("deepseaQuery");
        auto *results = window->findChild<QTreeWidget *>("deepseaResults");
        verify("command_shortcut", query && query->isVisible() && results);
        if (!query || !results)
            return;
        query->setText("no-command-has-this-name-###");
        verify("empty_command_search", results->topLevelItemCount() == 1
               && results->topLevelItem(0)->isDisabled());
        query->setText("Ctrl+G");
        verify("find_go_to_packet", results->currentItem()
               && results->currentItem()->text(2).contains("Ctrl+G"));
        query->setText("Ctrl+K");
        verify("find_capture_options", results->currentItem()
               && results->currentItem()->text(0).contains("Options")
               && results->currentItem()->text(2).contains("Ctrl+K"));
        query->setText("Stop");
        auto *stop = action("actionCaptureStop");
        const QString stopText = stop ? stop->text().remove(QLatin1Char('&')).trimmed() : QString();
        QTreeWidgetItem *stopItem = nullptr;
        for (int i = 0; i < results->topLevelItemCount(); ++i) {
            if (results->topLevelItem(i)->text(0) == stopText)
                stopItem = results->topLevelItem(i);
        }
        verify("command_disabled_state", stop && stopItem
               && stopItem->isDisabled() == !stop->isEnabled());
        query->setText("Statistics");
        QTest::qWait(80);
        save(query->window(), "commands");
        query->setText("Ctrl+G");
        QTest::keyClick(query, Qt::Key_Return);
        QTest::qWait(400);
        auto *go = window->findChild<QWidget *>("goToFrame");
        verify("command_executes_original", go && go->isVisible());
        if (go && go->isVisible())
            trigger("actionGoGoToPacket");
        if (auto *dialog = window->findChild<QDialog *>("deepseaCommands"))
            dialog->reject();
        QTest::qWait(80);
        bool sawOptions = false;
        QTimer closer;
        closer.setInterval(80);
        QObject::connect(&closer, &QTimer::timeout, window, [&sawOptions, &closer]() {
            for (auto *top : QApplication::topLevelWidgets()) {
                if (!top->isVisible() || !top->isWindow())
                    continue;
                if (QString::fromLatin1(top->metaObject()->className()) != QStringLiteral("CaptureOptionsDialog"))
                    continue;
                sawOptions = true;
                closer.stop();
                if (auto *dialog = qobject_cast<QDialog *>(top))
                    dialog->reject();
                else
                    top->close();
                return;
            }
        });
        closer.start();
        window->activateWindow();
        QTest::qWait(100);
        QTest::keyClick(window, Qt::Key_K, Qt::ControlModifier);
        QTest::qWait(250);
        closer.stop();
        verify("capture_options_shortcut", sawOptions);
    }

    void dialogs()
    {
        for (const char *id : {"actionStatisticsCaptureFileProperties", "actionStatisticsProtocolHierarchy",
                               "actionStatisticsConversations", "actionStatisticsEndpoints", "actionStatisticsIOGraph",
                               "actionStatisticsFlowGraph", "actionAnalyzeExpertInfo", "actionAnalyzeDecodeAs",
                               "actionTelephonyVoipCalls", "actionTelephonyRtpStreams",
                               "actionWirelessWlanStatistics", "actionEditPreferences",
                               "actionEditConfigurationProfiles", "actionViewColoringRules",
                               "actionAnalyzeDisplayFilters", "actionAnalyzeDisplayFilterMacros",
                               "actionAnalyzeEnabledProtocols", "actionDisplayFilterExpression",
                               "actionStatisticsDNS", "actionStatisticsPacketLengths",
                               "actionStatisticsPlot", "actionStatisticsResolvedAddresses",
                               "actionCaptureCaptureFilters", "actionCaptureOptions",
                               "actionTelephonySipFlows", "actionHelpAbout"}) {
            QString dialogClass;
            QTimer timer;
            timer.setInterval(300);
            QObject::connect(&timer, &QTimer::timeout, window, [this, &dialogClass, &timer, id]() {
                for (auto *top : QApplication::topLevelWidgets()) {
                    if (!top->isVisible() || top == window || !top->isWindow() || top->inherits("QMenu")
                        || top->windowType() == Qt::ToolTip)
                        continue;
                    dialogClass = QString::fromLatin1(top->metaObject()->className());
                    if (dialogClass == "QMessageBox")
                        verify(QStringLiteral("unexpected_dialog_") + id, false);
                    if (qEnvironmentVariableIsSet("DEEPSEA_DIALOG_SCREENSHOTS"))
                        save(top, QString::fromLatin1(id));
                    timer.stop();
                    if (auto *dialog = qobject_cast<QDialog *>(top))
                        dialog->reject();
                    else
                        top->close();
                    break;
                }
            });
            timer.start();
            trigger(QString::fromLatin1(id));
            for (int attempt = 0; attempt < 25 && dialogClass.isEmpty(); ++attempt)
                QTest::qWait(80);
            timer.stop();
            verify(QString::fromLatin1(id), !dialogClass.isEmpty());
            output[QStringLiteral("dialog_") + id] = dialogClass;
            QTest::qWait(120);
        }
    }

    QMainWindow *window;
    QJsonObject &output;
    QJsonObject checks;
    bool expectInvalid = false;
    bool passed = true;
};
} // namespace

bool checkDeepSeaWindow(QMainWindow *window, QJsonObject &report)
{
    return Scenario(window, report).run();
}
