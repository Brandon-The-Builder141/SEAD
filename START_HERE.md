# 🚀 START HERE - Your SEAD Journey Begins!

Welcome to **SEAD** (Self-Evolving Applet Daemon)! This is your starting point.

## 📖 What is SEAD?

SEAD is a lightweight desktop app that turns computers into distributed worker nodes, connecting to your central orchestrator system. Perfect for building a private distributed computing network with family and friends!

## ⚡ I Want To...

### 👨‍💻 **Develop / Test SEAD**

You're in the right place! Follow these steps:

#### Windows (You are here! 🪟)

1. **Open PowerShell** in this directory
2. **Run setup**:
   ```powershell
   .\scripts\setup.ps1
   ```
3. **Start development**:
   ```powershell
   npm run tauri:dev
   ```

#### macOS / Linux

```bash
chmod +x scripts/setup.sh
./scripts/setup.sh
npm run tauri:dev
```

### 📦 **Build Installer for Distribution**

```powershell
# Windows
.\scripts\build.ps1

# Installer will be at:
# src-tauri\target\release\bundle\msi\SEAD_0.1.0_x64_en-US.msi
```

### 🧪 **Test with Local Orchestrator**

```powershell
# Terminal 1: Start test server
cd test-orchestrator
pip install flask flask-cors
python server.py

# Terminal 2: Run SEAD
npm run tauri:dev

# In SEAD app: Set URL to http://localhost:8080
```

### 📚 **Learn About the Project**

Read in this order:

1. **`QUICKSTART.md`** ← Start here for 5-minute setup
2. **`README.md`** ← Full documentation
3. **`ORCHESTRATOR.md`** ← API reference for orchestrator
4. **`PROJECT_STRUCTURE.md`** ← Architecture deep-dive
5. **`PHASE1_COMPLETE.md`** ← What's implemented

### 🎁 **Distribute to Users**

1. Build the installer (see above)
2. Send users the installer + `QUICKSTART.md`
3. They need to know:
   - Where to get installer (your website/email)
   - What orchestrator URL to use
   - How to adjust resource settings

## 🎯 Current Status

**Phase 1: COMPLETE ✅**

All features working:
- ✅ System tray app
- ✅ Resource allocation UI
- ✅ Orchestrator connection
- ✅ Auto-start on boot
- ✅ Update checking
- ✅ Cross-platform support

**Phase 2: Ready to Plan 🔮**

Next features:
- Dynamic dashboards
- Task distribution
- Real-time monitoring
- Enhanced security

## 📋 Prerequisites

Before you start, make sure you have:

### ✅ Required

- **Node.js** v18+ ([nodejs.org](https://nodejs.org/))
- **Rust** ([rustup.rs](https://rustup.rs/))

### ✅ Windows Only

- **Visual Studio Build Tools** (C++ workload)
- **WebView2** (usually pre-installed)

### ✅ Linux Only

```bash
sudo apt install libwebkit2gtk-4.0-dev build-essential curl wget \
  file libssl-dev libgtk-3-dev libayatana-appindicator3-dev librsvg2-dev
```

### ✅ macOS Only

```bash
xcode-select --install
```

## 🎬 Quick Commands

```powershell
# Setup project (first time)
.\scripts\setup.ps1

# Development mode (hot reload)
npm run tauri:dev

# Build production installer
npm run tauri:build
# or
.\scripts\build.ps1

# Install dependencies only
npm install

# Build frontend only
npm run build

# Start test orchestrator
cd test-orchestrator
python server.py
```

## 🗂️ Project Layout

```
SEED/
├── 📱 Frontend (src/)          React + TypeScript UI
├── ⚙️ Backend (src-tauri/)     Rust + Tauri core
├── 🌐 Test Server (test-orchestrator/)  Python Flask API
├── 🔧 Scripts (scripts/)       Setup & build automation
└── 📚 Docs (*.md)             All documentation
```

## 🎨 Features You'll See

When you run SEAD:

1. **System Tray Icon** - Look for SEAD in your tray
2. **Settings Panel** - Click icon to open
3. **Resource Sliders** - Allocate CPU/RAM/GPU
4. **Connection Status** - Green = connected
5. **Node ID** - Your unique identifier
6. **Save Button** - Persist settings

## 🌟 What Makes SEAD Special?

- **Tiny**: 10-20MB (not 100MB+ like Electron apps)
- **Fast**: Native performance with Rust
- **Modern**: Latest React + TypeScript + Tauri
- **Secure**: Ready for production use
- **Cross-platform**: One codebase, three platforms

## 🔥 Common Issues & Fixes

### "Rust not found"
```powershell
# Install Rust
winget install Rustlang.Rustup
```

### "Node not found"
```powershell
# Install Node.js from nodejs.org
# or
winget install OpenJS.NodeJS
```

### "Build failed"
```powershell
# Clear and reinstall
Remove-Item -Recurse node_modules
npm install
```

### "Can't connect to orchestrator"
- Check URL is correct
- Verify orchestrator is running
- Try: `curl http://localhost:8080` to test

## 📞 Need Help?

1. Check `README.md` for detailed docs
2. Check `QUICKSTART.md` for quick solutions
3. Check `ORCHESTRATOR.md` for API issues
4. Check `PROJECT_STRUCTURE.md` for architecture

## 🎁 What You Get

A fully functional Phase 1 implementation with:

- Complete source code
- Build scripts
- Test orchestrator
- Full documentation
- Example configurations
- Production-ready installers

## 🚦 Next Actions

### If This Is Your First Time:

1. ✅ Run `.\scripts\setup.ps1`
2. ✅ Run `npm run tauri:dev`
3. ✅ See SEAD appear in your tray!

### If You Want To Distribute:

1. ✅ Customize icons (optional)
2. ✅ Build installer
3. ✅ Test on target platforms
4. ✅ Send to users with instructions

### If You Want To Build Phase 2:

1. ✅ Review current architecture
2. ✅ Design dashboard system
3. ✅ Plan task distribution
4. ✅ Implement security layer

---

## 🎉 Ready? Let's Go!

**Windows Users** (you!):
```powershell
.\scripts\setup.ps1
npm run tauri:dev
```

**macOS/Linux Users**:
```bash
./scripts/setup.sh
npm run tauri:dev
```

**🎊 Enjoy building with SEAD!**

---

*Have questions? All answers are in the documentation files!*

