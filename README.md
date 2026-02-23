# Rapid-Stream 🚀

Rapid-Stream is a modern, high-performance live streaming platform built with Rust, React, and LiveKit. It supports dual-stream capabilities (Camera + Screen Share) with dynamic layouts, real-time chat, and a sleek glassmorphism UI.

## ✨ Features

- **Dual-Stream Support**: Stream both your camera and screen simultaneously.
- **Dynamic Layout Editor**: Toggle between **Split Screen** (50/50) and **Picture-in-Picture** (PiP) modes when multiple streams are active.
- **Real-Time Chat**: Integrated messaging for live interaction.
- **Media Controls**: Easily toggle audio, video, and screen sharing.
- **Room Management**: Simple room creation and joining via unique room codes.
- **Containerized**: Fully orchestrated with Docker Compose for easy deployment.

## 🛠 Technology Stack

- **Frontend**: [React](https://reactjs.org/) + [Vite](https://vitejs.dev/) + [TypeScript](https://www.typescriptlang.org/) + [Tailwind CSS](https://tailwindcss.com/)
- **Backend**: [Rust](https://www.rust-lang.org/) ([Axum](https://github.com/tokio-rs/axum) framework)
- **SFU Server**: [LiveKit](https://livekit.io/)
- **Data Store**: [Redis](https://redis.io/)
- **Infrastructure**: [Docker](https://www.docker.com/) & [Docker Compose](https://docs.docker.com/compose/)

## 🚀 Getting Started

### Prerequisites

- [Docker](https://docs.docker.com/get-docker/)
- [Docker Compose](https://docs.docker.com/compose/install/)

### Setup

1. **Clone the repository**:
   ```bash
   git clone <repository-url>
   cd rapid-stream
   ```

2. **Configure Environment Variables**:
   Create a `.env` file in the root directory based on `.env.example`:
   ```bash
   cp .env.example .env
   ```
   *Note: Ensure `LIVEKIT_API_KEY` and `LIVEKIT_API_SECRET` are correctly set.*

3. **Launch the stack**:
   ```bash
   docker-compose up --build
   ```

### Access

- **Frontend**: [http://localhost](http://localhost) (Port 80)
- **Backend API**: [http://localhost:3000](http://localhost:3000)
- **LiveKit Server**: [http://localhost:7880](http://localhost:7880)

## 📁 Project Structure

```text
.
├── backend/            # Rust Axum API Server
├── frontend/           # Vite + React Frontend Application
├── sfu-server/         # LiveKit SFU Server configuration/Dockerfile
├── docker-compose.yml  # System orchestration
└── .env.example        # Environment variable template
```

## 📜 API Endpoints

| Method | Endpoint | Description |
| :--- | :--- | :--- |
| `POST` | `/api/v1/rooms` | Create a new room |
| `POST` | `/api/v1/rooms/join` | Join an existing room |

## 🤝 Contributing

Contributions are welcome! Please feel free to submit a Pull Request.

## 📄 License

[MIT License](LICENSE)
