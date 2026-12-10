use evdev::{Device, EventSummary, LedCode, enumerate};
use iced::futures::{SinkExt, Stream};
use iced::{
    widget::{Column, button, column, container, text},
    window,
};
use iced_layershell::application;
use iced_layershell::to_layer_message;
use iced_layershell::reexport::Anchor;

use iced::{Subscription, stream};
use iced_layershell::settings::LayerShellSettings;
use regex::Regex;
use std::process::Command;
use iced_layershell::Settings;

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

    fn view(&self) -> Column<'_, Message> {
        // we are cloning this (prob a bad idea)
        let text_label = text(self.value.as_str());
        let bordered_box: container::Container<'_, Message, _> = container(text_label)
            .padding(10)
            .center(400)
            .style(container::transparent)
            .into();
        let interface = column![bordered_box];

        interface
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

pub fn get_capslock_status() -> CapsLockStatus {
    let output = Command::new("sh")
        .args(["-c", "xset q | grep 'LED mask'"])
        .output()
        .expect("failed to run sh");
    let stdout = String::from_utf8_lossy(&output.stdout);
    let trimmed = stdout.trim();

    println!("{}", trimmed);
    // now we need to parse the value from the string
    let re = Regex::new(r"LED mask:\s+([0-9a-fA-F]+)").unwrap();
    let mask_text = match re.captures(trimmed) {
        Some(caps) => caps[1].to_string(),
        None => {
            println!("No match!");
            return CapsLockStatus {
                value: String::from("UNKNOWN"),
            };
        }
    };
    let mask = u32::from_str_radix(&mask_text, 16).unwrap();

    match mask {
        0x02 => CapsLockStatus {
            value: String::from("DISABLED"),
        },
        0x03 => CapsLockStatus {
            value: String::from("ENABLED"),
        },
        _ => CapsLockStatus {
            value: String::from("UNKNOWN"),
        },
    }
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
            size: Some((0, 100)),
            exclusive_zone: 0,
            anchor: Anchor::Bottom | Anchor::Left | Anchor::Right,
            ..Default::default()
        },
        ..Default::default()
    })
    .style(CapsLockStatus::style)
    .run()
}
