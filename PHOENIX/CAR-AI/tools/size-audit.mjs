import { readdir, stat } from "node:fs/promises";
import { join, relative } from "node:path";

const root = new URL("../android/app/build/outputs/apk/", import.meta.url);
const limitBytes = 300 * 1024 * 1024;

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
    else if (entry.isFile() && entry.name.endsWith(".apk")) {
      const info = await stat(path);
      found.push({ path, bytes: info.size });
    }
  }
  return found;
}

const files = await walk(root.pathname);
if (files.length === 0) {
  console.error("SIZE AUDIT FAILED: no APK artifact found.");
  process.exit(1);
}

let total = 0;
for (const file of files) {
  total += file.bytes;
  console.log(`${relative(process.cwd(), file.path)}: ${file.bytes} bytes (${(file.bytes / 1024 / 1024).toFixed(2)} MiB)`);
}
console.log(`Total APK bytes: ${total} / ${limitBytes} (${(total / 1024 / 1024).toFixed(2)} / 300 MiB)`);
if (total >= limitBytes) {
  console.error("SIZE AUDIT FAILED: APK artifacts must remain strictly below 300 MiB.");
  process.exit(1);
}
console.log("SIZE AUDIT PASSED: APK artifacts are below 300 MiB.");
