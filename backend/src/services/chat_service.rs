use crate::{
    dto::message_dto::PostMessageRequest, error::AppError, infrastructure::redis_cache::RedisDb,
};

pub struct ChatService {
    db: RedisDb,
}

impl ChatService {
    pub fn new(db: RedisDb) -> Self {
        Self { db }
    }

    pub async fn post_message(&self, request: PostMessageRequest) -> Result<(), AppError> {
        Ok(())
    }
}
