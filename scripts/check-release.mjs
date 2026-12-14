import { readFileSync } from "node:fs";
import assert from "node:assert/strict";
const read = (file) => readFileSync(file, "utf8");
const json = (file) => JSON.parse(read(file));
const version = json("apps/desktop/package.json").version;
const config = json("apps/desktop/src-tauri/tauri.conf.json");
assert.equal(config.version, version);
assert.equal(json("apps/desktop/package-lock.json").packages[""].version, version);
assert.equal(read("Cargo.toml").match(/^version = "(.+)"$/m)[1], version);
assert.equal(config.plugins.updater.pubkey, read("apps/desktop/src-tauri/updater.pub").trim());
assert.equal(config.plugins.updater.requireSignedVersion, true);
assert.ok(read("docs/release-notes/" + version + ".md").includes(version));
for (const name of ["logo-dark","logo-light","symbol","app-icon","tray-icon","favicon"]) {
  const svg = read("brand/svg/multihear-" + name + ".svg");
  assert.ok(svg.includes("<path") && !/<image|<script|data:|<text/i.test(svg));
}
assert.deepEqual(readFileSync("brand/multihear.ico"), readFileSync("apps/desktop/src-tauri/icons/icon.ico"));
assert.equal(readFileSync("apps/desktop/src-tauri/icons/tray.rgba").length, 4096);
assert.equal(read("apps/desktop/public/multihear.svg").trim(), read("brand/svg/multihear-app-icon.svg").trim());
console.log("Brand and version verified", version);
