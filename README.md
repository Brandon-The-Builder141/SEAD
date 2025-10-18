# SEAD - Self-Evolving Applet Daemon

A lightweight, cross-platform desktop application that runs as a distributed worker node, connecting to a central orchestrator system.

## Phase 1 Features ✅

- **System Tray Application**: Runs quietly in the background with tray icon
- **Resource Allocation**: Configure CPU cores, RAM, and GPU percentage
- **Auto-Connect**: Automatically registers with orchestrator on startup
- **Unique Node ID**: Each installation generates a unique identifier
- **Auto-Start**: Launches automatically when computer boots
- **Update System**: Periodically checks for updates from orchestrator
- **Cross-Platform**: Windows, macOS, and Linux support

## Tech Stack

- **Frontend**: React + TypeScript + Vite
- **Backend**: Rust (Tauri)
- **Styling**: Custom CSS
- **Icons**: Lucide React

## Prerequisites

Before building SEAD, ensure you have installed:

### Windows
1. **Node.js** (v18+): Download from [nodejs.org](https://nodejs.org/)
2. **Rust**: Install via [rustup](https://rustup.rs/)
   ```powershell
   winget install Rustlang.Rustup
   ```
3. **Visual Studio Build Tools**: Required for Rust
   - Install "Desktop development with C++" workload
   - Download from [Visual Studio](https://visualstudio.microsoft.com/downloads/)
4. **WebView2**: Usually pre-installed on Windows 10/11
   - If needed, download from [Microsoft](https://developer.microsoft.com/microsoft-edge/webview2/)

### macOS
```bash
# Install Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Install Node.js (via Homebrew)
brew install node

# Install Xcode Command Line Tools
xcode-select --install
```

### Linux (Debian/Ubuntu)
```bash
# Install Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Install Node.js
curl -fsSL https://deb.nodesource.com/setup_18.x | sudo -E bash -
sudo apt-get install -y nodejs

# Install dependencies
sudo apt update
sudo apt install libwebkit2gtk-4.0-dev \
    build-essential \
    curl \
    wget \
    file \
    libssl-dev \
    libgtk-3-dev \
    libayatana-appindicator3-dev \
    librsvg2-dev
```

## Installation for Development

1. **Clone/Download** this repository

2. **Install dependencies**:
   ```bash
   npm install
   ```

3. **Run in development mode**:
   ```bash
   npm run tauri:dev
   ```

## Building for Production

### Build the Application

```bash
npm run tauri:build
```

This will create installers in `src-tauri/target/release/bundle/`:

- **Windows**: `.msi` installer in `msi/` folder
- **macOS**: `.dmg` and `.app` in `dmg/` and `macos/` folders
- **Linux**: `.deb`, `.AppImage` in `deb/` and `appimage/` folders

### Distribution

For Windows users, distribute:
- The `.msi` installer (easiest)
- Or create a zip of the `release` folder contents

For macOS users:
- Distribute the `.dmg` file

For Linux users:
- Distribute `.deb` for Debian/Ubuntu
- Distribute `.AppImage` for universal Linux

## Configuration

SEAD stores its configuration in:
- **Windows**: `C:\Users\<username>\AppData\Roaming\sead\daemon\config\config.json`
- **macOS**: `~/Library/Application Support/com.sead.daemon/config.json`
- **Linux**: `~/.config/sead/daemon/config.json`

### Default Orchestrator

By default, SEAD tries to connect to `http://localhost:8080`. You can change this in the settings UI.

## Orchestrator API

SEAD expects the following endpoints on the orchestrator:

### POST `/api/nodes/register`
Register a new node with the orchestrator.

**Request Body**:
```json
{
  "node_id": "uuid-string",
  "cpu_cores": 4,
  "memory_mb": 8192,
  "gpu_percentage": 50,
  "os": "windows",
  "arch": "x86_64"
}
```

**Response**: 200 OK on success

### POST `/api/nodes/ping`
Heartbeat to keep node registered as active.

**Request Body**:
```json
{
  "node_id": "uuid-string"
}
```

**Response**: 200 OK on success

### POST `/api/updates/check`
Check for application updates.

**Request Body**:
```json
{
  "current_version": "0.1.0",
  "os": "windows",
  "arch": "x86_64"
}
```

**Response**:
```json
{
  "available": true,
  "version": "0.2.0",
  "download_url": "https://...",
  "message": "New version available"
}
```

## Usage

1. **Install** SEAD using the installer
2. **Launch** the application (it starts minimized to tray)
3. **Click** the tray icon to open settings
4. **Configure** your resource allocation
5. **Set** your orchestrator URL
6. **Save** settings to register with orchestrator

The app will now:
- Run in the background
- Auto-start on boot (if enabled)
- Send heartbeat pings every 60 seconds
- Check for updates every hour

## Phase 2 Preview

Phase 2 will introduce:
- Dynamic dashboard modules
- Module activation signals from orchestrator
- Self-updating UI components
- Real-time task distribution
- Advanced monitoring and analytics

## Troubleshooting

### App won't start
- Check that WebView2 is installed (Windows)
- Verify all prerequisites are installed
- Check system tray - app might be running there

### Can't connect to orchestrator
- Verify orchestrator URL is correct
- Check that orchestrator is running
- Check firewall settings

### Auto-start not working
- Windows: Check Task Scheduler or Startup folder
- macOS: Check System Preferences > Users & Groups > Login Items
- Linux: Check `~/.config/autostart/`

## Building Custom Icons

To customize the icons:

1. Create a 1024x1024 PNG icon
2. Run: `npm run tauri icon path/to/your-icon.png`
3. This generates all required icon formats

## License

Proprietary - For authorized users only

## Support

For issues or questions, contact the SEAD development team.

