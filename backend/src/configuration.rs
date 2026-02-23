use std::fs;

use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct Configuration {
    pub port: u16,
    pub max_room_capacity: u32,
    pub redis_url: String,
    pub livekit_api_key: String,
    pub livekit_api_secret: String,
    pub livekit_url: String,
}

impl Configuration {
    pub fn get() -> Self {
        #[derive(Deserialize)]
        struct JsonConfig {
            port: u16,
            max_room_capacity: u32,
        }
        let conf_content = fs::read_to_string("config.json").expect("cannot get config data");
        let json_config: JsonConfig =
            serde_json::from_str(&conf_content).expect("cannot get config data");

        Self {
            port: json_config.port,
            max_room_capacity: json_config.max_room_capacity,
            redis_url: std::env::var("REDIS_URL").expect("cannot get redis url"),
            livekit_api_key: std::env::var("LIVEKIT_API_KEY").expect("cannot get livekit api key"),
            livekit_api_secret: std::env::var("LIVEKIT_API_SECRET")
                .expect("cannot get livekit api secret"),
            livekit_url: std::env::var("LIVEKIT_URL").expect("cannot get livekit url"),
        }
    }
}
