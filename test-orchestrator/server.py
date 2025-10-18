#!/usr/bin/env python3
"""
Simple SEAD Orchestrator Server
For testing SEAD node connections
"""

from flask import Flask, request, jsonify
from flask_cors import CORS
from datetime import datetime
import json

app = Flask(__name__)
CORS(app)

# In-memory storage
nodes = {}

def log_request(endpoint, data):
    timestamp = datetime.utcnow().strftime("%Y-%m-%d %H:%M:%S UTC")
    print(f"[{timestamp}] {endpoint}")
    print(f"  Data: {json.dumps(data, indent=2)}")
    print()

@app.route('/api/nodes/register', methods=['POST'])
def register_node():
    data = request.json
    node_id = data.get('node_id')
    
    log_request('POST /api/nodes/register', data)
    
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
    
    print(f"✅ Node registered: {node_id}")
    print(f"   Total nodes: {len(nodes)}\n")
    
    return jsonify({
        'status': 'registered',
        'message': 'Node registered successfully'
    })

@app.route('/api/nodes/ping', methods=['POST'])
def ping_node():
    data = request.json
    node_id = data.get('node_id')
    
    if node_id in nodes:
        nodes[node_id]['last_ping'] = datetime.utcnow().isoformat()
        print(f"💚 Ping from: {node_id}")
    else:
        print(f"⚠️  Unknown node ping: {node_id}")
    
    return jsonify({
        'status': 'ok',
        'tasks': []
    })

@app.route('/api/updates/check', methods=['POST'])
def check_updates():
    data = request.json
    log_request('POST /api/updates/check', data)
    
    # For now, always return no updates
    # In production, check version and return update info
    return jsonify({
        'available': False,
        'message': 'You have the latest version'
    })

@app.route('/api/nodes', methods=['GET'])
def list_nodes():
    """Dashboard endpoint to view all registered nodes"""
    return jsonify({
        'nodes': list(nodes.values()),
        'total': len(nodes)
    })

@app.route('/', methods=['GET'])
def index():
    return f"""
    <html>
    <head><title>SEAD Orchestrator</title></head>
    <body style="font-family: sans-serif; max-width: 800px; margin: 50px auto;">
        <h1>🔧 SEAD Orchestrator</h1>
        <p>Status: <strong style="color: green;">Running</strong></p>
        <p>Connected Nodes: <strong>{len(nodes)}</strong></p>
        <hr>
        <h2>Endpoints:</h2>
        <ul>
            <li>POST /api/nodes/register - Register a new node</li>
            <li>POST /api/nodes/ping - Heartbeat from node</li>
            <li>POST /api/updates/check - Check for updates</li>
            <li>GET /api/nodes - List all nodes</li>
        </ul>
        <hr>
        <p><a href="/api/nodes">View Active Nodes →</a></p>
    </body>
    </html>
    """

if __name__ == '__main__':
    print("=" * 60)
    print("  SEAD Orchestrator Server")
    print("=" * 60)
    print()
    print("🚀 Starting server on http://0.0.0.0:8080")
    print("📡 Waiting for SEAD nodes to connect...")
    print()
    print("Endpoints:")
    print("  • POST /api/nodes/register")
    print("  • POST /api/nodes/ping")
    print("  • POST /api/updates/check")
    print("  • GET  /api/nodes")
    print()
    print("=" * 60)
    print()
    
    app.run(host='0.0.0.0', port=8080, debug=True)

