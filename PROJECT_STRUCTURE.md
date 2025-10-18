# SEAD Project Structure

This document explains the organization of the SEAD codebase.

## Root Directory

```
SEED/
├── src/                    # Frontend source code (React + TypeScript)
├── src-tauri/             # Backend source code (Rust)
├── public/                # Static assets
├── scripts/               # Build and setup scripts
├── test-orchestrator/     # Test orchestrator server
├── dist/                  # Built frontend (generated)
├── node_modules/          # Node.js dependencies (generated)
└── package.json           # Node.js project configuration
```

## Frontend (`src/`)

```
src/
├── App.tsx               # Main React component (Settings UI)
├── main.tsx              # React entry point
└── styles.css            # Global styles
```

### App.tsx
The main UI component that handles:
- Resource allocation controls (CPU, RAM, GPU)
- Orchestrator URL configuration
- Auto-start toggle
- Connection status display
- Settings persistence

## Backend (`src-tauri/`)

```
src-tauri/
├── src/
│   ├── main.rs           # Application entry point & Tauri commands
│   ├── config.rs         # Configuration management
│   ├── orchestrator.rs   # Orchestrator API client
│   ├── system_info.rs    # System information gathering
│   ├── tray.rs           # System tray menu & events
│   └── updater.rs        # Update checking logic
├── icons/                # Application icons
├── Cargo.toml            # Rust dependencies
├── tauri.conf.json       # Tauri configuration
└── build.rs              # Build script
```

### Key Rust Modules

#### `main.rs`
- Tauri application setup
- Command handlers (exposed to frontend)
- Background task management (ping loop, update checks)
- Application state management

#### `config.rs`
- Node configuration structure
- Configuration persistence (JSON files)
- Default settings

#### `orchestrator.rs`
- HTTP client for orchestrator communication
- Node registration
- Heartbeat pings
- Connection status tracking

#### `system_info.rs`
- CPU core detection
- Memory detection
- OS/architecture information

#### `tray.rs`
- System tray icon
- Tray menu creation
- Click event handling

#### `updater.rs`
- Version checking
- Update availability detection

## Configuration Files

### `package.json`
Node.js dependencies and scripts:
- `dev`: Start Vite dev server
- `build`: Build frontend
- `tauri:dev`: Run in development mode
- `tauri:build`: Build production installer

### `tauri.conf.json`
Tauri configuration:
- Window settings (size, behavior)
- System tray configuration
- Bundle settings (identifier, icons)
- Security settings

### `Cargo.toml`
Rust dependencies:
- `tauri`: Application framework
- `serde`/`serde_json`: Serialization
- `reqwest`: HTTP client
- `tokio`: Async runtime
- `uuid`: Unique ID generation
- `sysinfo`: System information
- `auto-launch`: Auto-start functionality
- `chrono`: Date/time handling

## Data Storage

SEAD stores configuration in OS-specific locations:

- **Windows**: `%APPDATA%\sead\daemon\config\config.json`
- **macOS**: `~/Library/Application Support/com.sead.daemon/config.json`
- **Linux**: `~/.config/sead/daemon/config.json`

### Configuration Schema

```json
{
  "node": {
    "node_id": "uuid-v4-string",
    "orchestrator_url": "http://...",
    "cpu_cores": 2,
    "memory_mb": 2048,
    "gpu_percentage": 0,
    "auto_start": true
  }
}
```

## Communication Flow

### Startup Sequence

1. **Load Configuration**: Read from disk or create defaults
2. **Generate Node ID**: If not exists, create UUID
3. **Initialize Tray**: Create system tray icon
4. **Background Tasks**:
   - Register with orchestrator (after 5s delay)
   - Start ping loop (every 60s)
   - Start update checker (every 1 hour)

### Frontend ↔ Backend Communication

Uses Tauri's IPC (Inter-Process Communication):

```typescript
// Frontend calls Rust command
invoke('get_config') → Returns NodeConfig

invoke('save_config', { config }) → Saves and updates auto-start

invoke('get_system_info') → Returns CPU/RAM info

invoke('check_connection') → Returns connection status

invoke('register_node') → Triggers orchestrator registration

invoke('check_updates') → Checks for app updates
```

### Backend ↔ Orchestrator Communication

HTTP/JSON API:

```
POST /api/nodes/register
  → Sends node info
  ← Receives registration confirmation

POST /api/nodes/ping
  → Sends node_id
  ← Receives status + future tasks

POST /api/updates/check
  → Sends current version
  ← Receives update information
```

## Build Process

### Development Build

```bash
npm run tauri:dev
```

1. Vite starts dev server (port 1420)
2. Tauri builds Rust backend
3. Opens application window
4. Hot-reload enabled for frontend

### Production Build

```bash
npm run tauri:build
```

1. Vite builds optimized frontend → `dist/`
2. Tauri compiles Rust in release mode
3. Creates OS-specific installers:
   - Windows: `.msi`
   - macOS: `.dmg`, `.app`
   - Linux: `.deb`, `.AppImage`

## Extension Points (Phase 2)

### Dashboard System

Future dashboard modules will:
- Be loaded dynamically from orchestrator
- Mount into the existing UI
- Communicate via IPC to Rust backend
- Support hot-swapping without restart

### Task Distribution

The orchestrator can send tasks in ping responses:
```json
{
  "status": "ok",
  "tasks": [
    {
      "task_id": "abc123",
      "type": "compute",
      "payload": {...}
    }
  ]
}
```

SEAD will execute these tasks using the allocated resources.

## Security Considerations

### Current (Phase 1)
- No authentication (suitable for trusted networks)
- HTTP communication (no encryption)
- Local-only orchestrator recommended

### Future Enhancements
- API key authentication
- HTTPS/TLS encryption
- Certificate pinning
- Signed updates
- Sandboxed task execution

## Performance Optimizations

### Resource Usage
- **Idle**: ~30-50MB RAM, <1% CPU
- **Active**: Depends on allocated resources
- **Network**: Minimal (ping every 60s)

### Bundle Size
- **Windows**: ~10-15MB (vs 100MB+ for Electron)
- **macOS**: ~15-20MB
- **Linux**: ~15-20MB

### Tauri Benefits
- Native webview (no Chromium bundle)
- Rust backend (fast, memory-safe)
- Small binary size
- Low resource usage

## Testing

### Manual Testing
1. Start test orchestrator: `python test-orchestrator/server.py`
2. Run SEAD: `npm run tauri:dev`
3. Configure URL: `http://localhost:8080`
4. Verify connection in orchestrator logs

### Integration Testing
- Test node registration
- Test heartbeat pings
- Test update checks
- Test auto-start functionality
- Test resource allocation changes

## Troubleshooting

### Common Issues

**Build Fails**
- Check Rust installation: `rustc --version`
- Update Rust: `rustup update`
- Clear cache: `cargo clean`

**Frontend Not Loading**
- Check Vite server: Should run on port 1420
- Clear node_modules: `rm -rf node_modules && npm install`

**Tray Icon Missing**
- Windows: Check system tray overflow
- macOS: Check menu bar
- Linux: Ensure libappindicator is installed

**Can't Connect to Orchestrator**
- Verify URL is correct
- Check orchestrator is running
- Check firewall settings
- Try `curl http://orchestrator-url/api/nodes`

## Contributing

When adding features:
1. Frontend changes → `src/`
2. Backend logic → `src-tauri/src/`
3. API changes → Update `ORCHESTRATOR.md`
4. Document in code with comments
5. Update this structure doc if needed

