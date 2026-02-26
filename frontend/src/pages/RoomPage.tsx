import React, { useMemo } from 'react';
import { useLocation, useParams, useNavigate } from 'react-router-dom';
import {
  LiveKitRoom,
  useTracks,
  VideoTrack,
  Chat,
  ControlBar,
  RoomAudioRenderer,
  isTrackReference,
} from '@livekit/components-react';
import { Track } from 'livekit-client';
import '@livekit/components-styles';
import { Monitor, Layout, Maximize2 } from 'lucide-react';

const RoomPage: React.FC = () => {
  const { id: roomCode } = useParams();
  const location = useLocation();
  const navigate = useNavigate();
  const { lk_token, lk_url } = location.state || {};

  // If we don't have connection info, redirect back
  if (!lk_token || !lk_url) {
    return (
      <div className="min-h-screen flex items-center justify-center bg-gray-950">
        <div className="text-center">
          <p className="text-xl mb-4 text-gray-400">Connection info missing</p>
          <button onClick={() => navigate('/')} className="text-blue-500 hover:underline">Go back</button>
        </div>
      </div>
    );
  }

  return (
    <LiveKitRoom
      video={true}
      audio={true}
      token={lk_token}
      serverUrl={lk_url}
      connectOptions={{ autoSubscribe: true }}
      data-lk-theme="default"
      className="h-screen max-h-screen flex flex-col bg-black text-white overflow-hidden"
    >
      <div className="flex-1 flex overflow-hidden">
        {/* Main Stream Area */}
        <div className="flex-1 min-w-0 relative flex flex-col">
          <RoomHeader roomCode={roomCode || ''} />
          <CustomVideoGrid />
        </div>

        {/* Sidebar Chat */}
        <div className="w-80 max-w-80 shrink-0 hidden lg:flex flex-col p-3">
          <div className="flex-1 min-h-0 flex flex-col rounded-2xl border border-white/10 bg-gray-950/80 backdrop-blur-sm overflow-hidden">
            <div className="px-4 py-3 border-b border-white/10 flex items-center gap-2 shrink-0">
              <div className="w-2 h-2 rounded-full bg-green-500 animate-pulse" />
              <h3 className="font-semibold text-sm">Live Chat</h3>
            </div>
            <div className="flex-1 min-h-0 overflow-hidden">
              <Chat className="h-full" />
            </div>
          </div>
        </div>
      </div>

      {/* Control Bar */}
      <div className="p-4 glass m-4 rounded-2xl flex items-center justify-center gap-4 absolute bottom-0 left-1/2 -translate-x-1/2 z-50">
        <ControlBar variation="minimal" controls={{ leave: true, screenShare: true }} />
      </div>

      <RoomAudioRenderer />
    </LiveKitRoom>
  );
};

const RoomHeader: React.FC<{ roomCode: string }> = ({ roomCode }) => (
  <div className="p-4 flex items-center justify-between z-10 bg-gradient-to-b from-black/80 to-transparent">
    <div className="flex items-center gap-4">
      <div className="flex items-center gap-2 px-3 py-1 bg-red-600 rounded-full animate-pulse shadow-lg shadow-red-900/40">
        <div className="w-2 h-2 bg-white rounded-full" />
        <span className="text-xs font-bold uppercase tracking-widest">Live</span>
      </div>
      <h1 className="text-xl font-bold tracking-tight text-white/90">
        Room: <span className="text-blue-400">{roomCode}</span>
      </h1>
    </div>
  </div>
);

