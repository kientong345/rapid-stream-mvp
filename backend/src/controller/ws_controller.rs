use std::sync::Arc;

use axum::{
    extract::{
        Path, State, WebSocketUpgrade,
        ws::{Message, Utf8Bytes, WebSocket},
    },
    response::Response,
};
use futures::{SinkExt, StreamExt};

use crate::{
    AppState,
    dto::{
        RequestIdentifier, WsRequest,
        message_dto::PostMessageBroadcast,
        room_dto::{JoinRoomBroadcast, LeaveRoomBroadcast},
    },
    model::{event::RoomEvent, participant::ParticipantId, room::RoomCode},
};

pub async fn ws_handler(
    State(state): State<Arc<AppState>>,
    Path(req_id): Path<(RoomCode, ParticipantId)>,
    ws: WebSocketUpgrade,
) -> Response {
    ws.on_upgrade(|socket| handle_connection(socket, state, req_id))
}

pub async fn handle_connection(socket: WebSocket, state: Arc<AppState>, req_id: RequestIdentifier) {
    let (room_code, participant_id) = req_id;

    let (mut sender, mut receiver) = socket.split();
    if !state.broadcast_service.is_channel_exist(room_code.clone()) {
        if let Err(e) = state
            .broadcast_service
            .create_channel(room_code.clone(), state.config.max_room_capacity as usize)
        {
            eprintln!("Failed to create broadcast channel: {e}");
            return;
        }
    }
    let (publisher, mut listener) =
        match state.broadcast_service.subscribe_channel(room_code.clone()) {
            Ok(pair) => pair,
            Err(e) => {
                eprintln!("Failed to subscribe to broadcast channel: {e}");
                return;
            }
        };

    // publish newly join member event to everyone in room
    let join_event = RoomEvent::Join(room_code.clone(), participant_id);
    let _ = publisher.publish(join_event);

    // task 1: receive message from broadcast channel and forward to all clients
    let mut send_task = tokio::spawn(async move {
        while let Ok(room_event) = listener.recv().await {
            let payload: Utf8Bytes = match room_event {
                RoomEvent::Join(_room_code, participant_id) => {
                    serde_json::to_string(&JoinRoomBroadcast { id: participant_id })
                        .unwrap()
                        .into()
                }
                RoomEvent::Leave(_room_code, participant_id) => {
                    serde_json::to_string(&LeaveRoomBroadcast { id: participant_id })
                        .unwrap()
                        .into()
                }
                RoomEvent::PostMessage(_room_code, participant_id, message) => {
                    serde_json::to_string(&PostMessageBroadcast {
                        id: participant_id,
                        message,
                    })
                    .unwrap()
                    .into()
                }
            };

            if sender.send(Message::Text(payload)).await.is_err() {
                break;
            }
        }
    });

    // task 2: receive message from a client and broadcast it into broadcast channel
    let mut recv_task = tokio::spawn(async move {
        while let Some(Ok(Message::Text(msg))) = receiver.next().await {
            let ws_req = match serde_json::from_str::<WsRequest>(&msg) {
                Ok(req) => req,
                Err(e) => {
                    eprintln!("Invalid WsRequest: {e}");
                    continue;
                }
            };
            match ws_req {
                WsRequest::LeaveRoom(req) => {
                    let _ = state.room_service.leave_room(req.clone()).await;
                    let _ = publisher.publish(RoomEvent::Leave(room_code.clone(), req.id.1));
                }
                WsRequest::PostMessage(req) => {
                    let _ = state.chat_service.post_message(req.clone()).await;
                    let _ = publisher.publish(RoomEvent::PostMessage(
                        room_code.clone(),
                        req.id.1,
                        req.text,
                    ));
                }
            }
        }
    });

    tokio::select! {
        _ = (&mut send_task) => recv_task.abort(),
        _ = (&mut recv_task) => send_task.abort(),
    }
}
