use tokio::{fs::File, io::AsyncWriteExt};
use youtube_dl::{Playlist, SearchOptions, YoutubeDl};

pub async fn fetch_playlist(query: &str) -> Result<Playlist, Box<dyn std::error::Error>> {
    let options = SearchOptions::youtube(query).with_count(10);
    let playlist = YoutubeDl::search_for(&options)
        .socket_timeout("5")
        .run_async()
        .await?
        .into_playlist()
        .unwrap_or_default();
    if let Some(ref entries) = playlist.entries {
        for entry in entries {
            if let Some(thumbnail_url) = &entry.thumbnail {
                download_thumbnail(&thumbnail_url, &entry.id).await?;
            }
        }
    }
    Ok(playlist)
}
pub async fn download_video(url: String) -> String {
    match YoutubeDl::new(url).download_to_async(".").await {
        Ok(_) => "Download complete".to_string(),
        Err(e) => e.to_string(),
    }
}
//for now we dont need this
async fn download_thumbnail(url: &String, id: &str) -> Result<(), Box<dyn std::error::Error>> {
    let bytes = reqwest::get(url).await?.bytes().await?;
    let path = format!("{id}.jpg");
    let mut file = File::create_new(path).await?;
    file.write_all(&bytes).await?;
    Ok(())
}
