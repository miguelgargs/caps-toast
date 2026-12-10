use evdev::{Device, EventSummary, LedCode};
use iced::futures::{SinkExt, Stream};
use iced::time::{self, Duration, Instant};
use iced::widget::{container, text};
use iced_layershell::application;
use iced_layershell::reexport::{Anchor, Layer};
use iced_layershell::to_layer_message;

use iced::{Animation, Border, Color, Element, Length, Subscription, Task, stream};
use iced_layershell::Settings;
use iced_layershell::settings::LayerShellSettings;

const VISIBLE_DURATION: Duration = Duration::from_secs(1);
const FADE_DURATION: Duration = Duration::from_millis(500);
const FRAME_INTERVAL: Duration = Duration::from_millis(16);

#[derive(Debug, Clone, Copy, Default)]
enum AnimationState {
    #[default]
    Hidden,
    Visible {
        deadline: Instant,
    },
    FadingOut {
        started_at: Instant,
        opacity: f32,
    },
}

struct CapsLockStatus {
    value: String,
    animation: AnimationState,
}

#[to_layer_message]
#[derive(Debug, Clone)]
enum Message {
    Enable,
    Disable,
    Animation(AnimationMessage),
}

#[to_layer_message]
#[derive(Debug, Clone)]
enum AnimationMessage {
    ShowToast,
    StartFade(Instant),
    Tick,
}

impl CapsLockStatus {
    fn default() -> Self {
        Self {
            value: String::from("DISABLED"),
            animation: AnimationState::Hidden,
        }
    }

    fn opacity(&self) -> f32 {
        match self.animation {
            AnimationState::Hidden => 0.0,
            AnimationState::Visible { .. } => 1.0,
            AnimationState::FadingOut { opacity, .. } => opacity,
        }
    }

fn update(&mut self, message: Message) -> Task<Message> {
    match message {
        Message::Enable => {
            self.value = String::from("ENABLED");

            return self
                .update_animation(AnimationMessage::ShowToast)
                .map(Message::Animation);
        }

        Message::Disable => {
            self.value = String::from("DISABLED");

            return self
                .update_animation(AnimationMessage::ShowToast)
                .map(Message::Animation);
        }

        Message::Animation(message) => {
            return self
                .update_animation(message)
                .map(Message::Animation);
        }

        _ => {}
    }

    Task::none()
}

    fn update_animation(&mut self, message: AnimationMessage) -> Task<AnimationMessage> {
        match message {
            AnimationMessage::ShowToast => {
                let deadline = Instant::now() + VISIBLE_DURATION;

                self.animation = AnimationState::Visible { deadline };

                return Task::perform(
                    async move {
                        tokio::time::sleep_until(deadline.into()).await;
                        deadline
                    },
                    AnimationMessage::StartFade,
                );
            }

            AnimationMessage::StartFade(deadline) => {
                if let AnimationState::Visible {
                    deadline: current_deadline,
                } = self.animation
                {
                    if deadline == current_deadline {
                        self.animation = AnimationState::FadingOut {
                            started_at: Instant::now(),
                            opacity: 1.0,
                        };
                    }
                }
            }

            AnimationMessage::Tick => {
                if let AnimationState::FadingOut {
                    started_at,
                    ref mut opacity,
                } = self.animation
                {
                    let progress = started_at.elapsed().as_secs_f32() / FADE_DURATION.as_secs_f32();

                    *opacity = (1.0 - progress).clamp(0.0, 1.0);

                    if progress >= 1.0 {
                        self.animation = AnimationState::Hidden;
                    }
                }
            }

            _ => {}
        }

        Task::none()
    }

    fn animation_subscription(&self) -> Subscription<AnimationMessage> {
        match self.animation {
            AnimationState::FadingOut { .. } => {
                time::every(FRAME_INTERVAL).map(|_| AnimationMessage::Tick)
            }

            _ => Subscription::none(),
        }
    }

    fn subscription(&self) -> Subscription<Message> {
        Subscription::batch([
            Subscription::run(get_keyboard_events),
            self.animation_subscription().map(Message::Animation),
        ])
    }

    fn view(&self) -> Element<'_, Message> {
        let color = Color {
            a: self.opacity(),
            ..Color::WHITE
        };
        container(
            container(text(&self.value).size(24).color(color))
                .padding([6, 12])
                .style(move |_theme| container::Style {
                    border: Border {
                        width: 2.0,
                        radius: 8.0.into(),
                        color: color,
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
            events_transparent: true,
            ..Default::default()
        },
        ..Default::default()
    })
    .style(CapsLockStatus::style)
    .run()
}
