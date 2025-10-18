# SEAD Orchestrator API Specification

This document describes the API that your orchestrator server needs to implement to work with SEAD nodes.

## Base URL

Configure this in each SEAD instance. Example: `http://your-orchestrator.com:8080`

## Authentication

For Phase 1, authentication is optional. Future phases will implement:
- API key authentication
- JWT tokens
- mTLS for production environments

## Endpoints

### 1. Node Registration

**Endpoint**: `POST /api/nodes/register`

**Description**: Called when a SEAD node starts up or when settings are saved.

**Request Headers**:
```
Content-Type: application/json
```

**Request Body**:
```json
{
  "node_id": "550e8400-e29b-41d4-a716-446655440000",
  "cpu_cores": 4,
  "memory_mb": 8192,
  "gpu_percentage": 50,
  "os": "windows",
  "arch": "x86_64"
}
```

**Response**: `200 OK`
```json
{
  "status": "registered",
  "message": "Node registered successfully"
}
```

**Error Responses**:
- `400 Bad Request`: Invalid request body
- `500 Internal Server Error`: Server error

---

### 2. Node Heartbeat

**Endpoint**: `POST /api/nodes/ping`

**Description**: Called every 60 seconds to indicate the node is still active.

**Request Body**:
```json
{
  "node_id": "550e8400-e29b-41d4-a716-446655440000"
}
```

**Response**: `200 OK`
```json
{
  "status": "ok",
  "tasks": []
}
```

**Future Enhancement**: The `tasks` array can contain task assignments for the node.

---

### 3. Update Check

**Endpoint**: `POST /api/updates/check`

**Description**: Called every hour to check for SEAD updates.

**Request Body**:
```json
{
  "current_version": "0.1.0",
  "os": "windows",
  "arch": "x86_64"
}
```

**Response - Update Available**: `200 OK`
```json
{
  "available": true,
  "version": "0.2.0",
  "download_url": "https://cdn.example.com/sead-0.2.0-windows.msi",
  "message": "New version available with improved performance",
  "release_notes": "https://example.com/release-notes/0.2.0"
}
```

**Response - No Update**: `200 OK`
```json
{
  "available": false,
  "message": "You have the latest version"
}
```

---

## Example Orchestrator (Python/Flask)

Here's a minimal orchestrator implementation:

```python
from flask import Flask, request, jsonify
from datetime import datetime

app = Flask(__name__)
nodes = {}

@app.route('/api/nodes/register', methods=['POST'])
def register_node():
    data = request.json
    node_id = data.get('node_id')
    
    nodes[node_id] = {
        'node_id': node_id,
        'cpu_cores': data.get('cpu_cores'),
        'memory_mb': data.get('memory_mb'),
        'gpu_percentage': data.get('gpu_percentage'),
        'os': data.get('os'),
        'arch': data.get('arch'),
        'registered_at': datetime.utcnow().isoformat(),
        'last_ping': datetime.utcnow().isoformat()
    }
    
    print(f"Node registered: {node_id}")
    return jsonify({'status': 'registered', 'message': 'Node registered successfully'})

@app.route('/api/nodes/ping', methods=['POST'])
def ping_node():
    data = request.json
    node_id = data.get('node_id')
    
    if node_id in nodes:
        nodes[node_id]['last_ping'] = datetime.utcnow().isoformat()
    
    return jsonify({'status': 'ok', 'tasks': []})

@app.route('/api/updates/check', methods=['POST'])
def check_updates():
    # For now, always return no updates
    return jsonify({
        'available': False,
        'message': 'You have the latest version'
    })

@app.route('/api/nodes', methods=['GET'])
def list_nodes():
    return jsonify({'nodes': list(nodes.values())})

if __name__ == '__main__':
    app.run(host='0.0.0.0', port=8080, debug=True)
```

**Run with**:
```bash
pip install flask
python orchestrator.py
```

---

## Example Orchestrator (Node.js/Express)

```javascript
const express = require('express');
const app = express();

app.use(express.json());

const nodes = new Map();

app.post('/api/nodes/register', (req, res) => {
    const { node_id, cpu_cores, memory_mb, gpu_percentage, os, arch } = req.body;
    
    nodes.set(node_id, {
        node_id,
        cpu_cores,
        memory_mb,
        gpu_percentage,
        os,
        arch,
        registered_at: new Date().toISOString(),
        last_ping: new Date().toISOString()
    });
    
    console.log(`Node registered: ${node_id}`);
    res.json({ status: 'registered', message: 'Node registered successfully' });
});

app.post('/api/nodes/ping', (req, res) => {
    const { node_id } = req.body;
    
    if (nodes.has(node_id)) {
        const node = nodes.get(node_id);
        node.last_ping = new Date().toISOString();
        nodes.set(node_id, node);
    }
    
    res.json({ status: 'ok', tasks: [] });
});

app.post('/api/updates/check', (req, res) => {
    res.json({
        available: false,
        message: 'You have the latest version'
    });
});

app.get('/api/nodes', (req, res) => {
    res.json({ nodes: Array.from(nodes.values()) });
});

const PORT = 8080;
app.listen(PORT, '0.0.0.0', () => {
    console.log(`Orchestrator running on port ${PORT}`);
});
```

**Run with**:
```bash
npm install express
node orchestrator.js
```

---

## Phase 2 Extensions

In Phase 2, the orchestrator will support:

### Dashboard Activation
```json
POST /api/dashboard/check
Response: {
  "available": true,
  "dashboard_url": "https://cdn.example.com/dashboard-v1.js"
}
```

### Task Distribution
```json
POST /api/nodes/ping
Response: {
  "status": "ok",
  "tasks": [
    {
      "task_id": "task-123",
      "type": "compute",
      "payload": {...}
    }
  ]
}
```

---

## Testing

Use curl to test endpoints:

```bash
# Register a node
curl -X POST http://localhost:8080/api/nodes/register \
  -H "Content-Type: application/json" \
  -d '{"node_id":"test-node","cpu_cores":4,"memory_mb":8192,"gpu_percentage":0,"os":"windows","arch":"x86_64"}'

# Send ping
curl -X POST http://localhost:8080/api/nodes/ping \
  -H "Content-Type: application/json" \
  -d '{"node_id":"test-node"}'

# Check updates
curl -X POST http://localhost:8080/api/updates/check \
  -H "Content-Type: application/json" \
  -d '{"current_version":"0.1.0","os":"windows","arch":"x86_64"}'
```

