import { BrowserRouter as Router, Routes, Route } from 'react-router-dom';
import WaitingPage from './pages/WaitingPage';
import RoomPage from './pages/RoomPage';

function App() {
  return (
    <Router>
      <Routes>
        <Route path="/" element={<WaitingPage />} />
        <Route path="/room/:id" element={<RoomPage />} />
      </Routes>
    </Router>
  );
}

export default App;
