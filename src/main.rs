use iced::widget::{Column, button, column, text};

#[derive(Default)]
struct Counter {
    value: i64,
}

#[derive(Debug, Clone, Copy)]
enum Message {
    Increment,
    Decrement,
}

impl Counter {
    fn update(&mut self, message: Message) {
        match message {
            Message::Increment => {
                self.value += 1;
            }
            Message::Decrement => {
                self.value -= 1;
            }
        }
    }

    fn view(&self) -> Column<Message> {
        let increment: button::Button<'_, Message, _, _> = button("+").on_press(Message::Increment);
        let decrement: button::Button<'_, Message, _, _> = button("-").on_press(Message::Decrement);
        let counter: text::Text = text(self.value);
        let interface = column![increment, counter, decrement];

        interface // returns interface
    }
}

#[test]
fn it_counts_properly() {
    // let mut counter = Counter { value: 0 };
    let mut counter = Counter::default();

    counter.update(Message::Increment);
    counter.update(Message::Increment);
    counter.update(Message::Decrement);

    assert_eq!(counter.value, 1);
}

pub fn main() -> iced::Result {
    iced::run(Counter::update, Counter::view)
}