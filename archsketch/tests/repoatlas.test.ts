import * as assert from 'assert';
import * as fs from 'fs';
import * as os from 'os';
import * as path from 'path';
import { scanRepository } from '../src/scanner';
import { buildRepoGraph } from '../src/parser';
import { generateArchitectureMarkdown } from '../src/generators/markdown';
import { generateInteractiveHtml } from '../src/generators/html';
import { findCycles } from '../src/cycles';

function createTempRepo(): string {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'repoatlas-test-'));
  fs.mkdirSync(path.join(dir, 'src'));
  fs.writeFileSync(
    path.join(dir, 'src', 'index.ts'),
    `import { helper } from './utils';\nconsole.log(helper());\n`,
    'utf-8'
  );
  fs.writeFileSync(
    path.join(dir, 'src', 'utils.ts'),
    `export function helper() { return 42; }\n`,
    'utf-8'
  );
  fs.writeFileSync(
    path.join(dir, 'main.py'),
    `import os\nfrom src.utils import helper\n`,
    'utf-8'
  );
  return dir;
}

const tempDir = createTempRepo();
try {
  const files = scanRepository(tempDir);
  assert.strictEqual(files.length, 3, 'Should scan 3 source files');

  const graph = buildRepoGraph(tempDir, files);
  assert.strictEqual(graph.totalFiles, 3);
  assert.strictEqual(graph.edges.length, 1, 'Should resolve TS relative import');
  assert.strictEqual(graph.edges[0].from, 'src/index.ts');
  assert.strictEqual(graph.edges[0].to, 'src/utils.ts');

  const md = generateArchitectureMarkdown(graph);
  assert.ok(md.includes('```mermaid'), 'Markdown should include Mermaid block');
  assert.ok(md.includes('src/index.ts'), 'Markdown should list index.ts');

  const html = generateInteractiveHtml(graph);
  assert.ok(html.includes('<!DOCTYPE html>'), 'HTML should be a valid document');
  assert.ok(html.includes('RepoAtlas'), 'HTML should include RepoAtlas header');

  const write = (name: string, text: string) => {
    fs.mkdirSync(path.dirname(path.join(tempDir, name)), { recursive: true });
    fs.writeFileSync(path.join(tempDir, name), text, 'utf-8');
  };
  write('.gitignore', 'tmp/*\n/generated/**\n');
  write('tmp/skip.ts', '');
  write('generated/skip.ts', '');
  write('esm/a.ts', "import './b.js';\nimport fs from 'node:fs';\n// import './c'\n");
  write('esm/b.ts', "export * from './a';\n");
  write('esm/c.ts', '');
  write('pkg/__init__.py', '');
  write('pkg/a.py', 'from . import (\n    b,\n)\n');
  write('pkg/b.py', '');
  write('src/lib/x.py', '');
  write('use.py', 'from lib import x\n');

  const next = buildRepoGraph(tempDir, scanRepository(tempDir));
  const links = next.edges.map((e) => `${e.from}>${e.to}`);
  assert.ok(!next.nodes.some((n) => n.id.includes('skip')), '.gitignore globs');
  assert.ok(links.includes('esm/a.ts>esm/b.ts'), '.js extension');
  assert.ok(!links.includes('esm/a.ts>esm/c.ts'), 'commented import');
  assert.ok(links.includes('pkg/a.py>pkg/b.py'), 'from . import');
  assert.ok(links.includes('use.py>src/lib/x.py'), 'src layout');
  assert.ok(!next.externalPackages.includes('node:fs'), 'built-ins');

  write('large.ts', 'x'.repeat(128));
  assert.ok(!scanRepository(tempDir, [], { maxFileSizeBytes: 64 }).some((f) => f.id === 'large.ts'), 'skip oversized files');
  const chain = Array.from({ length: 20_000 }, (_, i) => ({ from: `n${i}`, to: `n${i + 1}` }));
  chain.push({ from: 'n20000', to: 'n0' });
  assert.strictEqual(findCycles(chain).length, 1, 'iterative cycle detection handles deep graphs');
  assert.ok(generateArchitectureMarkdown(next).includes('## Circular Dependencies'));
  assert.ok(!generateInteractiveHtml(next).includes('rootPath'), 'no local path');

  console.log('All RepoAtlas tests passed!');
} finally {
  fs.rmSync(tempDir, { recursive: true, force: true });
}
