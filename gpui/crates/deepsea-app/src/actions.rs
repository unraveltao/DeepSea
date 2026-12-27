//! Application-level actions dispatched from keybindings and buttons.

use gpui::actions;

actions!(
    deepsea,
    [
        OpenFile,
        GoToFrame,
        CommandPalette,
        FocusFilter,
        ApplyFilter,
        ClearFilter,
        ToggleTheme,
        NextFrame,
        PrevFrame,
        NextPage,
        PrevPage,
        ExpandAll,
        CollapseAll,
        OpenCaptureOptions,
        Quit,
    ]
);
