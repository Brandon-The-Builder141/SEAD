# SEAD Quick Start Guide

Get SEAD up and running in 5 minutes!

## For End Users (Family/Friends)

### Windows

1. **Download** the `.msi` installer
2. **Double-click** to install
3. **Look for** the SEAD icon in your system tray (bottom-right corner)
4. **Click** the tray icon to open settings
5. **Configure** your resources and save

Done! SEAD will now run in the background.

### macOS

1. **Download** the `.dmg` file
2. **Open** the DMG and drag SEAD to Applications
3. **Launch** SEAD from Applications
4. **Look for** the SEAD icon in your menu bar
5. **Click** the icon to configure settings

### Linux

1. **Download** the `.deb` or `.AppImage` file
2. **For .deb**: `sudo dpkg -i SEAD_0.1.0_amd64.deb`
3. **For .AppImage**: Make it executable and run: 
   ```bash
   chmod +x SEAD_0.1.0_amd64.AppImage
   ./SEAD_0.1.0_amd64.AppImage
   ```
4. **Look for** SEAD in your system tray
5. **Click** to configure

## For Developers

### Windows Setup

Open PowerShell as Administrator:

```powershell
# Clone/download the project
cd C:\Users\YourName\Desktop\SEED

# Run setup script
.\scripts\setup.ps1

# Start development
npm run tauri:dev
```

### macOS/Linux Setup

```bash
# Clone/download the project
cd ~/Desktop/SEED

# Make script executable
chmod +x scripts/setup.sh

# Run setup script
./scripts/setup.sh

# Start development
npm run tauri:dev
```

## Testing with Local Orchestrator

### Start Test Server

```bash
# In a new terminal
cd test-orchestrator
pip install -r requirements.txt
python server.py
```

### Configure SEAD

1. Open SEAD settings
2. Set Orchestrator URL to: `http://localhost:8080`
3. Click "Save Settings"
4. Check the test server terminal - you should see the connection!

## Building for Distribution

### Windows
```powershell
.\scripts\build.ps1
```
Installer: `src-tauri\target\release\bundle\msi\SEAD_0.1.0_x64_en-US.msi`

### macOS/Linux
```bash
npm run tauri:build
```
- **macOS**: `src-tauri/target/release/bundle/dmg/SEAD_0.1.0_x64.dmg`
- **Linux**: `src-tauri/target/release/bundle/deb/sead_0.1.0_amd64.deb`

## Troubleshooting

### "WebView2 not found" (Windows)
Download from: https://developer.microsoft.com/microsoft-edge/webview2/

### "Cannot find module" errors
```bash
npm install
```

### Build fails on Linux
Install dependencies:
```bash
sudo apt install libwebkit2gtk-4.0-dev build-essential curl wget file libssl-dev libgtk-3-dev libayatana-appindicator3-dev librsvg2-dev
```

### Rust not found
Install from: https://rustup.rs/

## What's Next?

- Configure your orchestrator URL (ask your network admin)
- Set your resource allocation
- Enable auto-start
- Sit back and contribute to the network!

## Need Help?

Check the full README.md for detailed documentation.

