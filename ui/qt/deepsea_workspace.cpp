// SPDX-License-Identifier: GPL-2.0-or-later
#include "deepsea_workspace.h"

#include "wireshark_main_window.h"
#include <ui_wireshark_main_window.h>
#include <ui/qt/utils/deepsea_theme.h>
#include <ui/qt/utils/themes/themed_icon.h>
#include <ui/qt/widgets/display_filter_entry.h>
#include <ui/recent.h>

#include <QApplication>
#include <QAbstractItemView>
#include <QLocale>
#include <QBoxLayout>
#include <QLabel>
#include <QMenu>
#include <QScrollArea>
#include <QStyle>
#include <QTimer>
#include <QToolBar>
#include <QToolButton>

namespace {

QToolButton *button(QWidget *parent, const QString &name, const QString &label,
                    const char *icon = nullptr)
{
    auto *control = new QToolButton(parent);
    control->setObjectName(name);
    control->setText(label);
    control->setAccessibleName(label);
    control->setToolTip(label);
    control->setAutoRaise(true);
    control->setFocusPolicy(Qt::StrongFocus);
    control->setSizePolicy(QSizePolicy::Expanding, QSizePolicy::Preferred);
    control->setToolButtonStyle(icon ? Qt::ToolButtonTextBesideIcon : Qt::ToolButtonTextOnly);
    if (icon)
        control->setIcon(ThemedIcon(icon));
    return control;
}

QLabel *label(QWidget *parent, const QString &name, const QString &title = {})
{
    auto *text = new QLabel(title, parent);
    text->setObjectName(name);
    text->setTextFormat(Qt::PlainText);
    return text;
}

class Workspace final : public QObject {
    Q_DECLARE_TR_FUNCTIONS(DeepSeaWorkspace)
public:
    Workspace(WiresharkMainWindow *window, Ui::WiresharkMainWindow *ui, DisplayFilterEntry *filter) :
        QObject(window), window_(window), ui_(ui), filter_(filter)
    {
        auto *theme = ThemeManager::instance();
        connect(theme, &ThemeManager::themeChanged, this, &Workspace::syncTheme);
        syncTheme();
    }

private:
    void create()
    {
        const auto viewAction = [this](const char *id, const QString &title) {
            auto *action = new QAction(title, this);
            action->setObjectName(QString::fromLatin1(id));
            ui_->menuView->addAction(action);
            return action;
        };
        sidebarToggle_ = viewAction("actionDeepSeaSidebar", tr("DeepSea sidebar"));
        sidebarToggle_->setCheckable(true);
        sidebarToggle_->setChecked(!recent.gui_deepsea_sidebar_hidden);
        sidebarToggle_->setShortcut(QKeySequence(Qt::CTRL | Qt::Key_Backslash));
        connect(sidebarToggle_, &QAction::toggled, this, [this](bool checked) {
            recent.gui_deepsea_sidebar_hidden = !checked;
            updateGeometry();
        });
        commands_ = viewAction("actionDeepSeaCommands", tr("Quick command…"));
        commands_->setShortcut(QKeySequence(Qt::CTRL | Qt::SHIFT | Qt::Key_K));
        connect(commands_, &QAction::triggered, this, [this]() {
            if (ui_->centralWidget->isEnabled())
                showDeepSeaCommands(ui_->menuBar);
        });
        colors_ = viewAction("actionDeepSeaColors", tr("Compact packet colors"));
        colors_->setCheckable(true);
        colors_->setChecked(!recent.gui_deepsea_classic_colors);
        connect(colors_, &QAction::toggled, this, [this](bool checked) {
            recent.gui_deepsea_classic_colors = !checked;
            // Repaint the views without touching the profile's coloring rules.
            ui_->mainStack->update();
            for (auto *view : ui_->mainStack->findChildren<QAbstractItemView *>())
                view->viewport()->update();
        });

        // Keep the existing central widget as the focus/freeze boundary. Only
        // group its existing layout items, without replacing any pane or splitter.
        auto *row = new QHBoxLayout;
        auto *body = new QVBoxLayout;
        body->setSpacing(0);
        row->setSpacing(0);
        while (ui_->verticalLayout->count())
            body->addItem(ui_->verticalLayout->takeAt(0));
        ui_->verticalLayout->addLayout(row);
        createSidebar(row);
        row->addLayout(body, 1);
        createToolbar();
        createFilters(body);

        window_->installEventFilter(this);
        title_->installEventFilter(this);
        ui_->menuBar->installEventFilter(this);
        ui_->centralWidget->installEventFilter(this);
        ui_->displayFilterToolBar->installEventFilter(this);
        connect(ui_->mainStack, &QStackedWidget::currentChanged, this, &Workspace::updateSession);
        connect(window_->captureFile(), &CaptureFile::captureEvent, this, &Workspace::queueUpdate);
        connect(window_, &QWidget::windowTitleChanged, this, &Workspace::queueUpdate);
        connect(filter_, &DisplayFilterEntry::filterPackets, this, &Workspace::queueUpdate);
        connect(ui_->mainToolBar, &QToolBar::toolButtonStyleChanged, this, &Workspace::styleCaptureButtons);
        connect(ui_->mainToolBar, &QToolBar::iconSizeChanged, this, &Workspace::styleCaptureButtons);
        connect(ui_->displayFilterToolBar, &QToolBar::visibilityChanged, this, &Workspace::updateSession);
    }

