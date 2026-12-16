//! The software keyboard a headless phone shows.

use nsh_core::Points;

/// Height of the software keyboard while an editable field is focused,
/// when `open` does not set one.
pub(crate) const DEFAULT_KEYBOARD: Points = Points(336.0);

/// The height `open`'s `keyboard_height` asks for, or the phone default.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct SoftwareKeyboard {
    height: Option<Points>,
    /// True once the test sets `keyboardHeight` explicitly (at `open` or via
    /// `setKeyboardHeight`), so focus changes leave that height alone.
    manual: bool,
    /// The height last published to the environment. A step that sets the
    /// environment's keyboard itself (`setEnvironment`) keeps its height
    /// until the focus changes what the software keyboard shows.
    pub(crate) published: Option<Points>,
}

impl SoftwareKeyboard {
    /// Seeds from `EngineConfig.environment.keyboard_height`. When a test
    /// opens with an explicit keyboard height, manual control stays active so
    /// focus changes do not overwrite it.
    pub(crate) fn initial(keyboard_height: Points) -> Self {
        if keyboard_height > Points::ZERO {
            Self {
                height: Some(keyboard_height),
                manual: true,
                published: Some(keyboard_height),
            }
        } else {
            Self::default()
        }
    }

    pub(crate) fn set_manual(&mut self) {
        self.manual = true;
    }

    pub(crate) fn is_manual(self) -> bool {
        self.manual
    }

    #[cfg(any(test, feature = "js"))]
    pub(crate) fn set(&mut self, height: Points) {
        self.height = Some(height);
        self.manual = false;
    }

    /// `phone` is `platform: "ios"` or `"android"`. A desktop stays at 0.
    /// A control that is focused and is not an editable field stays at 0.
    pub(crate) fn height(self, phone: bool, editable_focused: bool) -> Points {
        if phone && editable_focused {
            self.height.unwrap_or(DEFAULT_KEYBOARD)
        } else {
            Points::ZERO
        }
    }
}
