"""R4: remote progress is read-only (v0.2 never writes back to the media server)."""
import json, os, subprocess, sys, time, urllib.request, urllib.error

BASE = "http://127.0.0.1:8787"
kind = sys.argv[1]
url = "http://127.0.0.1:8096" if kind == "emby" else "http://127.0.0.1:8097"
user = os.environ["EMBY_ADMIN_USER" if kind == "emby" else "JELLYFIN_ADMIN_USER"]
pw = os.environ["EMBY_ADMIN_PASSWORD" if kind == "emby" else "JELLYFIN_ADMIN_PASSWORD"]
out = sys.argv[2]
os.makedirs(out, exist_ok=True)
BASE_HDR = 'MediaBrowser Client="hes-qa", Device="vm", DeviceId="hes-qa", Version="1.0.0"'

def srv(path, token=None, method="GET", body=None):
    headers = {"Accept": "application/json", "Authorization": f'{BASE_HDR}, Token="{token}"' if token else BASE_HDR}
    data = None
    if body is not None:
        data = json.dumps(body).encode()
        headers["Content-Type"] = "application/json"
    req = urllib.request.Request(url + path, data=data, headers=headers, method=method)
    with urllib.request.urlopen(req, timeout=30) as r:
        return json.loads(r.read().decode() or "{}")

def hub(path, body=None, method="GET"):
    req = urllib.request.Request(BASE + path, data=(json.dumps(body).encode() if body is not None else None),
                                 headers={"Content-Type": "application/json"}, method=method)
    try:
        with urllib.request.urlopen(req, timeout=30) as r:
            raw = r.read().decode()
            return r.status, (json.loads(raw) if raw else None)
    except urllib.error.HTTPError as e:
        return e.code, e.read().decode()[:300]

tok = srv("/Users/AuthenticateByName", method="POST", body={"Username": user, "Pw": pw})
token, uid = tok["AccessToken"], tok["User"]["Id"]

def srv_items():
    j = srv(f"/Users/{uid}/Items?Recursive=true&Fields=UserData,MediaSources&IncludeItemTypes=Movie,Audio,Photo,MusicAlbum", token=token)
    rows = []
    for it in j.get("Items", []):
        ud = it.get("UserData") or {}
        rows.append({"Id": it.get("Id"), "Name": it.get("Name"), "Type": it.get("Type"),
                     "PlaybackPositionTicks": ud.get("PlaybackPositionTicks"), "Played": ud.get("Played")})
    return j.get("TotalRecordCount"), rows

before_total, before = srv_items()
json.dump({"total": before_total, "items": before}, open(os.path.join(out, f"{kind}-before.json"), "w"), ensure_ascii=False, indent=2)
sintel_before = next((r for r in before if r["Name"] == "Sintel"), None)
print("before:", sintel_before, "nonzero:", [(r["Name"], r["PlaybackPositionTicks"]) for r in before if (r["PlaybackPositionTicks"] or 0) > 0])

# home progress
st, home = hub("/v1/home")
items = [it for r in home["rows"] for it in r["items"]]
sintel_home = next((it for it in items if it["title"] == "Sintel" and it.get("sourceId") == kind), None)
print("home Sintel:", json.dumps(sintel_home, ensure_ascii=False)[:300] if sintel_home else None)
json.dump(home, open(os.path.join(out, "home.json"), "w"), ensure_ascii=False, indent=2)
json.dump({"sintel_progress": (sintel_home or {}).get("progress")}, open(os.path.join(out, "home-sintel-progress.json"), "w"), indent=2)

# play for a few seconds then stop
st, plan = hub("/v1/action-plans", {"itemId": sintel_home["id"], "action": "play"}, "POST")
print("plan:", st)
sid = None
if st == 200:
    sid = plan["session"]["sessionId"]
    time.sleep(1.5)
    # probe the proxy stream while it plays
    try:
        req = urllib.request.Request(BASE + f"/v1/media/{sid}/stream", headers={"Range": "bytes=0-1023"})
        with urllib.request.urlopen(req, timeout=20) as r:
            body = r.read()
            probe = {"status": r.status, "ctype": r.headers.get("Content-Type"), "content-range": r.headers.get("Content-Range"), "bytes": len(body)}
    except Exception as e:
        probe = {"error": str(e)}
    print("stream probe:", probe)
    json.dump(probe, open(os.path.join(out, "stream-probe.json"), "w"), indent=2)
    time.sleep(4)
    s_st, sess = hub("/v1/sessions")
    print("playing sessions:", json.dumps(sess, ensure_ascii=False)[:300])
    json.dump(sess, open(os.path.join(out, "sessions-during-play.json"), "w"), ensure_ascii=False, indent=2)
    code, _ = hub(f"/v1/sessions/{sid}/control", {"op": "stop"}, "POST")
    print("stop:", code)
    time.sleep(1.5)
    st, sess2 = hub("/v1/sessions")
    print("after stop sessions:", json.dumps(sess2, ensure_ascii=False)[:200])
    mpv = subprocess.run(["pgrep", "-a", "mpv"], capture_output=True, text=True).stdout
    print("mpv:", mpv[:200])

after_total, after = srv_items()
json.dump({"total": after_total, "items": after}, open(os.path.join(out, f"{kind}-after.json"), "w"), ensure_ascii=False, indent=2)
sintel_after = next((r for r in after if r["Name"] == "Sintel"), None)
print("after:", sintel_after)
cmp = {"sintel_before": sintel_before, "sintel_after": sintel_after,
       "changed": sintel_before != sintel_after,
       "nonzero_after": [(r["Name"], r["PlaybackPositionTicks"]) for r in after if (r["PlaybackPositionTicks"] or 0) > 0],
       "total_before": before_total, "total_after": after_total}
json.dump(cmp, open(os.path.join(out, "compare.json"), "w"), ensure_ascii=False, indent=2)
print("compare:", json.dumps(cmp, ensure_ascii=False))