    void createSidebar(QHBoxLayout *row)
    {
        sidebar_ = new QScrollArea(ui_->centralWidget);
        sidebar_->setObjectName(QStringLiteral("deepseaSidebar"));
        sidebar_->setAccessibleName(tr("Workspace navigation"));
        sidebar_->setWidgetResizable(true);
        sidebar_->setFrameShape(QFrame::NoFrame);
        sidebar_->setHorizontalScrollBarPolicy(Qt::ScrollBarAlwaysOff);
        sidebar_->setFocusPolicy(Qt::NoFocus);
        auto *panel = new QWidget;
        panel->setObjectName(QStringLiteral("deepseaNavigation"));
        auto *layout = new QVBoxLayout(panel);
        layout->setSpacing(2);
        layout->setContentsMargins(10, 8, 10, 10);
        const auto section = [panel, layout](const QString &title) {
            layout->addWidget(label(panel, QStringLiteral("section"), title));
        };
        const auto nav = [this, panel, layout](const char *name, const QString &text,
                                               const char *icon, QAction *action) {
            auto *item = button(panel, QStringLiteral("deepseaNav") + QString::fromLatin1(name), text, icon);
            item->setToolTip(action->toolTip().isEmpty() ? text : action->toolTip());
            // Never reparent or clone an upstream action. The original menu
            // owns its dynamic entries and updates them in aboutToShow.
            const auto refresh = [item, action]() {
                item->setEnabled(action->isEnabled());
                item->setVisible(action->isVisible());
            };
            connect(action, &QAction::changed, item, refresh);
            refresh();
            connect(item, &QToolButton::clicked, item, [this, item, action]() {
                if (!ui_->menuBar->isEnabled() || !action->isEnabled() || !action->isVisible())
                    return;
                if (auto *menu = action->menu())
                    menu->popup(item->mapToGlobal(QPoint(item->width(), 0)));
                else
                    action->trigger();
            });
            layout->addWidget(item);
        };
        section(tr("WORKSPACE"));
        nav("Capture", tr("Capture"), "deepsea-capture", ui_->menuCapture->menuAction());
        nav("Files", tr("Capture files"), "deepsea-files", ui_->menuFile->menuAction());
        nav("Analyze", tr("Analyze"), "deepsea-analyze", ui_->menuAnalyze->menuAction());
        nav("Statistics", tr("Statistics"), "deepsea-stats", ui_->menuStatistics->menuAction());
        nav("Conversations", tr("Conversations"), "deepsea-conversations", ui_->actionStatisticsConversations);
        nav("Expert", tr("Expert info"), "deepsea-expert", ui_->actionAnalyzeExpertInfo);
        nav("Telephony", tr("Telephony"), "deepsea-phone", ui_->menuTelephony->menuAction());
        nav("Wireless", tr("Wireless"), "deepsea-wireless", ui_->menuWireless->menuAction());
        nav("Tools", tr("Tools"), "deepsea-tools", ui_->menuTools->menuAction());
#ifdef HAVE_LIBPCAP
        layout->addSpacing(12);
        section(tr("INTERFACES"));
        nav("Options", tr("Capture options"), "deepsea-network", ui_->actionCaptureOptions);
        nav("Refresh", tr("Refresh interfaces"), "file-reload", ui_->actionCaptureRefreshInterfaces);
#endif
        layout->addStretch(1);
        nav("Preferences", tr("Preferences"), "capture-options", ui_->actionEditPreferences);
        auto *appearance = button(panel, QStringLiteral("deepseaAppearance"), tr("Appearance"), "appearance-system");
        connect(appearance, &QToolButton::clicked, window_, &WiresharkMainWindow::cycleAppearanceMode);
        appearance_ = appearance;
        layout->addWidget(appearance);
        sidebar_->setWidget(panel);
        row->addWidget(sidebar_);
    }

