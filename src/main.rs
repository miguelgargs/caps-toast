use iced::{
    Settings,
    widget::{Column, button, column, container, text},
    window,
};
use std::process::Command;
use regex::Regex;
use evdev::{Device, LedCode, EventSummary};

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

    fn view(&self) -> Column<Message> {
        // we are cloning this (prob a bad idea)
        let counter: text::Text = text(self.value.clone());
        let bordered_box: container::Container<'_, Message, _> = container(counter)
            .padding(10)
            .center(800)
            .style(container::rounded_box)
            .into();
        let interface = column![bordered_box];

        interface // returns interface
    }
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
            return CapsLockStatus {value: String::from("UNKNOWN")};
        }
    };
    let mask = u32::from_str_radix(&mask_text, 16).unwrap();

    match mask {
        0x02 => CapsLockStatus { value: String::from("DISABLED") },
        0x03 => CapsLockStatus { value: String::from("ENABLED") },
        _ => CapsLockStatus { value: String::from("UNKNOWN")},
    }
}

pub fn main() -> iced::Result {
    // read the status of CapsLock from the system
    // let status = get_capslock_status();
    // println!("{}", status.value);

    let mut device = Device::open("/dev/input/by-id/usb-Gaming_KB_Gaming_KB-event-kbd").unwrap();
    loop {
        for event in device.fetch_events().unwrap() {
            match event.destructure() {
                EventSummary::Led(ev, LedCode::LED_CAPSL, 1) => {println!("{}", "CAPSLOCK ENABLED");},
                EventSummary::Led(ev, LedCode::LED_CAPSL, 0) => {println!("{}", "CAPSLOCK DISABLED");},
                _ => {},
            }
        }
    }


    iced::application(
        CapsLockStatus::default,
        CapsLockStatus::update,
        CapsLockStatus::view,
    )
    .window(iced::window::Settings {
        size: iced::Size::new(350.0, 50.0),
        resizable: false,
        decorations: true,
        ..Default::default()
    })
    .run()
    // iced::run(CapsLockStatus::update, CapsLockStatus::view)
}
