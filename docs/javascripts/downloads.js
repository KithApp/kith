const RELEASES = "https://api.github.com/repos/alessiodam/kith/releases";
const INSTALL = "curl -fsSL https://kith.alessiodam.dev/install.sh | sh";
const CHANNELS = [
  { id: "stable", name: "Stable", hint: "Finished versions, best for most people." },
  { id: "rc", name: "Release candidate", hint: "Almost finished versions, to try new things early." },
  { id: "dev", name: "Dev", hint: "Every change as soon as it is made. Things can break." },
];

let known;
let chosen;

function channelOf(release) {
  if (!release.prerelease) return "stable";
  return release.tag_name === "dev" ? "dev" : "rc";
}

async function newestPerChannel() {
  const response = await fetch(RELEASES);
  if (!response.ok) throw new Error(`GitHub answered with ${response.status}`);
  const newest = {};
  for (const release of await response.json()) newest[channelOf(release)] ??= release;
  return newest;
}

function describe({ hint }, release) {
  if (!release) return "There is no version yet.";
  const newest = release.assets.map(({ updated_at }) => updated_at).sort().at(-1);
  const made = new Date(newest ?? release.published_at);
  return `${hint} ${release.name}, ${made.toLocaleDateString("en-GB", { dateStyle: "medium" })}.`;
}

function choice(channel, release, show) {
  const label = document.createElement("label");
  const input = document.createElement("input");
  input.type = "radio";
  input.name = "channel";
  input.checked = channel.id === chosen;
  input.disabled = !release;
  input.addEventListener("change", () => show(channel.id));
  const name = document.createElement("strong");
  name.textContent = channel.name;
  const hint = document.createElement("small");
  hint.textContent = describe(channel, release);
  label.append(input, name, hint);
  return label;
}

function point(release) {
  for (const link of document.querySelectorAll("a[data-asset]")) {
    const asset = release.assets.find(({ name }) => name.endsWith(link.dataset.asset));
    link.href = asset?.browser_download_url ?? release.html_url;
  }
  for (const code of document.querySelectorAll("pre code")) {
    if (code.textContent.startsWith(INSTALL)) {
      code.textContent = chosen === "stable" ? INSTALL : `${INSTALL} -s -- ${chosen}`;
    }
  }
}

// The links keep pointing to the release page when GitHub can't be asked.
document$.subscribe(async () => {
  const places = document.querySelectorAll("[data-channels]");
  if (places.length === 0) return;
  known ??= newestPerChannel();
  const newest = await known.catch(() => {
    known = undefined;
    return {};
  });
  chosen ??= CHANNELS.find(({ id }) => newest[id])?.id;
  if (!chosen) return;
  const show = (id) => {
    chosen = id;
    point(newest[id]);
  };
  for (const place of places) {
    place.replaceChildren(...CHANNELS.map((channel) => choice(channel, newest[channel.id], show)));
  }
  show(chosen);
});
