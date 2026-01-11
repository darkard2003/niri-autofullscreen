use niri_ipc::Event;
use niri_ipc::Request;
use niri_ipc::Response;
use niri_ipc::socket::Socket;

fn main() {
    let Ok(mut event_socket) = Socket::connect() else {
        panic!("Failed to connect to socket");
    };

    println!("Debug: Event Socket connected");

    let Ok(mut cmd_socket) = Socket::connect() else {
        panic!("Failed to connect to socket");
    };

    println!("Debug: Command Socket connected");

    let mut opened_windows = vec![];
    let Ok(Ok(res)) = event_socket.send(Request::EventStream) else {
        panic!("Falied to send event stream command")
    };

    if !matches!(res, Response::Handled) {
        panic!("Unexpected response: {:#?}", res);
    }

    let Ok(Ok(Response::Windows(windows))) = cmd_socket.send(Request::Windows) else {
        panic!("Failed to get windows");
    };

    println!("Debug: Got {} windows", windows.len());

    for w in windows {
        opened_windows.push(w.id);
    }

    let mut events = event_socket.read_events();
    while let Ok(event) = events() {
        match event {
            Event::WindowOpenedOrChanged { window } => {
                println!("Debug: Window opened");
                if !opened_windows.contains(&window.id) {
                    opened_windows.push(window.id);
                    if window.is_floating {
                        continue;
                    }
                    let Ok(_) =
                        cmd_socket.send(Request::Action(niri_ipc::Action::MaximizeColumn {}))
                    else {
                        panic!("Failed to maximise window {:?}", window)
                    };
                }
            }
            Event::WindowClosed { id } => {
                println!("Debug: Window closed");
                opened_windows.retain(|&x| x != id);
            }
            _ => (),
        }
    }
}
