use std::time::Duration;
use archipelago_rs::{Connection, ConnectionOptions, ConnectionStateType, DeathLinkOptions, Event as ApEvent, ItemHandling};
use iced::alignment::Horizontal::Center;
use iced::{event, keyboard, time, Event, Size, Subscription, Task};
use iced::keyboard::key;

fn main() -> iced::Result {
    let app = iced::application(APConnection::default, APConnection::update, APConnection::view)
        .subscription(APConnection::subscription)
        .centered()
        .window_size(Size::new(300f32, 300f32))
        .title("AP Reaper");
    app.run()
}


#[derive(Default)]
struct APConnection {
    ap_host: String,
    ap_slot: String,
    ap_pass: String,
    connection: Option<Connection>
}
impl APConnection {
    fn connect(&mut self) {
        println!("Connecting...");
        self.connection = Some(
            Connection::new(
                &self.ap_host,
                &self.ap_slot,
                None::<String>,
                ConnectionOptions::new()
                    .password(&self.ap_pass)
                    .tags(vec!["Tracker", "DeathLink", "Reaper"])
                    .receive_items(ItemHandling::None)
            )
        )
    }

    fn disconnect(&mut self) {
        match self.connection {
            Some(_) => {println!("Disconnecting...")}
            None => {println!("Not Connected")}
        }
        self.connection = None;
    }
}

#[derive(Debug, Clone)]
pub enum Message {
    Death,
    ToggleConnect,
    APPropertyChanged(String, APConnectionProperty),
    Tick,
    Event(Event)
}

#[derive(Debug, Clone, Copy)]
pub enum APConnectionProperty {
    Host, Slot, Pass
}

use iced::widget::{button, column, operation, text, text_input, Column};
use crate::Message::APPropertyChanged;

impl APConnection {
    pub fn update_ap(connection: Option<&mut Connection>) {
        if let Some(connection) = connection {
            for event in connection.update() {
                match event {
                    ApEvent::Connected => {
                        println!("Connected")
                    }
                    ApEvent::Error(err) => {
                        eprintln!("Error {}", err)
                    }
                    _ => {}
                }
            }
        }
    }

    fn subscription(_state: &APConnection) -> Subscription<Message> {
        Subscription::batch(vec![
            time::every(Duration::from_millis(50))
            .map(|_| Message::Tick),
            event::listen().map(Message::Event)
        ])
    }

    pub fn view(&'_ self) -> Column<'_, Message> {
        let ap_host_input = text_input("archipelago.gg:38281", &self.ap_host)
            .on_input(|str| APPropertyChanged(str, APConnectionProperty::Host));
        let ap_slot_input = text_input("Player1", &self.ap_slot)
            .on_input(|str| APPropertyChanged(str, APConnectionProperty::Slot));
        let ap_pass_input = text_input("password", &self.ap_pass)
            .on_input(|str| APPropertyChanged(str, APConnectionProperty::Pass));
        // We use a column: a simple vertical layout
        column![
            text("AP Host"),
            ap_host_input,
            text("AP Slot"),
            ap_slot_input,
            text("AP Pass"),
            ap_pass_input,

            button(
                match self.connection.as_ref() {
                    None => "Connect",
                    Some(conn) => {
                        match conn.state_type() {
                            ConnectionStateType::Connected => "Disconnect",
                            ConnectionStateType::Disconnected => "Connect",
                            ConnectionStateType::Connecting => "Connecting..."
                        }
                    }
                }
            ).on_press(Message::ToggleConnect),

            button("Collect Souls").on_press(Message::Death),
        ].padding(20).align_x(Center).spacing(5)
    }
    fn update(state: &mut APConnection, message: Message) -> Task<Message>{
        match message {
            Message::Tick => {
                APConnection::update_ap(state.connection.as_mut());
                Task::none()
            }
            Message::Event(event) => {
                match event {
                    Event::Keyboard(keyboard::Event::KeyPressed {
                                        key: keyboard::Key::Named(key::Named::Tab),
                                        modifiers,
                                        ..
                                    }) => {
                        if modifiers.shift() {
                            operation::focus_previous()
                        } else {
                            operation::focus_next()
                        }
                    }
                    _ => Task::none()
                }
            }
            Message::Death => {
                if let Some(conn) = state.connection.as_mut() && let Some(client) = conn.client_mut() {
                    match client.death_link(DeathLinkOptions::new().cause(format!("{} was caught by the reaper!", state.ap_slot))) {
                        Ok(()) => (),
                        Err(err) => {eprintln!("Error sending DeathLink: {}", err)}
                    }
                }
                Task::none()
            }
            Message::ToggleConnect => {
                match state.connection {
                    None => {
                        state.connect()
                    }
                    Some(_) => {
                        state.disconnect()
                    }
                }
                Task::none()
            }
            APPropertyChanged(input, property) => {
                if state.connection.is_none() {
                    match property {
                        APConnectionProperty::Host => {state.ap_host = input}
                        APConnectionProperty::Slot => {state.ap_slot = input}
                        APConnectionProperty::Pass => {state.ap_pass = input}
                    }
                }
                Task::none()
            }
        }
    }

}