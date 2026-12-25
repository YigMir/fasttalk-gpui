//! Keeps the window active while keyboard focus moves into or out of one of
//! its child windows, such as a native WebView embedded in it, or during a
//! transient X11 keyboard grab (`NotifyMode::GRAB` / `NotifyMode::UNGRAB`).
//!
//! X11 reports child-window focus moves as `FocusOut`/`FocusIn` with detail
//! `NotifyInferior`, and passive or active keyboard grabs (such as `XGrabKey`
//! global shortcuts or a window manager's Alt+Tab grab) as `FocusOut` with
//! mode `GRAB` followed by `FocusIn` with mode `UNGRAB`. Neither changes the
//! window that holds real input focus: if focus genuinely moves to another
//! window while a grab is held (for example via `XSetInputFocus`), X11
//! delivers `FocusOut`/`FocusIn` with mode `WHILE_GRABBED`, which we honor so
//! active window state stays accurate during and after any grab.

use x11rb::protocol::xproto::{NotifyDetail, NotifyMode};

/// Whether an X11 `FocusIn` or `FocusOut` event does not change real window focus.
pub(crate) fn should_ignore(detail: NotifyDetail, mode: NotifyMode) -> bool {
    detail == NotifyDetail::INFERIOR || matches!(mode, NotifyMode::GRAB | NotifyMode::UNGRAB)
}

#[cfg(test)]
mod tests {
    use super::should_ignore;
    use x11rb::protocol::xproto::{NotifyDetail, NotifyMode};

    #[test]
    fn ignores_inferior_and_transient_grab_ungrab_modes() {
        assert!(should_ignore(NotifyDetail::INFERIOR, NotifyMode::NORMAL));
        assert!(should_ignore(NotifyDetail::INFERIOR, NotifyMode::WHILE_GRABBED));
        assert!(should_ignore(NotifyDetail::NONLINEAR, NotifyMode::GRAB));
        assert!(should_ignore(NotifyDetail::ANCESTOR, NotifyMode::GRAB));
        assert!(should_ignore(NotifyDetail::NONLINEAR, NotifyMode::UNGRAB));
        assert!(should_ignore(NotifyDetail::ANCESTOR, NotifyMode::UNGRAB));
    }

    #[test]
    fn honors_normal_and_while_grabbed_focus_changes() {
        for detail in [
            NotifyDetail::ANCESTOR,
            NotifyDetail::VIRTUAL,
            NotifyDetail::NONLINEAR,
            NotifyDetail::NONLINEAR_VIRTUAL,
        ] {
            assert!(!should_ignore(detail, NotifyMode::NORMAL));
            assert!(
                !should_ignore(detail, NotifyMode::WHILE_GRABBED),
                "real SetInputFocus changes during a grab arrive as WHILE_GRABBED and must update active state"
            );
        }
    }
}
