//! SigmaOS-greeter — login greeter session CLI.
//!
//! Commands (state at $XDG_DATA_HOME/sigmaos/greeter.toml):
//!   users list | users add <name> "<real name>" [--session wayland|sway|x11]
//!   users select <name> | users remove <name>
//!   session [wayland|sway|x11]        a11y [--contrast] [--large-font] [--screen-reader] [--kbd]
//!   auth <password>                   status

use sigmaos_greeter::{GreeterSession, SessionType, UserEntry};
use std::path::PathBuf;
use std::process::ExitCode;

fn state_path() -> PathBuf {
    std::env::var("XDG_DATA_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|_| {
            PathBuf::from(std::env::var("HOME").unwrap_or_default()).join(".local/share")
        })
        .join("sigmaos/greeter.toml")
}

fn load(path: &PathBuf) -> GreeterSession {
    std::fs::read_to_string(path)
        .ok()
        .and_then(|_| GreeterSession::load_from(path).ok())
        .unwrap_or_default()
}

fn session_from(s: &str) -> SessionType {
    match s {
        "sway" => SessionType::WaylandSway,
        "x11" => SessionType::X11Generic,
        _ => SessionType::WaylandHyprland,
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut path = state_path();
    let mut rest = Vec::new();
    let mut i = 0;
    while i < args.len() {
        if args[i] == "--file" && i + 1 < args.len() {
            path = PathBuf::from(&args[i + 1]);
            i += 2;
        } else {
            rest.push(args[i].clone());
            i += 1;
        }
    }
    if rest.is_empty() {
        eprintln!("usage: greeter [--file PATH] users|session|a11y|auth|status ...");
        return ExitCode::from(2);
    }
    let fail = |e: String| {
        eprintln!("error: {e}");
        ExitCode::FAILURE
    };
    let mut g = load(&path);
    let persist = |s: &GreeterSession| -> Result<(), String> {
        if let Some(p) = path.parent() {
            std::fs::create_dir_all(p).map_err(|e| e.to_string())?;
        }
        s.save_to(&path).map_err(|e| e.to_string())
    };
    let code = match rest[0].as_str() {
        "users" => match rest.get(1).map(String::as_str) {
            Some("add") => {
                let (Some(name), Some(real)) = (rest.get(2), rest.get(3)) else {
                    return ExitCode::from(2);
                };
                let mut u = UserEntry::new(name, real);
                if let Some(pos) = rest.iter().position(|a| a == "--session") {
                    if let Some(v) = rest.get(pos + 1) {
                        u.preferred_session = session_from(v);
                    }
                }
                g.register_user(u);
                match persist(&g) {
                    Ok(()) => {
                        println!("added user {name}");
                        ExitCode::SUCCESS
                    }
                    Err(e) => fail(e),
                }
            }
            Some("list") | None => {
                for u in g.users() {
                    println!(
                        "{:<16} {:<24} {:?} avatar={}",
                        u.username,
                        u.real_name,
                        u.preferred_session,
                        u.avatar_path.as_deref().unwrap_or("-")
                    );
                }
                println!("-- {} user(s)", g.user_count());
                ExitCode::SUCCESS
            }
            Some("select") => {
                let Some(name) = rest.get(2) else {
                    return ExitCode::from(2);
                };
                match g.select_user(name) {
                    Ok(()) => match persist(&g) {
                        Ok(()) => {
                            println!("selected {name}");
                            ExitCode::SUCCESS
                        }
                        Err(e) => fail(e),
                    },
                    Err(e) => fail(e.to_string()),
                }
            }
            Some("remove") => {
                let Some(name) = rest.get(2) else {
                    return ExitCode::from(2);
                };
                if g.remove_user(name) {
                    match persist(&g) {
                        Ok(()) => {
                            println!("removed {name}");
                            ExitCode::SUCCESS
                        }
                        Err(e) => fail(e),
                    }
                } else {
                    fail(format!("user '{name}' not found"))
                }
            }
            _ => ExitCode::from(2),
        },
        "session" => {
            // session type is stored per-user (users add --session); active type is read-only here
            println!("active session type: {:?}", g.active_session());
            ExitCode::SUCCESS
        }
        "a11y" => {
            let mut a = g.a11y;
            for f in &rest[1..] {
                match f.as_str() {
                    "--contrast" => a.high_contrast = true,
                    "--large-font" => a.large_font = true,
                    "--screen-reader" => a.screen_reader = true,
                    "--kbd" => a.onscreen_keyboard = true,
                    _ => {}
                }
            }
            g.a11y = a;
            match persist(&g) {
                Ok(()) => {
                    println!(
                        "a11y: contrast={} large_font={} screen_reader={} kbd={}",
                        a.high_contrast, a.large_font, a.screen_reader, a.onscreen_keyboard
                    );
                    ExitCode::SUCCESS
                }
                Err(e) => fail(e),
            }
        }
        "auth" => {
            let Some(pw) = rest.get(1) else {
                return ExitCode::from(2);
            };
            match g.authenticate(pw) {
                Ok(state) => {
                    let _ = persist(&g);
                    println!("auth state: {state:?}");
                    ExitCode::SUCCESS
                }
                Err(e) => fail(e.to_string()),
            }
        }
        "status" => {
            println!(
                "users={} state={:?} selected={:?} session={:?}",
                g.user_count(),
                g.state(),
                g.selected_user().map(|u| &u.username),
                g.active_session()
            );
            ExitCode::SUCCESS
        }
        _ => {
            eprintln!("unknown command: {}", rest[0]);
            ExitCode::from(2)
        }
    };
    code
}