const CustomVideoGrid: React.FC = () => {
  const [layoutMode, setLayoutMode] = React.useState<'split' | 'pip'>('split');
  const tracks = useTracks(
    [
      { source: Track.Source.Camera, withPlaceholder: false },
      { source: Track.Source.ScreenShare, withPlaceholder: false },
    ],
    { onlySubscribed: false }
  );

  const activeTracks = useMemo(() => tracks.filter(isTrackReference).slice(0, 2), [tracks]);

  if (activeTracks.length === 0) {
    return (
      <div className="flex-1 flex items-center justify-center bg-gray-950">
        <div className="text-center space-y-4">
          <div className="w-20 h-20 bg-gray-900 rounded-full flex items-center justify-center mx-auto border border-white/5">
            <Monitor className="text-gray-700 w-10 h-10" />
          </div>
          <p className="text-gray-500 font-medium max-w-xs mx-auto italic">
            "No streams are currently active. Please wait for a broadcaster."
          </p>
        </div>
      </div>
    );
  }

  // Split Layout
  if (layoutMode === 'split' || activeTracks.length === 1) {
    return (
      <div className="flex-1 relative">
        {activeTracks.length === 2 && (
          <LayoutToggle mode={layoutMode} setMode={setLayoutMode} />
        )}
        <div className={cn(
          "h-full p-4 grid gap-4 transition-all duration-500",
          activeTracks.length === 2 ? "grid-cols-2" : "grid-cols-1"
        )}>
          {activeTracks.map((track) => (
            <div key={`${track.participant.identity}-${track.source}`} className="relative rounded-2xl overflow-hidden glass aspect-video group shadow-2xl">
              <VideoTrack trackRef={track} className="w-full h-full object-contain" />
              <div className="absolute bottom-4 left-4">
                <ParticipantLabel nickname={track.participant.identity} />
              </div>
            </div>
          ))}
        </div>
      </div>
    );
  }

  // PiP Layout
  return (
    <div className="flex-1 relative p-4">
      <LayoutToggle mode={layoutMode} setMode={setLayoutMode} />
      
      {/* Primary Track */}
      <div className="w-full h-full rounded-3xl overflow-hidden glass shadow-2xl">
        <VideoTrack trackRef={activeTracks[0]} className="w-full h-full object-contain" />
        <div className="absolute bottom-10 left-10">
          <ParticipantLabel nickname={activeTracks[0].participant.identity} />
        </div>
      </div>

      {/* PiP (Secondary) Track */}
      <div className="absolute bottom-8 right-8 w-1/4 aspect-video rounded-2xl overflow-hidden glass border-2 border-white/20 shadow-2xl z-20 group">
        <VideoTrack trackRef={activeTracks[1]} className="w-full h-full object-cover" />
        <div className="absolute bottom-2 left-2 scale-75 origin-left">
          <ParticipantLabel nickname={activeTracks[1].participant.identity} />
        </div>
      </div>
    </div>
  );
};

const LayoutToggle: React.FC<{ mode: 'split' | 'pip', setMode: (m: 'split' | 'pip') => void }> = ({ mode, setMode }) => (
  <div className="absolute top-4 right-4 z-30 flex bg-black/40 backdrop-blur-md rounded-xl border border-white/10 p-1">
    <button
      onClick={() => setMode('split')}
      className={cn("p-2 rounded-lg transition-all", mode === 'split' ? "bg-blue-600 shadow-lg" : "hover:bg-white/10")}
    >
      <Layout size={18} />
    </button>
    <button
      onClick={() => setMode('pip')}
      className={cn("p-2 rounded-lg transition-all", mode === 'pip' ? "bg-blue-600 shadow-lg" : "hover:bg-white/10")}
    >
      <Maximize2 size={18} />
    </button>
  </div>
);

const ParticipantLabel: React.FC<{ nickname: string }> = ({ nickname }) => (
  <div className="px-3 py-1.5 glass rounded-lg flex items-center gap-2">
    <div className="w-2 h-2 rounded-full bg-blue-500" />
    <span className="text-sm font-medium">{nickname}</span>
  </div>
);

// Helper utility (simplified version from earlier)
function cn(...inputs: any[]) {
  return inputs.filter(Boolean).join(' ');
}

export default RoomPage;
