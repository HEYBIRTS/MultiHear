import { writeFile, readFile } from "node:fs/promises";
const file = new URL("../src/release.json", import.meta.url);
const endpoint =
  "https://api.github.com/repos/HEYBIRTS/MultiHear/releases?per_page=30";
const existing = JSON.parse(await readFile(file, "utf8"));
try {
  const response = await fetch(endpoint, { signal: AbortSignal.timeout(7000) });
  if (!response.ok) throw new Error("HTTP " + response.status);
  const list = await response.json();
  const validAsset = (asset) =>
    typeof asset?.browser_download_url === "string" &&
    asset.browser_download_url.startsWith(
      "https://github.com/HEYBIRTS/MultiHear/releases/download/",
    );
  const releases = list
    .filter(
      (r) =>
        !r.draft &&
        /^v\d+\.\d+\.\d+(?:-[\w.-]+)?$/.test(r.tag_name) &&
        r.assets.some(
          (a) => validAsset(a) && /^MultiHear[ .]Setup\.exe$/i.test(a.name),
        ),
    )
    .sort((a, b) => new Date(b.published_at) - new Date(a.published_at));
  if (!releases.length) throw new Error("No public product releases");
  const pick = (r) =>
    r
      ? {
          tag: r.tag_name,
          beta: r.prerelease,
          url:
            "https://github.com/HEYBIRTS/MultiHear/releases/tag/" + r.tag_name,
          assets: r.assets.filter(validAsset).map((a) => ({
            name: a.name,
            url: a.browser_download_url,
            bytes: a.size,
          })),
        }
      : null;
  const result = {
    current: pick(releases[0]),
    stable: pick(releases.find((r) => !r.prerelease)),
  };
  if (JSON.stringify(existing) !== JSON.stringify(result))
    await writeFile(file, JSON.stringify(result, null, 2) + "\n");
  console.log("Release data: " + result.current.tag);
} catch (error) {
  console.warn(
    "Using verified release snapshot: " +
      existing.current.tag +
      " (" +
      error.message +
      ")",
  );
}
