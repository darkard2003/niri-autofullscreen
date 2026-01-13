use std::process::exit;

use niri_ipc::Event;
use niri_ipc::Request;
use niri_ipc::Response;
use niri_ipc::socket::Socket;

fn main() {
    env_logger::init();

    let Ok(mut event_socket) = Socket::connect() else {
        log::error!("Failed to connect to socket");
        exit(1);
    };

    let Ok(mut cmd_socket) = Socket::connect() else {
        log::error!("Failed to connect to command socket");
        exit(1);
    };

    log::info!("Connected to command socket");

    let mut opened_windows = vec![];
    let Ok(Ok(res)) = event_socket.send(Request::EventStream) else {
        log::error!("Failed to request event stream");
        exit(1);
    };

    if !matches!(res, Response::Handled) {
        log::error!("Request for event stream was not handled");
        exit(1);
    }

    let Ok(Ok(Response::Windows(windows))) = cmd_socket.send(Request::Windows) else {
        log::error!("Failed to request windows");
        exit(1);
    };

    log::info!("Opened windows count: {}", opened_windows.len());

    for w in windows {
        opened_windows.push(w);
    }

    let mut events = event_socket.read_events();
    while let Ok(event) = events() {
        match event {
            Event::WindowOpenedOrChanged { window } => {
                log::info!("Window {} opened", window.id);
                if !opened_windows.iter().any(|w| w.id == window.id) {
                    opened_windows.push(window.clone());
                    if window.is_floating {
                        continue;
                    }

                    let Ok(Ok(Response::FocusedWindow(focused_window))) =
                        cmd_socket.send(Request::FocusedWindow)
                    else {
                        log::error!("Failed to request output");
                        exit(1);
                    };

                    if let Some(focused_window) = focused_window {
                        if focused_window.id != window.id {
                            continue;
                        }
                    } else {
                        continue;
                    }

                    let Some(current_workspace_id) = window.workspace_id else {
                        continue;
                    };
                    let workspace_window_count = opened_windows
                        .iter()
                        .filter(|w| w.workspace_id == Some(current_workspace_id) && !w.is_floating)
                        .count();
                    if workspace_window_count > 1 {
                        continue;
                    }
                    let Ok(_) =
                        cmd_socket.send(Request::Action(niri_ipc::Action::MaximizeColumn {}))
                    else {
                        log::error!("Failed to maximize column");
                        continue;
                    };
                }
            }
            Event::WindowClosed { id } => {
                log::info!("Window {} closed", id);
                opened_windows.retain(|x| x.id != id);
            }
            _ => (),
        }
    }
}
