"""R5/R4: Jellyfin progress is read-only (v0.2 never writes back)."""
import json, os, subprocess, sys, time, urllib.request, urllib.error
BASE = "http://127.0.0.1:8787"
URL = "http://127.0.0.1:8097"
user = os.environ["JELLYFIN_ADMIN_USER"]; pw = os.environ["JELLYFIN_ADMIN_PASSWORD"]
out = sys.argv[1]; os.makedirs(out, exist_ok=True)
HDR = 'MediaBrowser Client="hes-qa", Device="vm", DeviceId="hes-qa", Version="1.0.0"'

def srv(path, token=None, method="GET", body=None):
    h = {"Accept": "application/json", "Authorization": f'{HDR}, Token="{token}"' if token else HDR}
    data = None
    if body is not None:
        data = json.dumps(body).encode(); h["Content-Type"] = "application/json"
    req = urllib.request.Request(URL + path, data=data, headers=h, method=method)
    with urllib.request.urlopen(req, timeout=30) as r:
        return json.loads(r.read().decode() or "{}")

def hub(path, body=None, method="GET"):
    req = urllib.request.Request(BASE + path, data=(json.dumps(body).encode() if body is not None else None),
                                 headers={"Content-Type": "application/json"}, method=method)
    try:
        with urllib.request.urlopen(req, timeout=30) as r:
            raw = r.read().decode(); return r.status, (json.loads(raw) if raw else None)
    except urllib.error.HTTPError as e:
        return e.code, e.read().decode()[:300]

tok = srv("/Users/AuthenticateByName", method="POST", body={"Username": user, "Pw": pw})
token, uid = tok["AccessToken"], tok["User"]["Id"]

def items():
    j = srv(f"/Users/{uid}/Items?Recursive=true&Fields=UserData&IncludeItemTypes=Movie,Audio,Photo,MusicAlbum", token=token)
    return j.get("TotalRecordCount"), [{"Id": it.get("Id"), "Name": it.get("Name"), "Type": it.get("Type"),
        "PlaybackPositionTicks": (it.get("UserData") or {}).get("PlaybackPositionTicks"),
        "Played": (it.get("UserData") or {}).get("Played")} for it in j.get("Items", [])]

tb, before = items()
json.dump({"total": tb, "items": before}, open(os.path.join(out, "jellyfin-before.json"), "w"), ensure_ascii=False, indent=2)
sintel_b = next((r for r in before if r["Name"] == "Sintel"), None)
print("jellyfin Sintel before:", sintel_b)
print("nonzero before:", [(r["Name"], r["PlaybackPositionTicks"]) for r in before if (r["PlaybackPositionTicks"] or 0) > 0])

st, found = hub("/v1/search?q=Sintel")
item = next(it for it in found["items"] if it["sourceId"] == "jellyfin" and it["title"] == "Sintel")
print("hub jellyfin Sintel:", item["id"], "progress:", item.get("progress"))
json.dump(item, open(os.path.join(out, "home-sintel-jellyfin.json"), "w"), ensure_ascii=False, indent=2)

st, plan = hub("/v1/action-plans", {"itemId": item["id"], "action": "play"}, "POST")
print("plan:", st)
sid = plan["session"]["sessionId"]
time.sleep(1.5)
try:
    req = urllib.request.Request(BASE + f"/v1/media/{sid}/stream", headers={"Range": "bytes=0-1023"})
    with urllib.request.urlopen(req, timeout=20) as r:
        probe = {"status": r.status, "ctype": r.headers.get("Content-Type"), "content-range": r.headers.get("Content-Range"), "bytes": len(r.read())}
except Exception as e:
    probe = {"error": str(e)}
print("stream probe:", probe); json.dump(probe, open(os.path.join(out, "stream-probe.json"), "w"), indent=2)
time.sleep(4)
st, sess = hub("/v1/sessions"); print("playing:", json.dumps(sess, ensure_ascii=False)[:240])
json.dump(sess, open(os.path.join(out, "sessions-during-play.json"), "w"), ensure_ascii=False, indent=2)
code, _ = hub(f"/v1/sessions/{sid}/control", {"op": "stop"}, "POST")
print("stop:", code); time.sleep(1.5)
st, sess2 = hub("/v1/sessions"); print("after stop:", json.dumps(sess2, ensure_ascii=False)[:160])
print("mpv:", subprocess.run(["pgrep", "-a", "mpv"], capture_output=True, text=True).stdout[:160])

ta, after = items()
json.dump({"total": ta, "items": after}, open(os.path.join(out, "jellyfin-after.json"), "w"), ensure_ascii=False, indent=2)
sintel_a = next((r for r in after if r["Name"] == "Sintel"), None)
cmp = {"sintel_before": sintel_b, "sintel_after": sintel_a, "changed": sintel_b != sintel_a,
       "nonzero_after": [(r["Name"], r["PlaybackPositionTicks"]) for r in after if (r["PlaybackPositionTicks"] or 0) > 0],
       "total_before": tb, "total_after": ta}
print("compare:", json.dumps(cmp, ensure_ascii=False))
json.dump(cmp, open(os.path.join(out, "compare.json"), "w"), ensure_ascii=False, indent=2)
