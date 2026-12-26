// SPDX-License-Identifier: GPL-2.0-or-later
#pragma once

#include <app/application_flavor.h>
#include <ui/qt/utils/theme_manager.h>

// Personal themes and Stratoshark must not change their window layout.
inline bool deepSeaThemeActive()
{
    const auto info = ThemeManager::instance()->info();
    return application_flavor_is_wireshark() && info.builtIn && info.internalName == QStringLiteral("deepsea");
}
