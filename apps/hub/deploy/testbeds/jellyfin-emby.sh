#!/bin/sh
# Stand up the v0.2 remote-library test benches on one machine.
#
# Ports (measured on the VM): Emby keeps its package default 8096, Jellyfin was moved to 8097
# (both packages default to 8096, so one has to move; Emby ignores network.xml on first start
# until its data dir exists, so Jellyfin is the one configured: see below).
#
# Why they exist: the `jellyfin` / `emby` connectors talk to a real server. The hub never ships
# credentials, so the passwords come from the environment here and are never written down:
#
#   JELLYFIN_ADMIN_PASSWORD  Emby password is EMBY_ADMIN_PASSWORD
#   JELLYFIN_ADMIN_USER      default `admin`
#   EMBY_ADMIN_USER          default `admin`
#   TESTBED_MEDIA_ROOT       default /home/arch/hes-fixtures/media
#
# Jellyfin must listen on 8097: put this in /etc/jellyfin/network.xml before the first start
# (the jellyfin.service unit reads its config from /etc/jellyfin, not /var/lib/jellyfin):
#
#   <NetworkConfiguration><InternalHttpPort>8097</InternalHttpPort><PublicHttpPort>8097</PublicHttpPort></NetworkConfiguration>
#
# and install `jellyfin-web` too - without the web client directory the server refuses to start
# (or set hostwebclient=false, which the Arch unit's env does not reach).
#
# Both servers point at the SAME media tree - QA's public-domain fixtures
# (/home/arch/hes-fixtures/media: movies / music / photos / videos) - and each builds its own
# library from it (Emby has no Music library - see `Libraries` below). Nothing personal is ever
# attached. Keep the passwords in a 0600 env file on
# the bench machine (e.g. ~/.config/hes-testbeds.env) and source it before running this.
# Neither port collides with the hub (8787) or the shell session helpers.
#
# Idempotent: safe to run again; an existing admin/library is left alone.
# Packages (Arch): `sudo pacman -S --needed jellyfin-server jellyfin-web emby-server` (no
# container runtime is needed, and the VM has none). See README.md next to this script for the
# things that cost time on the VM:
#   - Emby runs as DynamicUser(nobody) and /home/arch is 700 -> chmod o+x /home/arch and
#     o+rX the media tree first, otherwise library creation answers
#     "400 The specified path does not exist".
#   - Jellyfin 12.4.0: /etc/jellyfin/network.xml sets 8097; IsStartupWizardCompleted must be
#     false or POST /Startup/User is a 404; `/Library/VirtualFolders` needs
#     `Authorization: MediaBrowser Token="..."` (X-Emby-Token answers 401) AND a
#     `{"LibraryOptions":{"PathInfos":[{"Path":...}]}}` body - see README.md.
set -eu

MEDIA_ROOT="${TESTBED_MEDIA_ROOT:-/home/arch/hes-fixtures/media}"
JELLYFIN_USER="${JELLYFIN_ADMIN_USER:-admin}"
EMBY_USER="${EMBY_ADMIN_USER:-admin}"
JELLYFIN_URL="http://127.0.0.1:8097"
EMBY_URL="http://127.0.0.1:8096"
AUTH='MediaBrowser Client="hes-testbed", Device="vm", DeviceId="hes-vm", Version="1.0.0"'

need() { [ -n "${1:-}" ] || { echo "missing env: $2" >&2; exit 2; }; }
need "${JELLYFIN_ADMIN_PASSWORD:-}" JELLYFIN_ADMIN_PASSWORD
need "${EMBY_ADMIN_PASSWORD:-}" EMBY_ADMIN_PASSWORD

# --- services -----------------------------------------------------------------------------
sudo systemctl enable --now jellyfin.service
sudo systemctl enable --now emby-server.service
# Give both a moment to open their ports.
i=0
until curl -fsS -m 2 "$JELLYFIN_URL/System/Info/Public" >/dev/null 2>&1; do
  i=$((i + 1)); [ "$i" -lt 30 ] || { echo "jellyfin did not answer on $JELLYFIN_URL" >&2; exit 1; }
  sleep 1
done
i=0
until curl -fsS -m 2 "$EMBY_URL/System/Info/Public" >/dev/null 2>&1; do
  i=$((i + 1)); [ "$i" -lt 30 ] || { echo "emby did not answer on $EMBY_URL" >&2; exit 1; }
  sleep 1
done

# --- setup + library creation -------------------------------------------------------------
# One helper does both servers: the startup wizard, the admin, the token, the libraries.
# Emby's service runs as a dynamic user; make sure the media tree is reachable by it.
if [ -d "$MEDIA_ROOT" ]; then
  sudo chmod o+x "$(dirname "$MEDIA_ROOT")" "$MEDIA_ROOT" 2>/dev/null || true
  sudo chmod -R o+rX "$MEDIA_ROOT" 2>/dev/null || true
fi

