# 🎨 SEAD Visual Overview

A visual guide to understanding the SEAD architecture.

## 🏗️ System Architecture

```
┌─────────────────────────────────────────────────────────────┐
│                         USER'S COMPUTER                      │
│  ┌────────────────────────────────────────────────────────┐ │
│  │                    SEAD APPLICATION                     │ │
│  │                                                          │ │
│  │  ┌─────────────┐         ┌──────────────────────────┐ │ │
│  │  │   SYSTEM    │◄────────┤   FRONTEND (React UI)   │ │ │
│  │  │    TRAY     │         │                          │ │ │
│  │  │   (Icon)    │         │  • Settings Panel        │ │ │
│  │  └─────────────┘         │  • Resource Sliders      │ │ │
│  │                          │  • Status Display        │ │ │
│  │                          └────────┬─────────────────┘ │ │
│  │                                   │ IPC (Tauri)       │ │
│  │  ┌──────────────────────────────┴─────────────────┐ │ │
│  │  │          BACKEND (Rust)                        │ │ │
│  │  │                                                 │ │ │
│  │  │  ┌──────────┐  ┌──────────┐  ┌─────────────┐ │ │ │
│  │  │  │  Config  │  │  System  │  │  Updater    │ │ │ │
│  │  │  │  Manager │  │   Info   │  │  Checker    │ │ │ │
│  │  │  └──────────┘  └──────────┘  └─────────────┘ │ │ │
│  │  │                                                 │ │ │
│  │  │  ┌───────────────────────────────────────────┐ │ │ │
│  │  │  │      Orchestrator API Client              │ │ │ │
│  │  │  │  • Registration                            │ │ │ │
│  │  │  │  • Heartbeat (every 60s)                   │ │ │ │
│  │  │  │  • Update checks (every 1hr)               │ │ │ │
│  │  │  └───────────────┬───────────────────────────┘ │ │ │
│  │  └──────────────────┼─────────────────────────────┘ │ │
│  └───────────────────────┼────────────────────────────┘ │
└──────────────────────────┼──────────────────────────────┘
                           │ HTTP/JSON
                           │
                    ┌──────▼──────┐
                    │  INTERNET   │
                    └──────┬──────┘
                           │
          ┌────────────────▼───────────────────┐
          │   YOUR ORCHESTRATOR SERVER         │
          │                                    │
          │  POST /api/nodes/register          │
          │  POST /api/nodes/ping              │
          │  POST /api/updates/check           │
          │                                    │
          │  ┌──────────────────────────────┐ │
          │  │   Connected Nodes Database   │ │
          │  │                              │ │
          │  │  Node 1: 4 cores, 8GB RAM   │ │
          │  │  Node 2: 2 cores, 4GB RAM   │ │
          │  │  Node 3: 8 cores, 16GB RAM  │ │
          │  └──────────────────────────────┘ │
          └────────────────────────────────────┘
```

## 📱 User Interface Flow

```
┌─────────────────────────────────────────────┐
│          System Tray (Always Visible)       │
│                                             │
│              🔷 SEAD Icon                   │
│                                             │
│         Click ──────────►                   │
└─────────────────────────────────────────────┘
                          │
                          ▼
┌─────────────────────────────────────────────┐
│          SEAD Settings Panel                │
├─────────────────────────────────────────────┤
│  SEAD Control Panel                         │
│  Self-Evolving Applet Daemon                │
├─────────────────────────────────────────────┤
│  Status: ● Connected                        │
│  Node ID: 550e8400-e29b-...                 │
│  Last Ping: 2024-10-18 15:30:22 UTC         │
├─────────────────────────────────────────────┤
│  Resource Allocation                        │
│                                             │
│  🖥️ CPU Cores           [======  ] 4 / 8    │
│  💾 Memory (RAM)        [====    ] 4.0 GB   │
│  🎮 GPU Usage           [===     ] 30%      │
├─────────────────────────────────────────────┤
│  System Settings                            │
│                                             │
│  ☑ Launch SEAD on system startup            │
│                                             │
│  Orchestrator URL:                          │
│  ┌────────────────────────────────────┐    │
│  │ http://your-server.com:8080        │    │
│  └────────────────────────────────────┘    │
├─────────────────────────────────────────────┤
│  SEAD v0.1.0          [Reset] [Save ✓]     │
└─────────────────────────────────────────────┘
```

