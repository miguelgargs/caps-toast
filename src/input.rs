use std::io;

use evdev::{EventSummary, InputEvent, LedCode};
use iced::futures::{SinkExt, Stream, channel::mpsc};
use iced::stream;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) enum CapsLock {
    Enabled,
    #[default]
    Disabled,
}

pub(crate) fn caps_lock_events() -> impl Stream<Item = CapsLock> {
    stream::channel(32, async |output| {
        if let Err(error) = watch_keyboard(output).await {
            eprintln!("caps-toast: {error}");
        }
    })
}

async fn watch_keyboard(mut output: mpsc::Sender<CapsLock>) -> io::Result<()> {
    let (path, device) = evdev::enumerate()
        .find(|(_, device)| {
            device
                .name()
                .is_some_and(|name| name.to_ascii_lowercase().contains("kb"))
        })
        .ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::NotFound,
                "no accessible input device with 'kb' in its name; check keyboard permissions",
            )
        })?;

    let mut events = device.into_event_stream().map_err(|error| {
        io::Error::new(error.kind(), format!("opening {}: {error}", path.display()))
    })?;

    loop {
        let event = events.next_event().await.map_err(|error| {
            io::Error::new(error.kind(), format!("reading {}: {error}", path.display()))
        })?;
        if let Some(state) = caps_lock_state(event)
            && output.send(state).await.is_err()
        {
            return Ok(());
        }
    }
}

fn caps_lock_state(event: InputEvent) -> Option<CapsLock> {
    match event.destructure() {
        EventSummary::Led(_, LedCode::LED_CAPSL, 1) => Some(CapsLock::Enabled),
        EventSummary::Led(_, LedCode::LED_CAPSL, 0) => Some(CapsLock::Disabled),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use evdev::{EventType, KeyCode};

    use super::*;

    #[test]
    fn translates_caps_lock_led_changes() {
        let event = |value| InputEvent::new(EventType::LED.0, LedCode::LED_CAPSL.0, value);
        assert_eq!(caps_lock_state(event(1)), Some(CapsLock::Enabled));
        assert_eq!(caps_lock_state(event(0)), Some(CapsLock::Disabled));
        assert_eq!(caps_lock_state(event(2)), None);
    }

    #[test]
    fn ignores_key_presses_and_other_leds() {
        let key_press = InputEvent::new(EventType::KEY.0, KeyCode::KEY_CAPSLOCK.0, 1);
        let num_lock_led = InputEvent::new(EventType::LED.0, LedCode::LED_NUML.0, 1);
        assert_eq!(caps_lock_state(key_press), None);
        assert_eq!(caps_lock_state(num_lock_led), None);
    }
}
