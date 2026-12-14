import { readFile, writeFile } from "node:fs/promises";
const root = new URL("../", import.meta.url);
const { current } = JSON.parse(await readFile(new URL("website/src/release.json", root), "utf8"));
const urls = new Set(current.assets.map(asset => asset.url));
const nsis = current.assets.find(asset => /^MultiHear_.*_x64-setup\.exe$/.test(asset.name));
if (!nsis || !/^v\d+\.\d+\.\d+(?:-[\w.-]+)?$/.test(current.tag)) throw Error("Invalid release snapshot");
for (const name of ["README.md", "README.tr.md", "docs/FAQ.md", "docs/FAQ.tr.md"]) {
  const file = new URL(name, root);
  const input = await readFile(file, "utf8");
  const output = input.replace(/https:\/\/github\.com\/HEYBIRTS\/MultiHear\/releases\/(tag|download)\/v[\w.-]+(?:\/([\w.-]+))?/g, (_, type, asset) => {
    if (type === "tag") return current.url;
    const filename = /^MultiHear_.*_x64-setup\.exe$/.test(asset) ? nsis.name : asset;
    const url = "https://github.com/HEYBIRTS/MultiHear/releases/download/" + current.tag + "/" + filename;
    if (!urls.has(url)) throw Error("Missing asset " + filename);
    return url;
  });
  if (input !== output) await writeFile(file, output);
}
console.log("Download links verified against", current.tag);