## 🔄 Communication Flow

```
Application Startup
        │
        ▼
    Load Config
        │
        ├─ Config exists? ──NO──► Generate UUID
        │                         Save config
        ▼
    Initialize Tray
        │
        ▼
    Wait 5 seconds
        │
        ▼
    Register with Orchestrator ──► POST /api/nodes/register
        │                          {node_id, cpu_cores, memory_mb, ...}
        ▼
    ┌──────────────┐
    │  Ping Loop   │
    │              │
    │  Every 60s   │───────────► POST /api/nodes/ping
    │              │              {node_id}
    └──────────────┘
        │
        ▼
    ┌──────────────────┐
    │  Update Checker  │
    │                  │
    │  Every 1 hour    │───────► POST /api/updates/check
    │                  │          {current_version, os, arch}
    └──────────────────┘
        │
        ▼
    ┌──────────────────┐
    │  User Opens UI   │
    │                  │
    │  Click Tray ────►│  Show Window
    │  Adjust Slider ──►│  Update State
    │  Click Save ─────►│  Save Config
    │                  │  Register Node
    └──────────────────┘
```

## 🗂️ Data Flow

```
┌───────────────────────────────────────────┐
│         User Interaction (UI)             │
└───────────────┬───────────────────────────┘
                │ invoke('save_config', ...)
                ▼
┌───────────────────────────────────────────┐
│         Rust Backend Handler              │
│                                           │
│  1. Receive config from frontend          │
│  2. Validate data                         │
│  3. Update AppState                       │
│  4. Save to disk                          │
│  5. Update auto-start                     │
│  6. Call orchestrator                     │
└───────────────┬───────────────────────────┘
                │
        ┌───────┴───────┐
        ▼               ▼
┌─────────────┐   ┌──────────────┐
│  Local Disk │   │ Orchestrator │
│             │   │              │
│  config.json│   │  HTTP POST   │
│             │   │              │
│  Windows:   │   └──────────────┘
│  %APPDATA%\ │
│  sead\...   │
│             │
│  macOS:     │
│  ~/Library/ │
│  App...     │
│             │
│  Linux:     │
│  ~/.config/ │
│  sead/...   │
└─────────────┘
```

## 📦 Build & Distribution Flow

```
Development
    │
    ├─ npm run tauri:dev
    │     │
    │     ├─ Start Vite dev server (port 1420)
    │     ├─ Compile Rust backend
    │     ├─ Launch app window
    │     └─ Hot reload enabled
    │
Production
    │
    ├─ npm run tauri:build
    │     │
    │     ├─ Build optimized frontend (Vite)
    │     ├─ Compile Rust in release mode
    │     ├─ Bundle with Tauri
    │     └─ Create platform installers
    │
    └─ Output:
          │
          ├─ Windows: .msi installer (10-15 MB)
          ├─ macOS:   .dmg, .app (15-20 MB)
          └─ Linux:   .deb, .AppImage (15-20 MB)
```

## 🎯 Resource Allocation Visualization

```
User's Computer:
┌────────────────────────────────────────────┐
│  Total: 8 CPU Cores                        │
│  ┌──┬──┬──┬──┬──┬──┬──┬──┐                │
│  │██│██│██│██│  │  │  │  │  Allocated: 4  │
│  └──┴──┴──┴──┴──┴──┴──┴──┘  Available: 4  │
└────────────────────────────────────────────┘

┌────────────────────────────────────────────┐
│  Total: 16GB RAM                           │
│  ┌────────────────────────────────┐        │
│  │████████████████                │ 8GB    │
│  └────────────────────────────────┘        │
│  Allocated: 8GB      Available: 8GB        │
└────────────────────────────────────────────┘

┌────────────────────────────────────────────┐
│  GPU Usage: 50%                            │
│  ┌────────────────────────────────┐        │
│  │████████████████                │ 50%    │
│  └────────────────────────────────┘        │
└────────────────────────────────────────────┘
```

## 🔐 Security Model (Phase 1)

