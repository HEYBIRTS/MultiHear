import { writeFile, readFile } from "node:fs/promises";
const file = new URL("../src/release.json", import.meta.url);
const endpoint =
  "https://api.github.com/repos/HEYBIRTS/MultiHear/releases?per_page=30";
const existing = JSON.parse(await readFile(file, "utf8"));
try {
  const response = await fetch(endpoint, { signal: AbortSignal.timeout(7000) });
  if (!response.ok) throw new Error("HTTP " + response.status);
  const list = await response.json();
  const validAsset = (asset, tag) =>
    typeof asset?.browser_download_url === "string" &&
    asset.state === "uploaded" &&
    Number.isSafeInteger(asset.size) &&
    asset.size > 0 &&
    /^[A-Za-z0-9._-]+$/.test(asset.name) &&
    asset.browser_download_url ===
      "https://github.com/HEYBIRTS/MultiHear/releases/download/" +
        tag +
        "/" +
        asset.name;
  const releases = list
    .filter(
      (r) =>
        !r.draft &&
        /^v\d+\.\d+\.\d+(?:-[\w.-]+)?$/.test(r.tag_name) &&
        (r.prerelease || !r.tag_name.includes("-")) &&
        r.assets.some(
          (a) =>
            validAsset(a, r.tag_name) &&
            /^MultiHear[ .]Setup\.exe$/i.test(a.name),
        ),
    )
    .sort((a, b) => {
      const [av, ap] = a.tag_name.slice(1).split("-", 2);
      const [bv, bp] = b.tag_name.slice(1).split("-", 2);
      return (
        bv.localeCompare(av, "en", { numeric: true }) ||
        Number(!bp) - Number(!ap) ||
        (bp || "").localeCompare(ap || "", "en", { numeric: true })
      );
    });
  if (!releases.length) throw new Error("No public product releases");
  const pick = (r) =>
    r
      ? {
          tag: r.tag_name,
          beta: r.prerelease,
          url:
            "https://github.com/HEYBIRTS/MultiHear/releases/tag/" + r.tag_name,
          assets: r.assets
            .filter((a) => validAsset(a, r.tag_name))
            .map((a) => ({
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