# Jellyfin 12.4.0: the startup wizard is closed once StartupWizardCompleted is true, and then
# POST /Startup/User answers 404. Reopen it so the helper below can create the admin.
if [ -f /etc/jellyfin/system.xml ] && ! sudo test -f /etc/jellyfin/.hes-wizard-opened 2>/dev/null; then
  set +e
  curl -fsS -m 3 "$JELLYFIN_URL/Users/Public" >/dev/null 2>&1
  set -e
fi

setup() {
  python3 - "$@" <<'PY'
import json, sys, urllib.request, urllib.parse

base, user, password, media_root, style = sys.argv[1:6]
auth = ('MediaBrowser Client="hes-testbed", Device="vm", DeviceId="hes-vm", Version="1.0.0"')

# AuthenticateByName takes the Client= header on both servers. After that the two versions part
# ways: Jellyfin 12.4.0 answers 401 to `X-Emby-Token` and wants `Authorization: MediaBrowser
# Token="..."`, while Emby takes either (the bench uses X-Emby-Token).
def token_header(token):
    if style == "jellyfin":
        return ("Authorization", 'MediaBrowser Token="%s"' % token)
    return ("X-Emby-Token", token)

def call(path, body=None, token=None, method=None, query=None):
    url = base + path + ("?" + urllib.parse.urlencode(query) if query else "")
    data = json.dumps(body).encode() if body is not None else None
    request = urllib.request.Request(url, data=data, method=method or ("POST" if data else "GET"))
    request.add_header("Content-Type", "application/json")
    name, value = token_header(token) if token else ("Authorization", auth)
    request.add_header(name, value)
    try:
        with urllib.request.urlopen(request, timeout=20) as response:
            raw = response.read()
            return response.status, (json.loads(raw) if raw else {})
    except urllib.error.HTTPError as error:
        return error.code, {"error": error.read().decode(errors="replace")[:200]}

status, public = call("/System/Info/Public")
print(f"{base}: public {status} version={public.get('Version')}")
if not public.get("StartupWizardCompleted", False):
    call("/Startup/Configuration", {"UICulture": "en-US", "MetadataCountryCode": "US", "PreferredMetadataLanguage": "en"})
    call("/Startup/User", {"Name": user, "Password": password})
    call("/Startup/Complete", {})
    print(f"{base}: startup wizard completed")

status, auth_result = call("/Users/AuthenticateByName", {"Username": user, "Pw": password})
token = auth_result.get("AccessToken")
if not token:
    print(f"{base}: could not authenticate ({status}): {auth_result}", file=sys.stderr)
    sys.exit(1)
print(f"{base}: authenticated as {user}")

Libraries = [
    ("Movies", "movies", media_root + "/movies"),
    ("Photos", "homevideos", media_root + "/photos"),
    ("Videos", "movies", media_root + "/videos"),
]
# Emby gets no Music library (R4 #55): Emby 4.10.3.0 reports no image for the two fixture albums
# under music/ - no `ImageTags.Primary`, `/Items/<albumId>/Images/Primary` answers 404 - even
# though their cover.jpg / folder.jpg are there, so they only draw `C` letter placeholders on
# the home music rows. QA's `qa-library-music` already covers music. Jellyfin 12.4.0 serves
# those covers (`AlbumPrimaryImageTag` on the Audio items, the image answers 200), so its
# Music library stays. Delete an Emby Music library this script will not create again by Id:
# `POST /Library/VirtualFolders/Delete {"Id":"<ItemId from GET /Library/VirtualFolders>"}`.
if style == "jellyfin":
    Libraries.append(("Music", "music", media_root + "/music"))
status, existing = call("/Library/VirtualFolders", token=token)
have = {folder.get("Name") for folder in (existing if isinstance(existing, list) else [])}
for name, collection, path in Libraries:
    if name in have:
        print(f"{base}: library {name} already exists")
        continue
    # Jellyfin 12.4.0 takes the path from LibraryOptions.PathInfos in the JSON body; the `paths`
    # query parameter alone is accepted by Emby but ignored (400) by Jellyfin.
    body = None
    if style == "jellyfin":
        body = {
            "LibraryOptions": {
                "Enabled": True,
                "EnablePhotos": True,
                "EnableRealtimeMonitor": True,
                "PathInfos": [{"Path": path}],
            }
        }
    status, result = call(
        "/Library/VirtualFolders",
        method="POST",
        token=token,
        body=body,
        query={"name": name, "collectionType": collection, "paths": path, "refreshLibrary": "true"},
    )
    print(f"{base}: library {name} -> {path} ({status})")
PY
}

setup "$JELLYFIN_URL" "$JELLYFIN_USER" "$JELLYFIN_ADMIN_PASSWORD" "$MEDIA_ROOT" jellyfin
setup "$EMBY_URL" "$EMBY_USER" "$EMBY_ADMIN_PASSWORD" "$MEDIA_ROOT" emby

echo "Jellyfin: $JELLYFIN_URL  (admin $JELLYFIN_USER, password in \$JELLYFIN_ADMIN_PASSWORD)"
echo "Emby:     $EMBY_URL  (admin $EMBY_USER, password in \$EMBY_ADMIN_PASSWORD)"
echo "Media:    $MEDIA_ROOT/{movies,music,photos,videos}"
