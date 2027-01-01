use super::*;

struct StubApp {
    changes: Vec<PlatformChange>,
}

impl NativeApp for StubApp {
    fn render(&mut self) -> Node {
        Node::text("stub")
    }

    fn on_platform_change(&mut self, change: PlatformChange) {
        self.changes.push(change);
    }
}

#[test]
fn lifecycle_and_state_hooks_have_documented_defaults_and_receive_changes() {
    let mut app = StubApp {
        changes: Vec::new(),
    };
    assert_eq!(app.state_format_version(), 1);
    assert_eq!(app.on_save_state(), None);
    assert!(!app.on_restore_state(b"state"));
    app.on_pause();
    app.on_resume();
    app.on_visibility(true);
    app.on_visibility(false);

    let change = PlatformChange::Theme(ayas_platform::ThemeMode::Dark);
    app.on_platform_change(change);
    assert_eq!(app.changes, vec![change]);
}
