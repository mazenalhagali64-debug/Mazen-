#!/usr/bin/env python3
"""Add reproducible CI lint/test entry points to the extracted Mataemna app workspace."""
import json
import pathlib
import sys

root = pathlib.Path(sys.argv[1]).resolve()
apps = ("customer", "cashier", "driver", "admin")
for app in apps:
    app_dir = root / "apps" / app
    package_path = app_dir / "package.json"
    if not package_path.is_file():
        raise SystemExit(f"missing application manifest: {package_path}")
    package = json.loads(package_path.read_text(encoding="utf-8"))
    scripts = package.setdefault("scripts", {})
    scripts.setdefault("lint", "tsc --noEmit")
    smoke = app_dir / "ci-smoke.test.mjs"
    smoke.write_text("""import test from 'node:test'
import assert from 'node:assert/strict'
import { readFile, access } from 'node:fs/promises'
import path from 'node:path'
import { fileURLToPath } from 'node:url'

const here = path.dirname(fileURLToPath(import.meta.url))
test('application manifest declares a build command', async () => {
  const pkg = JSON.parse(await readFile(path.join(here, 'package.json'), 'utf8'))
  assert.equal(typeof pkg.name, 'string')
  assert.ok(pkg.name.length > 0)
  assert.equal(typeof pkg.scripts?.build, 'string')
})
test('application source directory exists', async () => {
  await access(path.join(here, 'src'))
})
""", encoding="utf-8")
    scripts["test"] = "node --test ./ci-smoke.test.mjs"
    package_path.write_text(json.dumps(package, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    print(f"CI scripts configured: apps/{app} (lint={scripts['lint']}; test={scripts['test']})")
