use evdev::{Device, EventSummary, LedCode, enumerate};
use iced::futures::{SinkExt, Stream};
use iced::{
    Settings,
    widget::{Column, button, column, container, text},
    window,
};
use iced::{Subscription, stream};
use regex::Regex;
use std::process::Command;

#[derive(Default)]
struct CapsLockStatus {
    value: String,
}

#[derive(Debug, Clone, Copy)]
enum Message {
    Enable,
    Disable,
}

impl CapsLockStatus {
    fn update(&mut self, message: Message) {
        match message {
            Message::Enable => {
                self.value = String::from("ENABLED");
            }
            Message::Disable => {
                self.value = String::from("DISABLED");
            }
        }
    }

    fn subscription(&self) -> Subscription<Message> {
        Subscription::run(get_keyboard_events)
    }

    fn view(&self) -> Column<'_, Message> {
        // we are cloning this (prob a bad idea)
        let counter = text(self.value.as_str());
        let bordered_box: container::Container<'_, Message, _> = container(counter)
            .padding(10)
            .center(800)
            .style(container::rounded_box)
            .into();
        let interface = column![bordered_box];

        interface
    }
}

fn get_keyboard_events() -> impl Stream<Item = Message> {
    // first determine which one is the keyboard and use it inside the stream
    let mut devices_list = evdev::enumerate();
        println!("obtained list of devices!");
        // how to check if iterator is empty?
        if devices_list.next().is_none() {
            println!("No devices found. Are you running with 'sudo' rights?");
        }
        for (path, device) in devices_list {
            let name = device.name().unwrap();
            println!("{}\t{name}", path.display());
        }
        println!("printed list of devices");

    // we are using a closure here (anonymous function): |(_, dasdf)| etc
    let keyboard_name = match evdev::enumerate().find(|(_, device)| {
        device.name()
            .unwrap_or("")
            .to_lowercase()
            .contains("keyboard")
    }) {
        Some((path, _)) => path,
        None => panic!("No keyboard found, aborting!"),

    };

    println!("Keyboard name: {}", keyboard_name.display());

        
    stream::channel(32, async |mut output| {
        // let device = Device::open("/dev/input/by-id/usb-Gaming_KB_Gaming_KB-event-kbd").unwrap();
        let device = Device::open(keyboard_name).unwrap();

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

// pub fn main() -> iced::Result {
    // iced::application(
    //     CapsLockStatus::default,
    //     CapsLockStatus::update,
    //     CapsLockStatus::view,
    // )
    // .subscription(CapsLockStatus::subscription)
    // .window(iced::window::Settings {
    //     size: iced::Size::new(350.0, 50.0),
    //     resizable: false,
    //     decorations: true,
    //     ..Default::default()
    // })
    // .run()

// }

pub fn main() {
    println!("is this even doing something...?");
    get_keyboard_events();
}