    void createToolbar()
    {
        auto *toolbar = ui_->mainToolBar;
        auto *brand = new QWidget(toolbar);
        brand->setObjectName(QStringLiteral("deepseaBrand"));
        auto *brandLayout = new QHBoxLayout(brand);
        brandLayout->setContentsMargins(14, 0, 10, 0);
        fin_ = label(brand, QStringLiteral("deepseaFin"));
        brandLayout->addWidget(fin_);
        brandLayout->addWidget(label(brand, QStringLiteral("deepseaName"), QStringLiteral("DeepSea")), 1);
        auto *collapse = button(brand, QStringLiteral("deepseaCollapse"), tr("Toggle sidebar"), "deepsea-sidebar");
        collapse->setToolButtonStyle(Qt::ToolButtonIconOnly);
        collapse->setSizePolicy(QSizePolicy::Fixed, QSizePolicy::Fixed);
        connect(collapse, &QToolButton::clicked, sidebarToggle_, &QAction::trigger);
        brandLayout->addWidget(collapse);
        brand_ = toolbar->insertWidget(ui_->actionCaptureStart, brand);

        auto *session = new QWidget(toolbar);
        session->setObjectName(QStringLiteral("deepseaSession"));
        auto *column = new QVBoxLayout(session);
        column->setContentsMargins(14, 6, 10, 6);
        column->setSpacing(2);
        title_ = label(session, QStringLiteral("deepseaTitle"));
        subtitle_ = label(session, QStringLiteral("deepseaSubtitle"));
        title_->setSizePolicy(QSizePolicy::Ignored, QSizePolicy::Preferred);
        subtitle_->setSizePolicy(QSizePolicy::Ignored, QSizePolicy::Preferred);
        column->addWidget(title_);
        column->addWidget(subtitle_);
        session->setSizePolicy(QSizePolicy::Expanding, QSizePolicy::Preferred);
        session_ = toolbar->insertWidget(ui_->actionCaptureStart, session);

        auto *filterbar = ui_->displayFilterToolBar;
        auto *search = new QWidget(filterbar);
        search->setObjectName(QStringLiteral("deepseaSearch"));
        auto *layout = new QHBoxLayout(search);
        layout->setContentsMargins(10, 3, 10, 5);
        auto *command = button(search, QStringLiteral("deepseaCommand"), tr("Quick command"), "find");
        const QString shortcut = commands_->shortcut().toString(QKeySequence::NativeText);
        command->setToolTip(tr("Quick command (%1)").arg(shortcut));
        command->setAccessibleDescription(shortcut);
        connect(command, &QToolButton::clicked, commands_, &QAction::trigger);
        layout->addWidget(command);
        search_ = filterbar->insertWidget(filterbar->actions().first(), search);

        auto *apply = button(filterbar, QStringLiteral("deepseaApply"), tr("Apply"));
        auto *clear = button(filterbar, QStringLiteral("deepseaClear"), tr("Clear"));
        apply->setSizePolicy(QSizePolicy::Fixed, QSizePolicy::Preferred);
        clear->setSizePolicy(QSizePolicy::Fixed, QSizePolicy::Preferred);
        connect(apply, &QToolButton::clicked, filter_, &DisplayFilterEntry::applyDisplayFilter);
        connect(clear, &QToolButton::clicked, this, [this]() { selectFilter({}); });
        connect(filter_, &QLineEdit::textChanged, clear, [clear](const QString &text) {
            clear->setEnabled(!text.isEmpty());
        });
        clear->setEnabled(!filter_->text().isEmpty());
        apply_ = filterbar->insertWidget(ui_->actionNewDisplayFilterExpression, apply);
        clear_ = filterbar->insertWidget(ui_->actionNewDisplayFilterExpression, clear);
    }

