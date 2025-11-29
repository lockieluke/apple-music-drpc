use serde::Deserialize;
use std::error::Error;

#[derive(Debug, Deserialize)]
struct MusicBrainzResponse {
    recordings: Vec<Recording>,
}

#[derive(Debug, Deserialize)]
struct Recording {
    #[allow(dead_code)]
    id: String,
    releases: Option<Vec<Release>>,
}

#[derive(Debug, Deserialize)]
struct Release {
    id: String,
}

pub fn get_track_artwork(album_name: &str) -> Result<Option<String>, Box<dyn Error>> {
    let client = reqwest::blocking::Client::builder()
        .user_agent("apple-music-drpc/0.1.0")
        .build()?;

    let query = format!("release: \"{}\"", album_name);
    let search_url = format!(
        "https://musicbrainz.org/ws/2/recording/?query={}&fmt=json&limit=1",
        urlencoding::encode(&query)
    );

    let response = client.get(&search_url).send()?;

    if !response.status().is_success() {
        return Ok(None);
    }

    let mb_response: MusicBrainzResponse = response.json()?;

    if mb_response.recordings.is_empty() {
        return Ok(None);
    }

    let recording = &mb_response.recordings[0];

    if let Some(releases) = &recording.releases {
        for release in releases {
            let cover_art_url = format!(
                "https://coverartarchive.org/release/{}/front-512",
                release.id
            );

            let cover_response = client.head(&cover_art_url).send();
            if let Ok(resp) = cover_response {
                if resp.status().is_success() {
                    return Ok(Some(format!(
                        "https://external-content.duckduckgo.com/iu/?u={}",
                        cover_art_url
                    )));
                }
            }
        }
    }

    Ok(None)
}
