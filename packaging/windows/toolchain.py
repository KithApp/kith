import hashlib
import json
import pathlib
import sys
import urllib.request
import zipfile

CHANNEL = "https://aka.ms/vs/17/release/channel"
SHADER_TOOLS = "Windows SDK for Windows Store Apps Tools-x86_en-us.msi"
RUNTIME_PREFIX = "Microsoft.VC."
RUNTIME_SUFFIX = ".CRT.Redist.X64.base"


def download(url):
    with urllib.request.urlopen(url, timeout=120) as response:
        return response.read()


def version(package):
    return [int(part) for part in package["version"].split(".")]


def name(payload):
    return payload["fileName"].replace("\\", "/").rsplit("/", 1)[-1]


def save(payload, directory):
    data = download(payload["url"])
    if hashlib.sha256(data).hexdigest() != payload["sha256"].lower():
        sys.exit(f"checksum mismatch for {name(payload)}")
    path = directory / name(payload)
    path.write_bytes(data)
    return path


output = pathlib.Path(sys.argv[1])
sdk = output / "sdk"
runtime = output / "runtime"
sdk.mkdir(parents=True, exist_ok=True)
runtime.mkdir(parents=True, exist_ok=True)

channel = json.loads(download(CHANNEL))
manifest = next(item for item in channel["channelItems"] if item["type"] == "Manifest")
packages = json.loads(download(manifest["payloads"][0]["url"]))["packages"]

kits = [package for package in packages if package["id"].startswith("Win11SDK_10")]
payloads = max(kits, key=version)["payloads"]
tools = save(next(payload for payload in payloads if name(payload) == SHADER_TOOLS), sdk)
tools = tools.rename(sdk / "tools.msi")
for payload in payloads:
    if name(payload).endswith(".cab") and name(payload).encode() in tools.read_bytes():
        save(payload, sdk)

libraries = [
    package
    for package in packages
    if package["id"].startswith(RUNTIME_PREFIX) and package["id"].endswith(RUNTIME_SUFFIX)
]
archive = save(max(libraries, key=version)["payloads"][0], output)
with zipfile.ZipFile(archive) as files:
    for entry in files.namelist():
        if ".CRT/" in entry and entry.lower().endswith(".dll"):
            (runtime / entry.rsplit("/", 1)[-1]).write_bytes(files.read(entry))
archive.unlink()
