import { useState, useEffect } from "react";
import { invoke } from "@tauri-apps/api/tauri";
import { Activity, Cpu, HardDrive, Settings } from "lucide-react";

interface NodeConfig {
  node_id: string;
  orchestrator_url: string;
  cpu_cores: number;
  memory_mb: number;
  gpu_percentage: number;
  auto_start: boolean;
}

interface NodeStatus {
  connected: boolean;
  last_ping: string;
}

function App() {
  const [config, setConfig] = useState<NodeConfig>({
    node_id: "",
    orchestrator_url: "http://localhost:8080",
    cpu_cores: 2,
    memory_mb: 2048,
    gpu_percentage: 0,
    auto_start: true,
  });

  const [status, setStatus] = useState<NodeStatus>({
    connected: false,
    last_ping: "Never",
  });

  const [maxCores, setMaxCores] = useState(4);
  const [maxMemory, setMaxMemory] = useState(8192);

  useEffect(() => {
    loadConfig();
    loadSystemInfo();
    checkConnection();
  }, []);

  const loadConfig = async () => {
    try {
      const loadedConfig = await invoke<NodeConfig>("get_config");
      setConfig(loadedConfig);
    } catch (error) {
      console.error("Failed to load config:", error);
    }
  };

  const loadSystemInfo = async () => {
    try {
      const info = await invoke<{ cpu_cores: number; total_memory_mb: number }>(
        "get_system_info"
      );
      setMaxCores(info.cpu_cores);
      setMaxMemory(info.total_memory_mb);
    } catch (error) {
      console.error("Failed to load system info:", error);
    }
  };

  const checkConnection = async () => {
    try {
      const nodeStatus = await invoke<NodeStatus>("check_connection");
      setStatus(nodeStatus);
    } catch (error) {
      console.error("Failed to check connection:", error);
    }
  };

  const saveConfig = async () => {
    try {
      await invoke("save_config", { config });
      await invoke("register_node");
      await checkConnection();
      alert("Settings saved successfully!");
    } catch (error) {
      console.error("Failed to save config:", error);
      alert("Failed to save settings: " + error);
    }
  };

  const updateConfig = (updates: Partial<NodeConfig>) => {
    setConfig({ ...config, ...updates });
  };

  const getStatusText = () => {
    if (status.connected) return "Connected";
    if (status.last_ping !== "Never") return "Disconnected";
    return "Connecting...";
  };

  const getStatusClass = () => {
    if (status.connected) return "connected";
    if (status.last_ping !== "Never") return "disconnected";
    return "connecting";
  };

  return (
    <div className="app-container">
      <div className="header">
        <h1>SEAD Control Panel</h1>
        <p className="subtitle">Self-Evolving Applet Daemon</p>
      </div>

      <div className="content">
        {/* Status Card */}
        <div className="status-card">
          <div className="status-header">
            <div className={`status-indicator ${getStatusClass()}`}></div>
            <span className="status-text">{getStatusText()}</span>
          </div>
          <div className="node-id">Node ID: {config.node_id || "Generating..."}</div>
          {status.last_ping !== "Never" && (
            <div className="node-id">Last Ping: {status.last_ping}</div>
          )}
        </div>

        {/* Resource Allocation */}
        <div className="settings-section">
          <h2>
            <Activity size={18} style={{ display: "inline", marginRight: 8 }} />
            Resource Allocation
          </h2>

          <div className="setting-item">
            <div className="setting-label">
              <span>
                <Cpu size={16} style={{ display: "inline", marginRight: 6 }} />
                CPU Cores
              </span>
              <span className="setting-value">
                {config.cpu_cores} / {maxCores}
              </span>
            </div>
            <input
              type="range"
              min="1"
              max={maxCores}
              value={config.cpu_cores}
              onChange={(e) =>
                updateConfig({ cpu_cores: parseInt(e.target.value) })
              }
            />
          </div>

          <div className="setting-item">
            <div className="setting-label">
              <span>
                <HardDrive size={16} style={{ display: "inline", marginRight: 6 }} />
                Memory (RAM)
              </span>
              <span className="setting-value">
                {(config.memory_mb / 1024).toFixed(1)} GB
              </span>
            </div>
            <input
              type="range"
              min="512"
              max={maxMemory}
              step="512"
              value={config.memory_mb}
              onChange={(e) =>
                updateConfig({ memory_mb: parseInt(e.target.value) })
              }
            />
          </div>

          <div className="setting-item">
            <div className="setting-label">
              <span>
                <Settings size={16} style={{ display: "inline", marginRight: 6 }} />
                GPU Usage
              </span>
              <span className="setting-value">{config.gpu_percentage}%</span>
            </div>
            <input
              type="range"
              min="0"
              max="100"
              step="10"
              value={config.gpu_percentage}
              onChange={(e) =>
                updateConfig({ gpu_percentage: parseInt(e.target.value) })
              }
            />
          </div>
        </div>

        {/* System Settings */}
        <div className="settings-section">
          <h2>System Settings</h2>

          <div className="checkbox-item">
            <input
              type="checkbox"
              id="autostart"
              checked={config.auto_start}
              onChange={(e) => updateConfig({ auto_start: e.target.checked })}
            />
            <label htmlFor="autostart">Launch SEAD on system startup</label>
          </div>

          <div className="orchestrator-input">
            <label style={{ fontSize: 14, display: "block", marginBottom: 8 }}>
              Orchestrator URL
            </label>
            <input
              type="text"
              value={config.orchestrator_url}
              onChange={(e) =>
                updateConfig({ orchestrator_url: e.target.value })
              }
              placeholder="http://orchestrator.example.com"
            />
          </div>
        </div>
      </div>

      <div className="footer">
        <span className="version-info">SEAD v0.1.0 - Phase 1</span>
        <div style={{ display: "flex", gap: 12 }}>
          <button className="btn btn-secondary" onClick={loadConfig}>
            Reset
          </button>
          <button className="btn btn-primary" onClick={saveConfig}>
            Save Settings
          </button>
        </div>
      </div>
    </div>
  );
}

export default App;

