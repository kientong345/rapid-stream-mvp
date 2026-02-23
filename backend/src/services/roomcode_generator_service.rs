use rand::Rng;

use crate::{error::AppError, infrastructure::redis_cache::RedisDb};

const ACTIVE_ROOM_CODES_KEY: &str = "active_room_codes";

#[derive(Clone)]
pub struct RoomCodeGeneratorService {
    db: RedisDb,
}

impl RoomCodeGeneratorService {
    pub fn new(db: RedisDb) -> Self {
        Self { db }
    }

    pub async fn generate(&self) -> Result<String, AppError> {
        loop {
            let code: String = {
                let mut rng = rand::thread_rng();
                format!("{:06}", rng.gen_range(0..1_000_000))
            };

            let exists = self.db.sismember(ACTIVE_ROOM_CODES_KEY, &code).await?;

            if !exists {
                self.db
                    .sadd(ACTIVE_ROOM_CODES_KEY, &[code.as_str()])
                    .await?;
                return Ok(code);
            }
        }
    }

    pub async fn degenerate(&self, room_code: &str) -> Result<(), AppError> {
        self.db.srem(ACTIVE_ROOM_CODES_KEY, &[room_code]).await?;
        Ok(())
    }
}
