#!/usr/bin/env node
import * as fs from 'fs';
import * as path from 'path';
import { scanRepository } from './scanner';
import { buildRepoGraph } from './parser';
import { generateArchitectureMarkdown } from './generators/markdown';
import { generateInteractiveHtml } from './generators/html';
import { CliOptions } from './types';

function parseArgs(argv: string[]): CliOptions {
  const options: CliOptions = {
    targetDir: process.cwd(),
    outDir: process.cwd(),
    ignoreDirs: [],
    format: 'both',
  };

  for (let i = 0; i < argv.length; i++) {
    const arg = argv[i];
    if (arg === '--help' || arg === '-h') {
      console.log(`
RepoAtlas — Turn any codebase into an interactive architecture map

Usage:
  repoatlas [directory] [options]

Options:
  --out <dir>       Output directory (default: current directory)
  --ignore <dirs>   Comma-separated folder names to ignore
  --format <type>   Output format: both | md | html (default: both)
  --max-file-size <bytes>  Skip source files larger than this (default: 2097152)
  --max-files <count>      Stop after this many source files (default: 100000)
  -h, --help        Show this help message
`);
      process.exit(0);
    } else if (arg === '--out' && argv[i + 1]) {
      options.outDir = path.resolve(argv[++i]);
    } else if (arg === '--ignore' && argv[i + 1]) {
      options.ignoreDirs = argv[++i]
        .split(',')
        .map((s) => s.trim())
        .filter(Boolean);
    } else if (arg === '--format' && argv[i + 1]) {
      const val = argv[++i];
      if (val === 'md' || val === 'html' || val === 'both') {
        options.format = val;
      }
    } else if (arg === '--max-file-size' && argv[i + 1]) {
      const value = Number(argv[++i]);
      if (!Number.isSafeInteger(value) || value < 0) throw new Error('--max-file-size must be a non-negative integer');
      (options as CliOptions & { maxFileSizeBytes?: number }).maxFileSizeBytes = value;
    } else if (arg === '--max-files' && argv[i + 1]) {
      const value = Number(argv[++i]);
      if (!Number.isSafeInteger(value) || value < 1) throw new Error('--max-files must be a positive integer');
      (options as CliOptions & { maxFiles?: number }).maxFiles = value;
    } else if (!arg.startsWith('-')) {
      options.targetDir = path.resolve(arg);
    }
  }

  return options;
}

export function run(argv: string[] = process.argv.slice(2)): void {
  const opts = parseArgs(argv);

  if (!fs.existsSync(opts.targetDir)) {
    console.error(`Error: Directory not found: ${opts.targetDir}`);
    process.exit(1);
  }

  fs.mkdirSync(opts.outDir, { recursive: true });

  const scanOptions = opts as CliOptions & { maxFileSizeBytes?: number; maxFiles?: number };
  const files = scanRepository(opts.targetDir, opts.ignoreDirs, {
    maxFileSizeBytes: scanOptions.maxFileSizeBytes,
    maxFiles: scanOptions.maxFiles,
  });
  const graph = buildRepoGraph(opts.targetDir, files);

  console.log(
    `Scanned ${graph.totalFiles} files (${graph.totalLines} lines) and found ${graph.edges.length} internal dependencies.`
  );

  if (opts.format === 'both' || opts.format === 'md') {
    const mdPath = path.join(opts.outDir, 'ARCHITECTURE.md');
    fs.writeFileSync(mdPath, generateArchitectureMarkdown(graph), 'utf-8');
    console.log(`Generated ${mdPath}`);
  }

  if (opts.format === 'both' || opts.format === 'html') {
    const htmlPath = path.join(opts.outDir, 'repoatlas.html');
    fs.writeFileSync(htmlPath, generateInteractiveHtml(graph), 'utf-8');
    console.log(`Generated ${htmlPath}`);
  }
}

if (require.main === module) {
  run();
}
