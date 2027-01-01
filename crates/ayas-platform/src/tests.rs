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
        wheel: true,
        multi_touch: true,
        haptics: true,
        permissions: true,
        theme_change_events: true,
        lifecycle: true,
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
    assert_eq!(mock.notify("Title", "Body"), Ok(NotifyOutcome::System));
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
fn new_platform_services_record_calls_and_report_states() {
    let mock = MockPlatform::default();
    mock.set_permission_state("camera", PermissionState::Denied);
    mock.set_notification_permission(PermissionState::Granted);
    mock.set_notify_outcome(NotifyOutcome::Toast);

    assert_eq!(mock.vibrate(24), Ok(()));
    assert_eq!(mock.has_permission("camera"), PermissionState::Denied);
    assert_eq!(
        mock.has_permission("location"),
        PermissionState::NotDetermined
    );
    assert_eq!(
        mock.request_permission("camera"),
        Ok(PermissionState::Denied)
    );
    assert_eq!(mock.notification_permission(), PermissionState::Granted);
    assert_eq!(
        mock.request_notification_permission(),
        Ok(PermissionState::Granted)
    );
    assert_eq!(mock.notify("title", "body"), Ok(NotifyOutcome::Toast));
    assert_eq!(
        mock.calls(),
        vec![
            MockCall::Vibrate(24),
            MockCall::RequestPermission("camera".into()),
            MockCall::RequestNotificationPermission,
            MockCall::Notify {
                title: "title".into(),
                body: "body".into(),
            },
        ]
    );
}

#[test]
fn unsupported_mock_services_and_platform_change_equality() {
    let mock = MockPlatform::default();
    mock.set_unsupported("vibrate", true);
    mock.set_unsupported("request_permission", true);
    mock.set_unsupported("request_notification_permission", true);
    assert!(matches!(
        mock.vibrate(1),
        Err(PlatformError::Unsupported(_))
    ));
    assert!(matches!(
        mock.request_permission("camera"),
        Err(PlatformError::Unsupported(_))
    ));
    assert!(matches!(
        mock.request_notification_permission(),
        Err(PlatformError::Unsupported(_))
    ));
    assert_eq!(
        PlatformChange::Theme(ThemeMode::Dark),
        PlatformChange::Theme(ThemeMode::Dark)
    );
    assert_eq!(
        PlatformChange::SafeArea(SafeArea::default()),
        PlatformChange::SafeArea(SafeArea::default())
    );
    assert_eq!(
        PlatformChange::ImeHeight(42.0),
        PlatformChange::ImeHeight(42.0)
    );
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