    void createFilters(QVBoxLayout *body)
    {
        filters_ = new QToolBar(ui_->centralWidget);
        filters_->setObjectName(QStringLiteral("deepseaFilters"));
        filters_->setAccessibleName(tr("Quick display filters"));
        filters_->setToolButtonStyle(Qt::ToolButtonTextOnly);
        filters_->addWidget(label(filters_, QStringLiteral("filterLabel"), tr("Quick filters")));
        const auto add = [this](const QString &title, const QString &expression) {
            auto *action = filters_->addAction(title);
            action->setObjectName(QStringLiteral("deepseaFilter") + (expression.isEmpty() ? QStringLiteral("All")
                : expression.startsWith(QLatin1Char('_')) ? QStringLiteral("Errors") : expression.toUpper()));
            action->setCheckable(true);
            action->setData(expression);
            action->setToolTip(expression.isEmpty() ? tr("Clear the display filter") : expression);
            connect(action, &QAction::triggered, this, [this, expression]() { selectFilter(expression); });
            presets_.append(action);
        };
        add(tr("All"), {});
        for (const auto &protocol : {"tcp", "tls", "dns", "http", "udp", "arp"})
            add(QString::fromLatin1(protocol).toUpper(), QString::fromLatin1(protocol));
        add(tr("Errors"), QStringLiteral("_ws.expert.severity == \"Warning\" || _ws.expert.severity == \"Error\""));
        body->insertWidget(0, filters_);
    }

    void selectFilter(const QString &expression)
    {
        if (!active_ || !filter_->isEnabled())
            return;
        filter_->setDisplayFilter(expression);
        filter_->applyDisplayFilter();
        queueUpdate();
    }

    void queueUpdate()
    {
        if (pending_ || !active_)
            return;
        pending_ = true;
        QTimer::singleShot(0, this, [this]() {
            pending_ = false;
            updateSession();
        });
    }

    void updateSession()
    {
        if (!active_)
            return;
        auto *file = window_->captureFile();
        const auto *cf = file->capFile();
        const bool loaded = cf && ui_->mainStack->currentWidget() != ui_->welcomePage;
        const QString name = loaded ? file->fileDisplayName() : tr("Capture");
        const QString details = loaded
            ? tr("%1 of %2 packets").arg(QLocale().toString(cf->displayed_count), QLocale().toString(cf->count))
            : tr("Network analyzer");
        const int width = qMax(0, title_->width());
        title_->setText(title_->fontMetrics().elidedText(name, Qt::ElideMiddle, width));
        title_->setToolTip(name);
        subtitle_->setText(subtitle_->fontMetrics().elidedText(details, Qt::ElideRight, width));
        subtitle_->setToolTip(details);
        filters_->setVisible(loaded && !ui_->displayFilterToolBar->isHidden());
        updateEnabled();
        const QString current = loaded ? file->displayFilter() : QString();
        for (auto *action : presets_)
            action->setChecked(current == action->data().toString());
    }

    void styleCaptureButtons()
    {
        if (!sidebar_)
            return;
        auto *bar = ui_->mainToolBar;
        const bool textBeside = active_ && bar->toolButtonStyle() == Qt::ToolButtonIconOnly
                                && window_->width() >= 1100;
        for (auto *action : {ui_->actionCaptureStart, ui_->actionCaptureStop, ui_->actionCaptureOptions}) {
            auto *item = qobject_cast<QToolButton *>(bar->widgetForAction(action));
            if (!item)
                continue;
            item->setObjectName(action->objectName() + QStringLiteral("Button"));
            item->setToolButtonStyle(textBeside ? Qt::ToolButtonTextBesideIcon : bar->toolButtonStyle());
        }
    }

