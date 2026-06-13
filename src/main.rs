use iced::{widget::text, Element};

enum Message {}
#[derive(Default)]
struct App {}
fn update(app: &mut App, message: Message) {
    match message {
        //_ => todo!(),
    }
}
fn view(app: &App) -> Element<Message> {
    text("hello world").into()
}
fn main() -> iced::Result {
    println!("Hello, world!");
    iced::application(App::default, update, view).run()
}
