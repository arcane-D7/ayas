use super::*;

#[test]
fn defaults_flags_and_configuration_are_available_through_trait_object() {
    let mock = MockPlatform::default();
    let platform: &dyn Platform = &mock;
    assert_eq!(platform.capabilities(), Capabilities::default());
    let flags = Capabilities {
        pointer: true,
        touch: true,
        hover: true,
        virtual_keyboard: true,
        ime: true,
        a11y: true,
        back_gesture: true,
        notifications: true,
    };
    mock.set_capabilities(flags);
    mock.set_safe_area(SafeArea {
        top: 1.0,
        right: 2.0,
        bottom: 3.0,
        left: 4.0,
    });
    mock.set_theme(ThemeMode::Dark);
    assert_eq!(platform.capabilities(), flags);
    assert_eq!(platform.theme(), ThemeMode::Dark);
    assert_eq!(platform.safe_area().left, 4.0);
}

#[test]
fn clipboard_round_trips_and_unsupported_operations_report_errors() {
    let mock = MockPlatform::default();
    assert_eq!(mock.clipboard_set("note"), Ok(()));
    assert_eq!(mock.clipboard_get(), Ok("note".to_owned()));
    mock.set_unsupported("clipboard_get", true);
    assert!(matches!(
        mock.clipboard_get(),
        Err(PlatformError::Unsupported(_))
    ));
}

#[test]
fn records_notifications_and_urls() {
    let mock = MockPlatform::default();
    assert_eq!(mock.notify("Title", "Body"), Ok(()));
    assert_eq!(mock.open_url("https://example.test"), Ok(()));
    assert_eq!(
        mock.calls(),
        vec![
            MockCall::Notify {
                title: "Title".into(),
                body: "Body".into()
            },
            MockCall::OpenUrl("https://example.test".into())
        ]
    );
    mock.set_unsupported("notify", true);
    assert!(matches!(
        mock.notify("x", "y"),
        Err(PlatformError::Unsupported(_))
    ));
}

#[test]
fn raw_handle_can_be_downcast() {
    let mock = MockPlatform::with_raw_handle(73_u32);
    assert_eq!(
        mock.raw_handle()
            .and_then(|value| value.downcast_ref::<u32>()),
        Some(&73)
    );
}
