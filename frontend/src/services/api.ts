import axios from 'axios';

const api = axios.create({
  baseURL: import.meta.env.VITE_API_BASE_URL || '/api/v1',
  headers: {
    'Content-Type': 'application/json',
  },
});

export interface CreateRoomRequest {
  nickname: string;
  capacity: number;
}

export interface JoinRoomRequest {
  room_code: string;
  nickname: string;
}

export interface RoomResponse {
  room_code: string;
  participant_id: number;
  lk_token: string;
  lk_url: string;
}

export const roomService = {
  createRoom: async (data: CreateRoomRequest): Promise<RoomResponse> => {
    const response = await api.post<RoomResponse>('/rooms', data);
    return response.data;
  },
  joinRoom: async (data: JoinRoomRequest): Promise<Omit<RoomResponse, 'room_code'>> => {
    const response = await api.post<Omit<RoomResponse, 'room_code'>>('/rooms/join', data);
    return response.data;
  },
};
