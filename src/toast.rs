use std::time::{Duration, Instant};

const VISIBLE_DURATION: Duration = Duration::from_secs(1);
const FADE_DURATION: Duration = Duration::from_millis(500);

#[derive(Default)]
pub(crate) enum Animation {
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

impl Animation {
    pub(crate) fn show(&mut self, now: Instant) -> Instant {
        let deadline = now + VISIBLE_DURATION;
        *self = Self::Visible { deadline };
        deadline
    }

    pub(crate) fn start_fade(&mut self, deadline: Instant, now: Instant) {
        // A newer Caps Lock event may have replaced this deadline.
        if matches!(self, Self::Visible { deadline: current } if *current == deadline) {
            *self = Self::FadingOut {
                started_at: now,
                opacity: 1.0,
            };
        }
    }

    pub(crate) fn tick(&mut self, now: Instant) {
        if let Self::FadingOut {
            started_at,
            opacity,
        } = self
        {
            let elapsed = now.saturating_duration_since(*started_at);
            if elapsed >= FADE_DURATION {
                *self = Self::Hidden;
            } else {
                *opacity = 1.0 - elapsed.as_secs_f32() / FADE_DURATION.as_secs_f32();
            }
        }
    }

    pub(crate) fn is_fading(&self) -> bool {
        matches!(self, Self::FadingOut { .. })
    }

    pub(crate) fn opacity(&self) -> f32 {
        match self {
            Self::Hidden => 0.0,
            Self::Visible { .. } => 1.0,
            Self::FadingOut { opacity, .. } => *opacity,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn toast_starts_hidden_and_fades_after_the_visible_period() {
        let mut animation = Animation::default();
        let now = Instant::now();
        assert_eq!(animation.opacity(), 0.0);

        let deadline = animation.show(now);
        assert_eq!(deadline, now + VISIBLE_DURATION);
        assert_eq!(animation.opacity(), 1.0);
        assert!(!animation.is_fading());

        animation.start_fade(deadline, deadline);
        assert!(animation.is_fading());
        animation.tick(deadline + FADE_DURATION / 2);
        assert_eq!(animation.opacity(), 0.5);

        animation.tick(deadline + FADE_DURATION);
        assert_eq!(animation.opacity(), 0.0);
        assert!(!animation.is_fading());
    }

    #[test]
    fn showing_again_ignores_a_stale_deadline() {
        let mut animation = Animation::default();
        let now = Instant::now();
        let first = animation.show(now);
        let second = animation.show(now + VISIBLE_DURATION / 2);

        animation.start_fade(first, first);
        assert!(!animation.is_fading());
        assert_eq!(animation.opacity(), 1.0);

        animation.start_fade(second, second);
        assert!(animation.is_fading());
    }

    #[test]
    fn showing_while_fading_restores_full_opacity() {
        let mut animation = Animation::default();
        let deadline = animation.show(Instant::now());
        animation.start_fade(deadline, deadline);
        let midpoint = deadline + FADE_DURATION / 2;
        animation.tick(midpoint);

        animation.show(midpoint);
        animation.tick(deadline + FADE_DURATION);
        assert_eq!(animation.opacity(), 1.0);
        assert!(!animation.is_fading());
    }
}