    void updateGeometry()
    {
        if (!active_)
            return;
        const int width = qMax(202, window_->fontMetrics().horizontalAdvance(QStringLiteral("M")) * 17);
        // The window's own minimum width (menus and toolbars) can exceed a
        // fixed breakpoint; compact the sidebar when the window is near it.
        const int expandedWidth = qMax(920, window_->minimumSizeHint().width() + 40);
        const bool expanded = sidebarToggle_->isChecked() && window_->width() >= expandedWidth;
        sidebar_->setVisible(expanded);
        sidebar_->setFixedWidth(width);
        brand_->setVisible(expanded);
        search_->setVisible(expanded);
        ui_->mainToolBar->widgetForAction(brand_)->setFixedWidth(width);
        ui_->displayFilterToolBar->widgetForAction(search_)->setFixedWidth(width);
        auto *session = ui_->mainToolBar->widgetForAction(session_);
        session->setMinimumWidth(window_->width() < 720 ? 98 : 185);
        session->setMaximumWidth(qMax(185, window_->width() / 4));
        styleCaptureButtons();
        queueUpdate();
    }

    void syncTheme()
    {
        active_ = deepSeaThemeActive();
        if (!active_ && !sidebar_)
            return;
        if (!sidebar_)
            create();
        const QString sheet = active_ ? ThemeManager::styleSheet("deepsea") : QString();
        for (auto *widget : {static_cast<QWidget *>(ui_->mainToolBar),
                             static_cast<QWidget *>(ui_->displayFilterToolBar),
                             static_cast<QWidget *>(ui_->menuBar),
                             static_cast<QWidget *>(ui_->statusBar), static_cast<QWidget *>(sidebar_),
                             static_cast<QWidget *>(filters_)})
            widget->setStyleSheet(sheet);
        for (auto *action : {sidebarToggle_, commands_, colors_, session_, apply_, clear_})
            action->setVisible(active_);
        styleCaptureButtons();
        if (!active_) {
            brand_->setVisible(false);
            search_->setVisible(false);
            sidebar_->hide();
            filters_->hide();
            return;
        }

        const ThemedIcon logo(QStringLiteral(":/svg_icons/deepsea-fin.svg"), ThemeManager::BrandPrimary);
        const int iconSize = window_->fontMetrics().height() + 10;
        fin_->setPixmap(logo.pixmap(QSize(iconSize, iconSize), window_->devicePixelRatioF()));
        appearance_->setIcon(ui_->actionViewAppearanceMode->icon());
        appearance_->setToolTip(ui_->actionViewAppearanceMode->toolTip());
        switch (ThemeManager::instance()->mode()) {
        case ThemeManager::ThemeMode::Dark:
            appearance_->setText(tr("Dark theme"));
            break;
        case ThemeManager::ThemeMode::Light:
            appearance_->setText(tr("Light theme"));
            break;
        case ThemeManager::ThemeMode::System:
            appearance_->setText(tr("System theme"));
            break;
        }
        updateGeometry();
        updateEnabled();
        updateSession();
    }

    void updateEnabled()
    {
        if (!active_)
            return;
        const bool enabled = ui_->menuBar->isEnabled() && ui_->centralWidget->isEnabled();
        sidebar_->setEnabled(enabled);
        commands_->setEnabled(enabled);
        sidebarToggle_->setEnabled(enabled);
        colors_->setEnabled(enabled);
        filters_->setEnabled(enabled && ui_->displayFilterToolBar->isEnabled());
    }

    bool eventFilter(QObject *watched, QEvent *event) override
    {
        if (active_) {
            if (event->type() == QEvent::EnabledChange)
                updateEnabled();
            if (watched == window_ && (event->type() == QEvent::Resize || event->type() == QEvent::FontChange))
                updateGeometry();
            if (watched == title_ && event->type() == QEvent::Resize)
                queueUpdate();
        }
        return QObject::eventFilter(watched, event);
    }

