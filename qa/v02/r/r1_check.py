import json, os, sys, urllib.request, urllib.error
BASE = "http://127.0.0.1:8787"

def get(path, timeout=15):
    with urllib.request.urlopen(BASE + path, timeout=timeout) as r:
        return r.status, r.read()

def emby(url, path, token=None, method="GET", body=None):
    base = 'MediaBrowser Client="hes-qa", Device="vm", DeviceId="hes-qa", Version="1.0.0"'
    headers = {"Accept": "application/json", "Authorization": f'{base}, Token="{token}"' if token else base}
    data = None
    if body is not None:
        data = json.dumps(body).encode()
        headers["Content-Type"] = "application/json"
    req = urllib.request.Request(url + path, data=data, headers=headers, method=method)
    with urllib.request.urlopen(req, timeout=30) as r:
        return r.status, json.loads(r.read().decode() or "{}")

def emby_token(url, user, pw):
    st, j = emby(url, "/Users/AuthenticateByName", method="POST", body={"Username": user, "Pw": pw})
    return j["AccessToken"], j["User"]["Id"]

kind = sys.argv[1] if len(sys.argv) > 1 else "emby"
out = sys.argv[2] or "/home/arch/evidence-v02/r/R1-" + kind
url = "http://127.0.0.1:8096" if kind == "emby" else "http://127.0.0.1:8097"
user = os.environ["EMBY_ADMIN_USER" if kind == "emby" else "JELLYFIN_ADMIN_USER"]
pw = os.environ["EMBY_ADMIN_PASSWORD" if kind == "emby" else "JELLYFIN_ADMIN_PASSWORD"]

st, raw = get("/v1/sources")
sources_text = raw.decode()
sources = json.loads(sources_text)
st, raw_home = get("/v1/home")
home_text = raw_home.decode()
home = json.loads(home_text)

report = {}
report["sources_status"] = st
report["source_entry"] = [s for s in sources["sources"] if s["kind"] == kind]
# secrets: search raw bodies for the credential values
secrets = [user, pw]
report["secrets_in_sources_body"] = any(v and v in sources_text for v in secrets)
report["secrets_in_home_body"] = any(v and v in home_text for v in secrets)
report["credential_keys_in_sources_body"] = sorted({k for k in ("token", "password", "apiKey", "username") if f'"{k}"' in sources_text})

# rows and items
rows = home.get("rows", [])
report["rows"] = [{"id": r.get("id"), "title": r.get("title"), "kind": r.get("kind"), "items": len(r.get("items", [])), "total": r.get("total"), "viewAll": bool(r.get("viewAll"))} for r in rows]
items = [it for r in rows for it in r.get("items", [])]
report["home_item_count"] = len(items)
report["source_ids"] = sorted({it.get("sourceId") for it in items if it.get("sourceId")})
remote_items = [it for it in items if it.get("sourceId") in ("emby", "jellyfin")]
report["remote_items_shown"] = len(remote_items)
report["remote_kinds"] = {}
for it in remote_items:
    report["remote_kinds"][it.get("kind")] = report["remote_kinds"].get(it.get("kind"), 0) + 1
posters = [(it.get("title"), (it.get("artwork") or {}).get("poster")) for it in remote_items]
report["remote_posters"] = posters[:6]
report["remote_posters_total"] = sum(1 for _, p in posters if p)
report["remote_posters_none"] = [t for t, p in posters if not p]
report["poster_hosts"] = sorted({p.split("/v1/remote/")[0] if p and "/v1/remote/" in p else ("OTHER:" + str(p)[:60]) for _, p in posters if p})

# proxy reachability: fetch up to 3 posters
fetched = []
for title, p in posters:
    if p and len(fetched) < 3:
        try:
            with urllib.request.urlopen(p, timeout=15) as r:
                fetched.append({"title": title, "url": p, "status": r.status, "ctype": r.headers.get("Content-Type"), "bytes": len(r.read())})
        except Exception as e:
            fetched.append({"title": title, "url": p, "error": str(e)})
report["poster_fetch"] = fetched

# remote server counts + progress for Sintel
tok, uid = emby_token(url, user, pw)
st2, counts = emby(url, "/Items/Counts", token=tok)
report["remote_counts"] = {k: counts.get(k) for k in ("MovieCount", "SeriesCount", "EpisodeCount", "AudioCount", "MusicAlbumCount", "PhotoCount", "BoxSetCount", "BookCount")}
st3, listing = emby(url, f"/Users/{uid}/Items?Recursive=true&Fields=UserData,MediaSources,MediaSourceId&IncludeItemTypes=Movie,Audio,Photo,MusicAlbum", token=tok)
report["remote_total_record_count"] = listing.get("TotalRecordCount")
if kind == "emby":
    sintel = [it for it in listing.get("Items", []) if it.get("Name") == "Sintel"]
    report["sintel_remote"] = [{"Id": it.get("Id"), "Name": it.get("Name"), "UserData": it.get("UserData")} for it in sintel]
# home progress for Sintel
sintel_home = [it for it in items if it.get("title") == "Sintel" and it.get("sourceId") == kind]
report["sintel_home"] = [{"id": it.get("id"), "progress": it.get("progress"), "userState": it.get("userState")} for it in sintel_home]

os.makedirs(out, exist_ok=True)
json.dump(sources, open(os.path.join(out, "sources.json"), "w"), ensure_ascii=False, indent=2)
json.dump(home, open(os.path.join(out, "home.json"), "w"), ensure_ascii=False, indent=2)
json.dump(report, open(os.path.join(out, "check.json"), "w"), ensure_ascii=False, indent=2)
print(json.dumps(report, ensure_ascii=False, indent=2)[:5000])