```
┌────────────────────────────────────────────┐
│              SEAD Node                     │
│                                            │
│  Config stored locally (JSON)              │
│  No passwords or sensitive data            │
│                                            │
└──────────────┬─────────────────────────────┘
               │
               │ HTTP (unencrypted)
               │ OK for trusted networks
               ▼
┌────────────────────────────────────────────┐
│          Private Network                   │
│          Orchestrator                      │
│                                            │
│  Phase 2 will add:                         │
│  • HTTPS/TLS encryption                    │
│  • API key authentication                  │
│  • Certificate pinning                     │
│  • Signed updates                          │
└────────────────────────────────────────────┘
```

## 📊 Performance Profile

```
Time     CPU Usage      Memory Usage
  │         │              │
  │         │              │
  │      │  │              ├─────────── Idle: ~40MB
  │      │  │              │
  │      │  │              │
  │   ┌──┴──┴──┐           ├─────────── Active: +10-20MB
  │   │        │           │
  │   │ Task   │           │
  │   │ Running│           │
  │   └────────┘           │
  │      │                 │
  │      ▼ <1%             ▼
  │   Idle State        Stable
  │
  └──────────────────────────────►
     Startup  Running   Task   Idle

Startup: ~1 second
Idle CPU: <0.5%
Idle RAM: 30-50MB
Disk: 10-20MB installed
```

## 🌍 Network Topology

```
                ┌──────────────────┐
                │  Orchestrator    │
                │  your-server.com │
                └────────┬─────────┘
                         │
         ┌───────────────┼───────────────┐
         │               │               │
    ┌────▼────┐    ┌────▼────┐    ┌────▼────┐
    │ Node 1  │    │ Node 2  │    │ Node 3  │
    │ (Alice) │    │  (Bob)  │    │ (Carol) │
    │         │    │         │    │         │
    │ 4 cores │    │ 2 cores │    │ 8 cores │
    │ 8GB RAM │    │ 4GB RAM │    │ 16GB RAM│
    └─────────┘    └─────────┘    └─────────┘
    
    Each node:
    • Registers on startup
    • Pings every 60 seconds
    • Checks updates hourly
    • Waits for tasks (Phase 2)
```

## 🎮 State Machine

```
                    ┌──────────┐
         ┌──────────┤  START   │
         │          └──────────┘
         │                │
         │                ▼
         │          ┌──────────┐
         │          │  INIT    │───► Load Config
         │          └──────────┘
         │                │
         │                ▼
         │          ┌──────────┐
         ├─────────►│  IDLE    │◄──┐
         │          └──────────┘   │
         │                │        │
         │                ├────────┘ (Default state)
         │                │
         │                ├────────► Ping Timer (60s)
         │                │
         │                ├────────► Update Timer (1hr)
         │                │
         │                ├────────► User Opens UI
         │                │
         │                ▼
         │          ┌──────────┐
         │          │ UI_OPEN  │
         │          └──────────┘
         │                │
         │                ├────────► User Edits
         │                │
         │                ├────────► User Saves
         │                │
         │                ▼
         │          ┌──────────┐
         └──────────┤ SHUTDOWN │◄──── User Quits
                    └──────────┘
```

## 📈 Future: Phase 2 Architecture

```
┌─────────────────────────────────────────────┐
│              SEAD Node (Phase 2)            │
│                                             │
│  ┌────────────────────────────────────┐    │
│  │     Dynamic Dashboard System       │    │
│  │  ┌──────┐ ┌──────┐ ┌──────┐       │    │
│  │  │Module│ │Module│ │Module│ ....  │    │
│  │  │  A   │ │  B   │ │  C   │       │    │
│  │  └──────┘ └──────┘ └──────┘       │    │
│  └────────────────────────────────────┘    │
│                                             │
│  ┌────────────────────────────────────┐    │
│  │      Task Execution Engine         │    │
│  │  • Compute tasks                   │    │
│  │  • Video processing                │    │
│  │  • Data analysis                   │    │
│  │  • Custom workloads                │    │
│  └────────────────────────────────────┘    │
└─────────────────────────────────────────────┘
```

---

## 🎨 Color Guide

In the actual UI:

- 🟢 **Green**: Connected, Active, Success
- 🔴 **Red**: Disconnected, Error
- 🟡 **Yellow**: Connecting, Warning
- 🔵 **Blue**: Information, Links
- ⚪ **White**: Text, Primary content
- ⚫ **Dark**: Backgrounds

---

This visual guide helps understand how all pieces fit together! 🎉

