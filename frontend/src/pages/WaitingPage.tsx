import React, { useState } from 'react';
import { useNavigate } from 'react-router-dom';
import { roomService } from '../services/api';
import { User, Plus, LogIn, Loader2 } from 'lucide-react';

const WaitingPage: React.FC = () => {
  const [nickname, setNickname] = useState('');
  const [loading, setLoading] = useState<'create' | 'join' | null>(null);
  const [roomCode, setRoomCode] = useState('');
  const navigate = useNavigate();

  const handleCreateRoom = async () => {
    if (!nickname) return;
    setLoading('create');
    try {
      const resp = await roomService.createRoom({ nickname, capacity: 10 });
      navigate(`/room/${resp.room_code}`, { state: { ...resp, nickname } });
    } catch (err) {
      console.error(err);
      alert('Failed to create room');
    } finally {
      setLoading(null);
    }
  };

  const handleJoinRoom = async () => {
    if (!nickname || !roomCode) return;
    setLoading('join');
    try {
      const resp = await roomService.joinRoom({ room_code: roomCode, nickname });
      navigate(`/room/${roomCode}`, { state: { ...resp, nickname, room_code: roomCode } });
    } catch (err) {
      console.error(err);
      alert('Failed to join room');
    } finally {
      setLoading(null);
    }
  };

  return (
    <div className="min-h-screen flex items-center justify-center p-4 bg-gradient-to-br from-gray-950 via-gray-900 to-indigo-950">
      <div className="absolute inset-0 opacity-20 pointer-events-none overflow-hidden">
        <div className="absolute top-[-10%] left-[-10%] w-[50%] h-[50%] bg-blue-600 rounded-full blur-[120px]" />
        <div className="absolute bottom-[-10%] right-[-10%] w-[50%] h-[50%] bg-purple-600 rounded-full blur-[120px]" />
      </div>

      <div className="w-full max-w-4xl grid md:grid-cols-2 gap-8 relative z-10">
        {/* Create Room Card */}
        <div className="glass p-8 rounded-3xl flex flex-col gap-6 group hover:border-blue-500/30 transition-all duration-500">
          <div className="h-12 w-12 rounded-2xl bg-blue-500/10 flex items-center justify-center border border-blue-500/20 group-hover:scale-110 transition-transform">
            <Plus className="text-blue-400" />
          </div>
          <div>
            <h2 className="text-3xl font-bold mb-2">Create Room</h2>
            <p className="text-gray-400">Start a new live stream session.</p>
          </div>
          
          <div className="space-y-4">
            <div className="space-y-2">
              <label className="text-sm font-medium text-gray-300 ml-1">Nickname</label>
              <div className="relative">
                <User className="absolute left-3 top-1/2 -translate-y-1/2 w-4 h-4 text-gray-500" />
                <input
                  type="text"
                  placeholder="Your display name"
                  className="w-full bg-black/40 border border-white/10 rounded-xl py-3 pl-10 pr-4 focus:ring-2 focus:ring-blue-500/50 outline-none transition-all"
                  value={nickname}
                  onChange={(e) => setNickname(e.target.value)}
                />
              </div>
            </div>
            
            <button
              onClick={handleCreateRoom}
              disabled={!nickname || !!loading}
              className="w-full bg-blue-600 hover:bg-blue-500 disabled:opacity-50 disabled:cursor-not-allowed py-4 rounded-xl font-semibold flex items-center justify-center gap-2 shadow-lg shadow-blue-900/40 transition-all"
            >
              {loading === 'create' ? <Loader2 className="animate-spin" /> : <Plus size={20} />}
              Create Room
            </button>
          </div>
        </div>

        {/* Join Room Card */}
        <div className="glass p-8 rounded-3xl flex flex-col gap-6 group hover:border-purple-500/30 transition-all duration-500">
          <div className="h-12 w-12 rounded-2xl bg-purple-500/10 flex items-center justify-center border border-purple-500/20 group-hover:scale-110 transition-transform">
            <LogIn className="text-purple-400" />
          </div>
          <div>
            <h2 className="text-3xl font-bold mb-2">Join Room</h2>
            <p className="text-gray-400">Join an existing stream session.</p>
          </div>

          <div className="space-y-4">
            <div className="grid grid-cols-2 gap-4">
              <div className="space-y-2">
                <label className="text-sm font-medium text-gray-300 ml-1">Nickname</label>
                <div className="relative">
                  <User className="absolute left-3 top-1/2 -translate-y-1/2 w-4 h-4 text-gray-500" />
                  <input
                    type="text"
                    placeholder="Nickname"
                    className="w-full bg-black/40 border border-white/10 rounded-xl py-3 pl-10 pr-4 focus:ring-2 focus:ring-purple-500/50 outline-none transition-all"
                    value={nickname}
                    onChange={(e) => setNickname(e.target.value)}
                  />
                </div>
              </div>
              <div className="space-y-2">
                <label className="text-sm font-medium text-gray-300 ml-1">Room Code</label>
                <input
                  type="text"
                  placeholder="ABCD-1234"
                  className="w-full bg-black/40 border border-white/10 rounded-xl py-3 px-4 focus:ring-2 focus:ring-purple-500/50 outline-none transition-all uppercase"
                  value={roomCode}
                  onChange={(e) => setRoomCode(e.target.value)}
                />
              </div>
            </div>

            <button
              onClick={handleJoinRoom}
              disabled={!nickname || !roomCode || !!loading}
              className="w-full bg-purple-600 hover:bg-purple-500 disabled:opacity-50 disabled:cursor-not-allowed py-4 rounded-xl font-semibold flex items-center justify-center gap-2 shadow-lg shadow-purple-900/40 transition-all"
            >
              {loading === 'join' ? <Loader2 className="animate-spin" /> : <LogIn size={20} />}
              Join Room
            </button>
          </div>
        </div>
      </div>
    </div>
  );
};

export default WaitingPage;
