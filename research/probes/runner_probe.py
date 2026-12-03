import json, os, pathlib, socket, subprocess, sys, time, urllib.request, tempfile, shutil
root = pathlib.Path(__file__).parent / "local-build"
root.mkdir(exist_ok=True)
results = []
with tempfile.TemporaryDirectory(dir=root) as tmp:
    project = pathlib.Path(tmp)
    (project / "index.php").write_text('<?php echo "devunison-php-fixture"; ?>', encoding="utf-8")
    (project / "index.html").write_text("devunison-python-fixture", encoding="utf-8")
    def run(name, args, marker):
        with socket.socket() as sock:
            sock.bind(("127.0.0.1", 0))
            port = sock.getsockname()[1]
        command = [str(arg).replace("{port}", str(port)) for arg in args]
        with (project / (name + ".log")).open("wb") as log:
            child = subprocess.Popen(command, cwd=project, stdout=log, stderr=subprocess.STDOUT, shell=False,
                                     env={**os.environ, "DEVUNISON_PROBE": "isolated"})
            try:
                body = ""
                for _ in range(30):
                    if child.poll() is not None:
                        raise RuntimeError("child exited before serving")
                    try:
                        with urllib.request.urlopen("http://127.0.0.1:" + str(port), timeout=1) as r:
                            body = r.read().decode()
                        break
                    except OSError:
                        time.sleep(0.2)
                assert marker in body
            finally:
                if child.poll() is None:
                    child.terminate()
                    try:
                        child.wait(timeout=5)
                    except subprocess.TimeoutExpired:
                        child.kill()
                        child.wait(timeout=5)
            assert child.poll() is not None
        results.append({"name": name, "status": "PASS", "checks": ["loopback served fixture", "owned child stopped"]})
    php = shutil.which("php")
    assert php, "PHP not found"
    run("php", [php, "-S", "127.0.0.1:{port}", "-t", project], "devunison-php-fixture")
    run("python", [sys.executable, "-m", "http.server", "{port}", "--bind", "127.0.0.1", "--directory", project], "devunison-python-fixture")
    venv = project / "venv"
    subprocess.run([sys.executable, "-m", "venv", "--without-pip", str(venv)], check=True, timeout=60)
    exe = venv / ("Scripts/python.exe" if os.name == "nt" else "bin/python")
    out = subprocess.check_output([str(exe), "-c", "import sys; print(sys.prefix != sys.base_prefix)"], text=True, timeout=10).strip()
    assert out == "True"
    results.append({"name":"python venv", "status":"PASS","checks":["isolated prefix; no pip or global install"]})
print(json.dumps({"platform":sys.platform,"results":results,"limitations":"trusted fixtures only; framework-specific dependency installation and process trees are not tested"}, indent=2))