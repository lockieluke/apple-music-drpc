use apple_music::{AppleMusic, PlayerState};
use discord_presence::{Client, Event, models::ActivityType};
use std::{
    ops::{Mul, Sub},
    sync::{Arc, Mutex},
    thread::sleep,
    time::Duration,
};

mod musicbrainz;

fn main() {
    // Taken from https://github.com/NextFire/apple-music-discord-rpc/blob/main/music-rpc.ts
    const DISCORD_ID: u64 = 773825528921849856;
    let mut drpc = Client::new(DISCORD_ID);

    drpc.start();
    drpc.block_until_event(Event::Ready)
        .expect("Failed to block until Discord RPC becomes available");

    let drpc = Arc::new(Mutex::new(drpc));
    let mut drpc = drpc.lock().unwrap();

    let mut last_track_id: i32 = -1;
    loop {
        let application_data =
            AppleMusic::get_application_data().expect("Failed to get Apple Music data");
        let player_state = application_data.player_state;
        let is_playing = match player_state {
            Some(PlayerState::Playing) => true,
            _ => false,
        };

        if !is_playing {
            drpc.clear_activity()
                .expect("Failed to clear activity when nothing is playing");
            continue;
        }

        let mut track = AppleMusic::get_current_track().expect("Unable to get current track");
        let id = track.id;

        if id != last_track_id {
            last_track_id = id;

            let mut artwork_url = String::new();

            if let Some(track_artwork_url) = &track.artwork_url() {
                artwork_url = track_artwork_url.clone();
            }

            if artwork_url.is_empty() {
                match musicbrainz::get_track_artwork(&track.album) {
                    Ok(Some(url)) => {
                        artwork_url = url;
                    }
                    Ok(None) => {
                        println!("No artwork found for: {} by {}", track.name, track.artist);
                    }
                    Err(e) => {
                        eprintln!("Error fetching artwork: {}", e);
                    }
                }
            }

            let delta =
                (track.duration - application_data.player_position.unwrap_or(0.0)).mul(1000.0);
            let end = if is_playing {
                Some(
                    std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .unwrap()
                        .as_millis() as u64
                        + delta as u64,
                )
            } else {
                None
            };
            let start = if is_playing {
                Some(
                    (std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .unwrap()
                        .as_millis() as u64)
                        .sub(application_data.player_position.unwrap_or(0.0).mul(1000.0) as u64),
                )
            } else {
                None
            };

            if is_playing
                && let Some(start) = start
                && let Some(end) = end
            {
                drpc.set_activity(|act| {
                    act.state(format!("{} by {}", &track.name, &track.artist))
                        ._type(ActivityType::Listening)
                        .details(&track.artist)
                        .timestamps(|timestamp| timestamp.start(start).end(end))
                        .assets(|assets| assets.large_image(&artwork_url).large_text(&track.album))
                })
                .expect("Failed to set playing activity");
            }
        }
        sleep(Duration::from_secs(2));
    }
}
