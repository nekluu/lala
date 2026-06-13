use iced::{
    Element, Task,
    widget::{button, column, image, scrollable, text, text_input},
};
use youtube_dl::Playlist;

use crate::downloader::{download_video, fetch_playlist};
mod downloader;
#[derive(Clone)]
enum Message {
    Input(String),
    FetchPlaylist,
    PlaylistStatus(Result<Playlist, String>),
    StartDownload(String),
    DownloadStatus(String)
}
#[derive(Default)]
struct App {
    query: String,
    playlist: Playlist,
    status: String,
}
fn update(app: &mut App, message: Message) -> Task<Message> {
    match message {
        Message::Input(input) => {
            app.query = input.clone();
            Task::none()
        }
        Message::FetchPlaylist => {
            let query = app.query.clone();
            Task::perform(
                async move { fetch_playlist(&query).await.map_err(|e| e.to_string()) },
                Message::PlaylistStatus,
            )
        }
        Message::PlaylistStatus(status) => {
            match status {
                Ok(playlist) => app.playlist = playlist,
                Err(e) => app.status = e.to_string(),
            }
            Task::none()
        }
        Message::StartDownload(id) => {
            let url = format!("https://www.youtube.com/watch?v={id}");
            Task::perform(download_video(url),Message::DownloadStatus)
        }
        Message::DownloadStatus(status) => {
            app.status = status;
            Task::none()
        }
    }
}
fn view(app: &'_ App) -> Element<'_, Message> {
    let mut content = column![
        text("Search something from youtube."),
        text_input("Search", &app.query).on_input(Message::Input),
        button("Search").on_press(Message::FetchPlaylist),
    ];
    if let Some(ref entries) = app.playlist.entries {
        for entry in entries {
            if let Some(ref title) = entry.title {
                content = content.push(text(title));
                content = content.push(button("Download").on_press(Message::StartDownload(entry.id.clone())));
                content = content.push(image(format!("./{}.jpg",entry.id)))
            }
        }
    }
    scrollable(content).into()
}
fn main() -> iced::Result {
    println!("Hello, world!");
    iced::application(App::default, update, view).run()
}