    WiresharkMainWindow *window_;
    Ui::WiresharkMainWindow *ui_;
    DisplayFilterEntry *filter_;
    QScrollArea *sidebar_ = nullptr;
    QToolBar *filters_ = nullptr;
    QToolButton *appearance_ = nullptr;
    QList<QAction *> presets_;
    QAction *sidebarToggle_ = nullptr;
    QAction *commands_ = nullptr;
    QAction *colors_ = nullptr;
    QAction *brand_ = nullptr;
    QAction *session_ = nullptr;
    QAction *search_ = nullptr;
    QAction *apply_ = nullptr;
    QAction *clear_ = nullptr;
    QLabel *fin_ = nullptr;
    QLabel *title_ = nullptr;
    QLabel *subtitle_ = nullptr;
    bool active_ = false;
    bool pending_ = false;
};

} // namespace

void installDeepSeaWorkspace(WiresharkMainWindow *window, Ui::WiresharkMainWindow *ui,
                             DisplayFilterEntry *filter)
{
    new Workspace(window, ui, filter);
}

QWidget *createDeepSeaPane(WiresharkMainWindow *window, QWidget *viewer, DeepSeaPane type)
{
    const bool bytes = type == DeepSeaPane::PacketBytes;
    auto *panel = new QWidget(viewer->parentWidget());
    panel->setObjectName(bytes ? QStringLiteral("deepseaBytesPane") : QStringLiteral("deepseaDetailsPane"));
    auto *layout = new QVBoxLayout(panel);
    layout->setContentsMargins(0, 0, 0, 0);
    layout->setSpacing(0);
    auto *heading = new QFrame(panel);
    heading->setObjectName(QStringLiteral("deepseaPaneHeading"));
    auto *row = new QHBoxLayout(heading);
    row->setContentsMargins(12, 7, 12, 7);
    auto *icon = label(heading, QStringLiteral("paneIcon"));
    row->addWidget(icon);
    const QString title = bytes ? WiresharkMainWindow::tr("Packet bytes") : WiresharkMainWindow::tr("Protocol details");
    row->addWidget(label(heading, QStringLiteral("paneTitle"), title));
    auto *selection = label(heading, bytes ? QStringLiteral("deepseaByteRange") : QStringLiteral("deepseaFieldName"));
    selection->setAlignment(Qt::AlignRight | Qt::AlignVCenter);
    selection->setSizePolicy(QSizePolicy::Ignored, QSizePolicy::Preferred);
    row->addWidget(selection, 1);
    layout->addWidget(heading);
    layout->addWidget(viewer, 1);
    panel->setFocusProxy(viewer);

    const auto refresh = [heading, icon, bytes]() {
        const bool enabled = deepSeaThemeActive();
        heading->setVisible(enabled);
        if (enabled) {
            heading->setStyleSheet(ThemeManager::styleSheet("deepsea"));
            const int side = heading->fontMetrics().height();
            const ThemedIcon glyph(bytes ? "deepsea-bytes" : "deepsea-analyze");
            icon->setPixmap(glyph.pixmap(QSize(side, side), heading->devicePixelRatioF()));
        }
    };
    refresh();
    QObject::connect(ThemeManager::instance(), &ThemeManager::themeChanged, heading, refresh);
    QObject::connect(window, &MainWindow::framesSelected, selection, &QLabel::clear);
    QObject::connect(window, &MainWindow::fieldSelected, selection, [selection, bytes](FieldInformation *field) {
        QString text;
        if (field && field->isValid()) {
            if (!bytes) {
                text = field->headerInfo().abbreviation;
            } else {
                const auto range = field->position();
                if (range.length > 0)
                    text = WiresharkMainWindow::tr("Offset 0x%1 · %2 B")
                               .arg(range.start, 4, 16, QLatin1Char('0')).arg(range.length);
            }
        }
        selection->setText(text);
        selection->setToolTip(text);
    });
    return panel;
}
