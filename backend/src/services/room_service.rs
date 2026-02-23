use chrono::Utc;

use crate::{
    dto::room_dto::{
        CreateRoomRequest, CreateRoomResponse, JoinRoomRequest, JoinRoomResponse, LeaveRoomRequest,
    },
    error::AppError,
    infrastructure::{
        livekit::{TokenRequest, generate_token},
        redis_cache::{DEFAULT_TTL, RedisDb},
    },
    model::{
        participant::{Participant, ParticipantRole},
        room::{Room, RoomCode},
    },
    services::roomcode_generator_service::RoomCodeGeneratorService,
};

pub struct RoomService {
    db: RedisDb,
}

impl RoomService {
    pub fn new(db: RedisDb) -> Self {
        Self { db }
    }

    pub async fn create_room(
        &self,
        request: CreateRoomRequest,
        code_generator: &RoomCodeGeneratorService,
        lk_api_key: &str,
        lk_api_secret: &str,
        lk_url: &str,
    ) -> Result<CreateRoomResponse, AppError> {
        let room_code = code_generator.generate().await?;

        let room = Room {
            code: RoomCode::parse(&room_code),
            capacity: request.capacity,
            created_at: Utc::now(),
            latest_pid: 1,
        };

        let key = format!("room:{}", room_code);
        self.db.set_obj(&key, &room, DEFAULT_TTL).await?;

        let request = TokenRequest {
            participant_id: 1,
            room_code: room_code.to_string(),
        };
        let lk_token = generate_token(request, lk_api_key, lk_api_secret)?.token;

        Ok(CreateRoomResponse {
            room_code: room_code.to_string(),
            participant_id: 1,
            lk_token,
            lk_url: lk_url.to_string(),
        })
    }

    pub async fn close_room(&self, room_code: RoomCode) -> Result<(), AppError> {
        todo!()
    }

    pub async fn join_room(
        &self,
        request: JoinRoomRequest,
        lk_api_key: &str,
        lk_api_secret: &str,
        lk_url: &str,
    ) -> Result<JoinRoomResponse, AppError> {
        let room_code = request.room_code;

        let key = format!("room:{}", room_code);
        let mut room = if let Some(room_db) = self.db.get_obj::<Room>(&key).await? {
            room_db
        } else {
            return Err(AppError::RoomNotFound);
        };

        if room.capacity
            == self
                .db
                .count_prefix(&format!("room:{}:participant:", room_code))
                .await?
        {
            return Err(AppError::RoomFull);
        }

        let participant_id = room.latest_pid + 1;

        room.latest_pid = participant_id;
        self.db.set_obj(&key, &room, DEFAULT_TTL).await?;

        let participant_key = format!("room:{}:participant:{}", room_code, participant_id);
        self.db
            .set_obj(
                &participant_key,
                &Participant {
                    id: participant_id,
                    nickname: request.nickname.clone(),
                    role: ParticipantRole::Viewer,
                    is_on_room: true,
                    joined_at: Utc::now(),
                },
                DEFAULT_TTL,
            )
            .await?;

        let request = TokenRequest {
            participant_id,
            room_code: room_code.to_string(),
        };
        let lk_token = generate_token(request, lk_api_key, lk_api_secret)?.token;

        Ok(JoinRoomResponse {
            participant_id,
            lk_token,
            lk_url: lk_url.to_string(),
        })
    }

    pub async fn leave_room(&self, request: LeaveRoomRequest) -> Result<(), AppError> {
        let (room_code, participant_id) = request.id;

        let key = format!(
            "room:{}:participant:{}",
            room_code.to_string(),
            participant_id
        );
        self.db.delete_obj(&key).await?;

        Ok(())
    }

    pub async fn get_room(&self, room_code: RoomCode) -> Result<Room, AppError> {
        let key = format!("room:{}", room_code.to_string());
        self.db
            .get_obj::<Room>(&key)
            .await?
            .ok_or(AppError::RoomNotFound)
    }
}
