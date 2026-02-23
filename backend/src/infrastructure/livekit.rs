use livekit_api::access_token::{AccessToken, VideoGrants};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct TokenRequest {
    pub room_code: String,
    pub participant_id: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TokenResponse {
    pub token: String,
}

#[derive(Debug, thiserror::Error)]
pub enum LiveKitError {
    #[error("Failed to generate token: {0}")]
    TokenGenerationFailed(String),
}

pub fn generate_token(
    request: TokenRequest,
    api_key: &str,
    api_secret: &str,
) -> Result<TokenResponse, LiveKitError> {
    let token = AccessToken::with_api_key(api_key, api_secret);

    let token_jwt = token
        .with_identity(&request.participant_id.to_string())
        .with_metadata(&serde_json::to_string(&request).unwrap())
        .with_grants(VideoGrants {
            room_join: true,
            room: request.room_code,
            can_publish: true,
            can_subscribe: true,
            ..Default::default()
        })
        .to_jwt()
        .map_err(|e| LiveKitError::TokenGenerationFailed(e.to_string()))?;

    Ok(TokenResponse { token: token_jwt })
}
