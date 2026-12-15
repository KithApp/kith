const RELEASES = "https://api.github.com/repos/alessiodam/kith/releases";

// GitHub's own "latest" link skips prereleases, so it is empty until the first stable version.
async function newestAssets() {
  const response = await fetch(RELEASES);
  if (!response.ok) throw new Error(`GitHub answered with ${response.status}`);
  const releases = await response.json();
  const newest = releases.find((release) => !release.prerelease) ?? releases[0];
  return newest?.assets ?? [];
}

// The links keep pointing to the release page when GitHub can't be asked.
document$.subscribe(async () => {
  const links = document.querySelectorAll("a[data-asset]");
  if (links.length === 0) return;
  const assets = await newestAssets().catch(() => []);
  for (const link of links) {
    const asset = assets.find(({ name }) => name.endsWith(link.dataset.asset));
    if (asset) link.href = asset.browser_download_url;
  }
});
