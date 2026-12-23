import { readdir, readFile, stat } from "node:fs/promises";
import { join, relative } from "node:path";
import { spawnSync } from "node:child_process";

const apkRoot = new URL("../android/app/build/outputs/apk/", import.meta.url).pathname;
const runtimeModelsRoot = new URL("../android/app/build/runtime-models/", import.meta.url).pathname;
const budgetPath = new URL("../android/model-budget.json", import.meta.url);

async function walk(dir, found = []) {
  let entries;
  try {
    entries = await readdir(dir, { withFileTypes: true });
  } catch {
    return found;
  }
  for (const entry of entries) {
    const path = join(dir, entry.name);
    if (entry.isDirectory()) await walk(path, found);
    else if (entry.isFile()) found.push(path);
  }
  return found;
}

function apkUncompressedBytes(apkPath) {
  const result = spawnSync("unzip", ["-l", apkPath], { encoding: "utf8" });
  if (result.status !== 0) throw new Error(result.stderr || "unzip -l failed");
  let total = 0;
  for (const line of result.stdout.split(/\\r?\\n/)) {
    const match = line.match(/^\s*(\d+)\s+\d{4}-\d{2}-\d{2}\s+\d{2}:\d{2}(?::\d{2})?\s+/);
    if (match) total += Number(match[1]);
  }
  return total;
}

const budget = JSON.parse(await readFile(budgetPath, "utf8"));
const limitBytes = budget.limit_bytes;
const apkFiles = (await walk(apkRoot)).filter(path => path.endsWith(".apk"));
if (apkFiles.length === 0) {
  console.error("SIZE AUDIT FAILED: no APK artifact found.");
  process.exit(1);
}

let apkExpandedBytes = 0;
for (const apk of apkFiles) {
  const compressed = (await stat(apk)).size;
  const expanded = apkUncompressedBytes(apk);
  apkExpandedBytes += expanded;
  console.log(`APK ${relative(process.cwd(), apk)}: ${compressed} compressed bytes; ${expanded} uncompressed bytes`);
}

if (apkExpandedBytes <= 0) {
  console.error("SIZE AUDIT FAILED: could not read expanded APK contents; refusing a false pass.");
  process.exit(1);
}

const plannedBytes = budget.plannedModelAssets
  .filter(asset => asset.status === "candidate" || asset.status === "selected")
  .reduce((sum, asset) => sum + asset.bytes, 0);

const downloadedFiles = await walk(runtimeModelsRoot);
let downloadedBytes = 0;
for (const file of downloadedFiles) downloadedBytes += (await stat(file)).size;

const total = apkExpandedBytes + Math.max(plannedBytes, downloadedBytes);
console.log(`APK expanded: ${apkExpandedBytes} bytes`);
console.log(`Model reservation: ${plannedBytes} bytes; downloaded model files: ${downloadedBytes} bytes`);
console.log(`Budget total (APK expanded + greater of planned/downloaded models): ${total} / ${limitBytes} bytes (${(total / 1024 / 1024).toFixed(2)} / 300 MiB)`);

if (total >= limitBytes) {
  console.error("SIZE AUDIT FAILED: reserved/installed footprint must remain strictly below 300 MiB.");
  process.exit(1);
}
console.log("SIZE AUDIT PASSED: expanded APK plus model reservation is below 300 MiB.");
