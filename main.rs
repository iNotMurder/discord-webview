#![windows_subsystem = "windows"]

use std::{error::Error, path::PathBuf};
use tao::{
    dpi::LogicalSize,
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoopBuilder},
    window::{Icon, WindowBuilder},
};
use tray_icon::{
    MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent,
    menu::{Menu, MenuEvent, MenuItem},
};
use url::Url;
use wry::{NewWindowResponse, WebContext, WebViewBuilder};

enum Action {
    Show,
    Quit,
}

fn discord_page(url: &Url) -> bool {
    url.scheme() == "https" && matches!(url.host_str(), Some("discord.com" | "www.discord.com"))
}

fn open_link(url: &Url) {
    if matches!(url.scheme(), "https" | "http") {
        let _ = webbrowser::open(url.as_str());
    }
}

fn run() -> Result<(), Box<dyn Error>> {
    let events = EventLoopBuilder::<Action>::with_user_event().build();
    let pixels = include_bytes!("../assets/icon.rgba");
    let window = WindowBuilder::new()
        .with_title("Discord WebView")
        .with_inner_size(LogicalSize::new(1200, 800))
        .with_window_icon(Some(Icon::from_rgba(pixels.to_vec(), 32, 32)?))
        .build(&events)?;
    let local = std::env::var_os("LOCALAPPDATA").ok_or("LOCALAPPDATA is missing")?;
    let profile = PathBuf::from(local).join("DiscordWebView").join("Profile");
    std::fs::create_dir_all(&profile)?;
    let mut context = WebContext::new(Some(profile));
    let view = WebViewBuilder::new_with_web_context(&mut context)
        .with_url("https://discord.com/app")
        .with_navigation_handler(|location| {
            let Ok(url) = Url::parse(&location) else {
                return false;
            };
            if discord_page(&url) {
                return true;
            }
            open_link(&url);
            false
        })
        .with_new_window_req_handler(|location, _| {
            if let Ok(url) = Url::parse(&location) {
                open_link(&url);
            }
            NewWindowResponse::Deny
        })
        .build(&window)?;

    let menu = Menu::new();
    let show = MenuItem::new("Открыть Discord", true, None);
    let quit = MenuItem::new("Выйти", true, None);
    menu.append_items(&[&show, &quit])?;
    let show_id = show.id().clone();
    let quit_id = quit.id().clone();
    let proxy = events.create_proxy();
    MenuEvent::set_event_handler(Some(move |event: MenuEvent| {
        if event.id == show_id {
            let _ = proxy.send_event(Action::Show);
        }
        if event.id == quit_id {
            let _ = proxy.send_event(Action::Quit);
        }
    }));
    let proxy = events.create_proxy();
    TrayIconEvent::set_event_handler(Some(move |event| {
        if matches!(
            event,
            TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            }
        ) {
            let _ = proxy.send_event(Action::Show);
        }
    }));
    let tray = TrayIconBuilder::new()
        .with_icon(tray_icon::Icon::from_rgba(pixels.to_vec(), 32, 32)?)
        .with_tooltip("Discord WebView")
        .with_menu(Box::new(menu))
        .with_menu_on_left_click(false)
        .build()?;

    events.run(move |event, _, flow| {
        let _keep_alive = (&tray, &view, &context);
        *flow = ControlFlow::Wait;
        match event {
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => window.set_visible(false),
            Event::UserEvent(Action::Show) => {
                window.set_visible(true);
                window.set_minimized(false);
                window.set_focus();
                let _ = view.focus();
            }
            Event::UserEvent(Action::Quit) => *flow = ControlFlow::Exit,
            _ => {}
        }
    });
}

fn main() {
    if let Err(error) = run() {
        let message: Vec<u16> = format!("Ошибка запуска Discord WebView\n{error}\0")
            .encode_utf16()
            .collect();
        let title: Vec<u16> = "Discord WebView\0".encode_utf16().collect();
        // SAFETY: Both strings are NUL-terminated and live until the dialog returns.
        unsafe {
            windows_sys::Win32::UI::WindowsAndMessaging::MessageBoxW(
                std::ptr::null_mut(),
                message.as_ptr(),
                title.as_ptr(),
                0x10,
            )
        };
    }
}
