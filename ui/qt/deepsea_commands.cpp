// SPDX-License-Identifier: GPL-2.0-or-later
#include "deepsea_workspace.h"

#include <QAction>
#include <QCoreApplication>
#include <QDialog>
#include <QHeaderView>
#include <QKeyEvent>
#include <QLineEdit>
#include <QMenu>
#include <QMenuBar>
#include <QPointer>
#include <QTimer>
#include <QTreeWidget>
#include <QVBoxLayout>

namespace {

// Menu items can disappear on file close, plugin reload, or profile switch.
// Resolve the entire path again before invoking anything.
struct Command {
    QList<QPointer<QAction>> path;
    QString title;
    QString location;
    QString keys;

    bool available(QMenuBar *bar) const
    {
        if (!bar || !bar->isEnabled())
            return false;
        const QWidget *parent = bar;
        for (const auto &action : path) {
            if (!parent || !action || !action->isVisible() || !action->isEnabled()
                || !parent->actions().contains(action))
                return false;
            parent = action->menu();
        }
        return true;
    }
};

class CommandDialog final : public QDialog {
    Q_DECLARE_TR_FUNCTIONS(DeepSeaCommands)
public:
    explicit CommandDialog(QMenuBar *bar) :
        QDialog(bar->window()), bar_(bar), query_(new QLineEdit(this)), list_(new QTreeWidget(this))
    {
        setObjectName(QStringLiteral("deepseaCommands"));
        setAttribute(Qt::WA_DeleteOnClose);
        setWindowTitle(tr("Quick command"));
        setWindowModality(Qt::WindowModal);
        resize(qMin(740, bar->window()->width()), qMin(470, bar->window()->height()));
        auto *layout = new QVBoxLayout(this);
        layout->setContentsMargins(14, 14, 14, 14);
        layout->addWidget(query_);
        layout->addWidget(list_);
        query_->setObjectName(QStringLiteral("deepseaQuery"));
        query_->setAccessibleName(tr("Search menu commands"));
        query_->setPlaceholderText(tr("Search by command, menu or shortcut…"));
        query_->setClearButtonEnabled(true);
        query_->setMinimumHeight(fontMetrics().height() + 18);
        query_->installEventFilter(this);
        list_->setObjectName(QStringLiteral("deepseaResults"));
        list_->setAccessibleName(tr("Matching commands"));
        list_->setHeaderLabels({tr("Command"), tr("Menu"), tr("Shortcut")});
        list_->setRootIsDecorated(false);
        list_->setUniformRowHeights(true);
        list_->setFrameShape(QFrame::NoFrame);
        list_->header()->setStretchLastSection(false);
        list_->header()->setSectionResizeMode(0, QHeaderView::Stretch);
        list_->header()->resizeSection(1, width() / 3);
        list_->header()->setSectionResizeMode(2, QHeaderView::ResizeToContents);
        setStyleSheet(QStringLiteral("QTreeWidget::item {padding: 5px 2px;}"));
        append(bar->actions(), {}, {});
        connect(query_, &QLineEdit::textChanged, this, &CommandDialog::search);
        connect(query_, &QLineEdit::returnPressed, this, [this]() { invoke(list_->currentItem()); });
        connect(list_, &QTreeWidget::itemActivated, this, &CommandDialog::invoke);
        search(QString());
        query_->setFocus();
    }

protected:
    bool eventFilter(QObject *target, QEvent *event) override
    {
        if (target == query_ && event->type() == QEvent::KeyPress) {
            auto *key = static_cast<QKeyEvent *>(event);
            switch (key->key()) {
            case Qt::Key_Up:
            case Qt::Key_Down:
            case Qt::Key_PageUp:
            case Qt::Key_PageDown:
                QCoreApplication::sendEvent(list_, key);
                return true;
            default:
                break;
            }
        }
        return QDialog::eventFilter(target, event);
    }

private:
    void append(const QList<QAction *> &actions, const QString &location,
                const QList<QPointer<QAction>> &ancestors)
    {
        for (QAction *action : actions) {
            if (action->isSeparator() || !action->isVisible() || ancestors.contains(action)
                || action->objectName() == QStringLiteral("actionDeepSeaCommands"))
                continue;
            QString name = action->text().remove(QLatin1Char('&')).trimmed();
            if (name.isEmpty())
                continue;
            QList<QPointer<QAction>> path = ancestors;
            path.append(action);
            if (action->menu()) {
                const QString prefix = location.isEmpty() ? name : location + QStringLiteral(" / ") + name;
                append(action->menu()->actions(), prefix, path);
                continue;
            }
            QStringList keys;
            for (const auto &shortcut : action->shortcuts())
                keys << shortcut.toString(QKeySequence::NativeText);
            commands_.append(Command{path, name, location, keys.join(QStringLiteral(", "))});
        }
    }

    void search(const QString &query)
    {
        list_->clear();
        QTreeWidgetItem *first = nullptr;
        const auto terms = query.simplified().split(QLatin1Char(' '), Qt::SkipEmptyParts);
        for (int i = 0; i < commands_.size(); ++i) {
            const auto &command = commands_.at(i);
            const QString haystack = command.title + QLatin1Char(' ') + command.location
                                     + QLatin1Char(' ') + command.keys;
            bool matches = true;
            for (const QString &term : terms)
                if (!haystack.contains(term, Qt::CaseInsensitive)) {
                    matches = false;
                    break;
                }
            if (!matches)
                continue;
            auto *item = new QTreeWidgetItem(list_, {command.title, command.location, command.keys});
            item->setData(0, Qt::UserRole, i);
            item->setToolTip(0, command.title);
            item->setToolTip(1, command.location);
            item->setDisabled(!command.available(bar_));
            if (!first && !item->isDisabled())
                first = item;
        }
        if (first)
            list_->setCurrentItem(first);
        if (!list_->topLevelItemCount()) {
            auto *empty = new QTreeWidgetItem(list_, {tr("No matching command")});
            empty->setDisabled(true);
        }
    }

    void invoke(QTreeWidgetItem *item)
    {
        if (!item || item->isDisabled() || !isVisible())
            return;
        const auto command = commands_.at(item->data(0, Qt::UserRole).toInt());
        // Drop modality before invoking a menu action that may open a file dialog.
        accept();
        QTimer::singleShot(0, bar_, [bar = bar_, command]() {
            if (command.available(bar))
                command.path.last()->trigger();
        });
    }

    QMenuBar *bar_;
    QLineEdit *query_;
    QTreeWidget *list_;
    QList<Command> commands_;
};

} // namespace

void showDeepSeaCommands(QMenuBar *menuBar)
{
    if (menuBar->isEnabled())
        (new CommandDialog(menuBar))->open();
}
