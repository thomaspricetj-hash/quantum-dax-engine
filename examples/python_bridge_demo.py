# python_bridge_demo.py
# Minimal Python server to accept Quantum-DAX requests.

from flask import Flask, request, jsonify

app = Flask(__name__)

@app.route("/qiskit", methods=["POST"])
def qiskit_run():
    data = request.json
    depth = data.get("depth")
    return jsonify({
        "success": True,
        "raw_data": [0.25, 0.75],
        "notes": f"Qiskit simulated run depth={depth}"
    })

@app.route("/cirq", methods=["POST"])
def cirq_run():
    data = request.json
    depth = data.get("depth")
    return jsonify({
        "success": True,
        "raw_data": [0.33, 0.67],
        "notes": f"Cirq simulated run depth={depth}"
    })

app.run(port=5000)
