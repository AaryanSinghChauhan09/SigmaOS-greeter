// SPDX-License-Identifier: GPL-3.0-or-later
//! Integration tests for sigmaos-greeter (AAA pattern).

use sigmaos_greeter::{
    AccessibilityConfig, AuthState, GreeterError, GreeterSession, SessionType, UserEntry,
};
use std::path::PathBuf;

fn tmp_path(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("sigmaos-greeter-test-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    dir.join(name)
}

#[test]
fn authenticate_with_no_users_is_no_users_configured() {
    // Arrange
    let mut greeter = GreeterSession::new();

    // Act
    let err = greeter.authenticate("pw").unwrap_err();

    // Assert
    assert_eq!(err, GreeterError::NoUsersConfigured);
}

#[test]
fn failed_auth_can_be_retried() {
    // Arrange
    let mut greeter = GreeterSession::new();
    greeter.register_user(UserEntry::new("erin", "Erin"));

    // Act: empty password fails, then a non-empty one succeeds
    assert_eq!(
        greeter.authenticate(""),
        Err(GreeterError::InvalidCredential)
    );
    assert_eq!(greeter.state(), AuthState::AuthFailed);
    let retry = greeter.authenticate("secret");

    // Assert
    assert_eq!(retry, Ok(AuthState::Authenticated));
}

#[test]
fn selecting_another_user_resets_auth_state() {
    // Arrange
    let mut greeter = GreeterSession::new();
    greeter.register_user(UserEntry::new("u1", "One"));
    greeter.register_user(UserEntry::new("u2", "Two"));
    greeter.authenticate("pw").unwrap();

    // Act
    greeter.select_user("u2").unwrap();

    // Assert
    assert_eq!(greeter.state(), AuthState::Idle);
    assert_eq!(greeter.selected_user().unwrap().username, "u2");
}

#[test]
fn remove_selected_user_clears_selection() {
    // Arrange
    let mut greeter = GreeterSession::new();
    greeter.register_user(UserEntry::new("only", "Only User"));
    greeter.register_user(UserEntry::new("other", "Other"));
    greeter.select_user("other").unwrap();

    // Act
    assert!(greeter.remove_user("other"));

    // Assert: selection cleared; "other" gone; "only" remains
    assert!(greeter.selected_user().is_none());
    assert_eq!(greeter.user_count(), 1);
    assert!(greeter.select_user("other").is_err());
}

#[test]
fn remove_unknown_user_returns_false() {
    // Arrange
    let mut greeter = GreeterSession::new();

    // Act & Assert
    assert!(!greeter.remove_user("ghost"));
}

#[test]
fn preferred_session_defaults_to_wayland_hyprland() {
    // Arrange & Act
    let u = UserEntry::new("sway-user", "Sway User");

    // Assert
    assert_eq!(u.preferred_session, SessionType::WaylandHyprland);
    assert!(u.avatar_path.is_none());
}

#[test]
fn accessibility_config_defaults_all_off() {
    // Arrange & Act
    let a11y = AccessibilityConfig::default();

    // Assert
    assert!(!a11y.high_contrast);
    assert!(!a11y.large_font);
    assert!(!a11y.screen_reader);
    assert!(!a11y.onscreen_keyboard);
}

#[test]
fn save_and_load_roundtrip_preserves_users_and_a11y() {
    // Arrange
    let mut greeter = GreeterSession::new();
    let mut u = UserEntry::new("alice", "Alice A");
    u.avatar_path = Some("/home/alice.png".into());
    u.preferred_session = SessionType::WaylandSway;
    greeter.register_user(u);
    greeter.a11y.high_contrast = true;
    greeter.a11y.screen_reader = true;
    let path = tmp_path("greeter.toml");

    // Act
    greeter.save_to(&path).unwrap();
    let loaded = GreeterSession::load_from(&path).unwrap();

    // Assert
    assert_eq!(loaded.user_count(), 1);
    let lu = loaded.users().next().unwrap();
    assert_eq!(lu.username, "alice");
    assert_eq!(lu.preferred_session, SessionType::WaylandSway);
    assert_eq!(lu.avatar_path.as_deref(), Some("/home/alice.png"));
    assert!(loaded.a11y.high_contrast);
    assert!(loaded.a11y.screen_reader);
}

#[test]
fn load_from_corrupt_toml_is_io_error() {
    // Arrange
    let path = tmp_path("bad-greeter.toml");
    std::fs::write(&path, "this is = = not toml [[[").unwrap();

    // Act
    let err = GreeterSession::load_from(&path).unwrap_err();

    // Assert
    assert!(matches!(err, GreeterError::Io(_)));
}
