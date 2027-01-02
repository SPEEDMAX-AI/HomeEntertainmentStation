"""R2: play one remote-library item; record plan url, session, mpv url, disk deltas."""
import json, os, subprocess, sys, time, urllib.request, urllib.error

BASE = "http://127.0.0.1:8787"
kind = sys.argv[1]
out = sys.argv[2]
os.makedirs(out, exist_ok=True)

def get(path):
    with urllib.request.urlopen(BASE + path, timeout=15) as r:
        return r.status, json.loads(r.read().decode())

def post(path, body):
    req = urllib.request.Request(BASE + path, data=json.dumps(body).encode(), headers={"Content-Type": "application/json"}, method="POST")
    try:
        with urllib.request.urlopen(req, timeout=30) as r:
            raw = r.read().decode()
            return r.status, (json.loads(raw) if raw else None)
    except urllib.error.HTTPError as e:
        return e.code, e.read().decode()[:500]

def disk_snapshot(paths):
    out = {}
    for p in paths:
        cnt = size = 0
        for root, dirs, files in os.walk(p):
            for f in files:
                fp = os.path.join(root, f)
                try:
                    st = os.stat(fp)
                except OSError:
                    continue
                cnt += 1
                size += st.st_size
        out[p] = {"files": cnt, "bytes": size}
    return out

DATA = os.path.expanduser("~/.local/share/hes")
MEDIA = os.path.expanduser("~/hes-fixtures/media")
paths = [MEDIA, DATA]

# pick the first remote movie in home
st, home = get("/v1/home")
items = [it for r in home["rows"] for it in r["items"]]
remote = [it for it in items if it.get("sourceId") == kind and it.get("kind") == "movie"]
print("remote movies on home:", [(it["title"], it["id"], it.get("runnable")) for it in remote])
target = next((it for it in remote if it["title"] == "Sintel"), remote[0])
print("picked:", target["title"], target["id"])

before = disk_snapshot(paths)
json.dump(before, open(os.path.join(out, "disk-before.json"), "w"), indent=2)

t0 = time.time()
st, plan = post("/v1/action-plans", {"itemId": target["id"], "action": "play"})
t_plan = time.time() - t0
json.dump({"status": st, "plan": plan, "ms": round(t_plan * 1000)}, open(os.path.join(out, "action-plan.json"), "w"), ensure_ascii=False, indent=2)
print("plan status:", st, "in", round(t_plan * 1000), "ms")
if isinstance(plan, dict):
    print("plan keys:", list(plan)[:12])
    print("plan:", json.dumps(plan, ensure_ascii=False)[:1500])

sess = []
for i in range(6):
    time.sleep(0.7)
    s_st, s = get("/v1/sessions")
    sess.append({"t": round(time.time() - t0, 2), "sessions": s.get("sessions", [])})
    if s.get("sessions"):
        break
mpv = subprocess.run(["pgrep", "-a", "mpv"], capture_output=True, text=True).stdout
json.dump({"samples": sess, "mpv": mpv}, open(os.path.join(out, "sessions.json"), "w"), ensure_ascii=False, indent=2)
print("sessions:", json.dumps(sess[-1], ensure_ascii=False)[:600])
print("mpv:", mpv.strip()[:600])

time.sleep(4)
mpv2 = subprocess.run(["pgrep", "-a", "mpv"], capture_output=True, text=True).stdout
s_st, s2 = get("/v1/sessions")
json.dump({"mpv_after4s": mpv2, "sessions_after4s": s2}, open(os.path.join(out, "sessions-after-4s.json"), "w"), ensure_ascii=False, indent=2)
print("after 4s sessions:", json.dumps(s2, ensure_ascii=False)[:400])

# stop: hub control op=stop
target_session = None
for sample in sess:
    if sample["sessions"]:
        target_session = sample["sessions"][0]["sessionId"]
        break
if target_session:
    st_stop, body = post(f"/v1/sessions/{target_session}/control", {"op": "stop"})
    print("stop:", st_stop, body)
    time.sleep(1.5)
s3_st, s3 = get("/v1/sessions")
mpv3 = subprocess.run(["pgrep", "-a", "mpv"], capture_output=True, text=True).stdout
json.dump({"sessions_after_stop": s3, "mpv_after_stop": mpv3}, open(os.path.join(out, "after-stop.json"), "w"), ensure_ascii=False, indent=2)
print("after stop sessions:", json.dumps(s3, ensure_ascii=False)[:300], "mpv:", mpv3.strip()[:200])

after = disk_snapshot(paths)
json.dump(after, open(os.path.join(out, "disk-after.json"), "w"), indent=2)
delta = {p: {"files": after[p]["files"] - before[p]["files"], "bytes": after[p]["bytes"] - before[p]["bytes"]} for p in paths}
json.dump({"delta": delta, "plan_ms": round(t_plan * 1000), "session_id": target_session}, open(os.path.join(out, "timing.json"), "w"), indent=2)
print("disk delta:", json.dumps(delta))
