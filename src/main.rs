use evdev::{Device, EventSummary, LedCode};
use iced::futures::{SinkExt, Stream};
use iced::widget::{container, text};
use iced_layershell::application;
use iced_layershell::reexport::{Anchor, Layer};
use iced_layershell::to_layer_message;

use iced::{Border, Color, Element, Length, Subscription, stream};
use iced_layershell::Settings;
use iced_layershell::settings::LayerShellSettings;
use regex::Regex;
use std::process::Command;

struct CapsLockStatus {
    value: String,
}

#[to_layer_message]
#[derive(Debug, Clone)]
enum Message {
    Enable,
    Disable,
}

impl CapsLockStatus {
    fn default() -> Self {
        Self {
            value: String::from("DISABLED"),
        }
    }
    fn update(&mut self, message: Message) {
        match message {
            Message::Enable => {
                self.value = String::from("ENABLED");
            }
            Message::Disable => {
                self.value = String::from("DISABLED");
            }
            _ => {}
        }
    }

    fn subscription(&self) -> Subscription<Message> {
        Subscription::run(get_keyboard_events)
    }

    fn view(&self) -> Element<'_, Message> {
        container(
            container(text(&self.value).size(24))
                .padding([6, 12])
                .style(|_theme| container::Style {
                    border: Border {
                        width: 2.0,
                        radius: 8.0.into(),
                        color: Color::WHITE,
                    },
                    ..Default::default()
                }),
        )
        .center(Length::Fill)
        .style(container::transparent)
        .into()
    }

    fn style(&self, theme: &iced::Theme) -> iced::theme::Style {
        iced::theme::Style {
            background_color: iced::Color::TRANSPARENT,
            text_color: theme.palette().text,
        }
    }
}

fn get_keyboard_events() -> impl Stream<Item = Message> {
    // first determine which one is the keyboard and use it inside the stream
    let mut devices_list = evdev::enumerate().peekable(); // we make the iterator peekable
    if devices_list.peek().is_none() {
        println!("No devices found. Did you run setup.sh?");
    }
    println!("obtained list of devices!");
    // how to check if iterator is empty?
    for (path, device) in &mut devices_list {
        // this call moves the iterator and takes ownership of it
        let name = device.name().unwrap();
        println!("{}\t{name}", path.display());
    }
    println!("printed list of devices");

    // we are using a closure here (anonymous function): |(_, dasdf)| etc
    let keyboard_name = match evdev::enumerate().find(|(_, device)| {
        device.name().unwrap_or("").to_lowercase().contains("kb") // this should be keyboard, Keyboard, KB, whatever
    }) {
        Some((path, _)) => path,
        None => panic!("No keyboard found, aborting!"),
    };

    println!("/dev/input path: {}", keyboard_name.display());

    stream::channel(32, async |mut output| {
        let device = Device::open(keyboard_name).unwrap();
        println!("We successfully read events");

        let mut events = device.into_event_stream().unwrap();

        loop {
            let event = events.next_event().await.unwrap();
            let message = match event.destructure() {
                EventSummary::Led(_, LedCode::LED_CAPSL, 1) => Message::Enable,
                EventSummary::Led(_, LedCode::LED_CAPSL, 0) => Message::Disable,
                _ => continue,
            };
            if output.send(message).await.is_err() {
                break;
            }
        }
    })
}

pub fn main() -> iced_layershell::Result {
    application(
        CapsLockStatus::default,
        "caps-lock-status",
        CapsLockStatus::update,
        CapsLockStatus::view,
    )
    .subscription(CapsLockStatus::subscription)
    .settings(Settings {
        layer_settings: LayerShellSettings {
            anchor: Anchor::Top,
            layer: Layer::Overlay,
            size: Some((250, 60)),
            margin: (20, 0, 0, 0),
            exclusive_zone: 0,
            ..Default::default()
        },
        ..Default::default()
    })
    .style(CapsLockStatus::style)
    .run()
}
