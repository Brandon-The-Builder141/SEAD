# Test Orchestrator

A simple Flask-based orchestrator server for testing SEAD nodes.

## Setup

```bash
# Install dependencies
pip install -r requirements.txt

# Run server
python server.py
```

The server will start on `http://localhost:8080`

## Testing

Point your SEAD client to `http://localhost:8080` in the settings.

## Viewing Connected Nodes

Open `http://localhost:8080/api/nodes` in your browser to see all connected nodes.

