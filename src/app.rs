use std::time::{Duration, Instant};

use iced::widget::{container, text};
use iced::{Border, Color, Element, Length, Subscription, Task, Theme, time};
use iced_layershell::reexport::{Anchor, Layer};
use iced_layershell::settings::LayerShellSettings;
use iced_layershell::{Settings, application, to_layer_message};

use crate::input::{self, CapsLock};
use crate::toast::Animation;

const FRAME_INTERVAL: Duration = Duration::from_millis(16);

#[derive(Default)]
struct App {
    caps_lock: CapsLock,
    animation: Animation,
}

#[to_layer_message]
#[derive(Debug, Clone)]
enum Message {
    CapsLockChanged(CapsLock),
    StartFade(Instant),
    Tick,
}

impl App {
    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::CapsLockChanged(caps_lock) => {
                self.caps_lock = caps_lock;
                let deadline = self.animation.show(Instant::now());

                return Task::perform(
                    async move {
                        tokio::time::sleep_until(deadline.into()).await;
                        deadline
                    },
                    Message::StartFade,
                );
            }
            Message::StartFade(deadline) => self.animation.start_fade(deadline, Instant::now()),
            Message::Tick => self.animation.tick(Instant::now()),
            _ => {} // Layer-shell messages are handled by iced_layershell.
        }

        Task::none()
    }

    fn subscription(&self) -> Subscription<Message> {
        let input = Subscription::run(input::caps_lock_events).map(Message::CapsLockChanged);

        if self.animation.is_fading() {
            Subscription::batch([input, time::every(FRAME_INTERVAL).map(|_| Message::Tick)])
        } else {
            input
        }
    }

    fn view(&self) -> Element<'_, Message> {
        let label = match self.caps_lock {
            CapsLock::Enabled => "CAPSLOCK ENABLED",
            CapsLock::Disabled => "CAPSLOCK DISABLED",
        };
        let color = Color {
            a: self.animation.opacity(),
            ..Color::WHITE
        };

        container(
            container(text(label).size(24).color(color))
                .padding([6, 12])
                .style(move |_| container::Style {
                    border: Border {
                        width: 2.0,
                        radius: 8.0.into(),
                        color,
                    },
                    ..Default::default()
                }),
        )
        .center(Length::Fill)
        .style(container::transparent)
        .into()
    }

    fn style(&self, theme: &Theme) -> iced::theme::Style {
        iced::theme::Style {
            background_color: Color::TRANSPARENT,
            text_color: theme.palette().text,
        }
    }
}

/// Runs the Caps Lock overlay until the application exits.
///
/// # Errors
///
/// Returns an error if Iced or the Wayland layer shell cannot run the application.
pub fn run() -> iced_layershell::Result {
    application(App::default, "caps-lock-status", App::update, App::view)
        .subscription(App::subscription)
        .settings(Settings {
            layer_settings: LayerShellSettings {
                anchor: Anchor::Top,
                layer: Layer::Overlay,
                size: Some((280, 60)),
                margin: (20, 0, 0, 0),
                exclusive_zone: 0,
                events_transparent: true,
                ..Default::default()
            },
            ..Default::default()
        })
        .style(App::style)
        .run()
}
