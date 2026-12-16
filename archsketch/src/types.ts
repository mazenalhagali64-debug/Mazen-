export type Language = 'typescript' | 'javascript' | 'python' | 'other';

export interface FileNode {
  id: string;
  name: string;
  directory: string;
  language: Language;
  lines: number;
  sizeBytes: number;
  isEntryPoint: boolean;
  imports: string[];
  externalDeps: string[];
}

export interface DependencyEdge {
  from: string;
  to: string;
}

export interface RepoGraph {
  projectName: string;
  rootPath: string;
  generatedAt: string;
  totalFiles: number;
  totalLines: number;
  nodes: FileNode[];
  edges: DependencyEdge[];
  externalPackages: string[];
}

export interface CliOptions {
  targetDir: string;
  outDir: string;
  ignoreDirs: string[];
  format: 'both' | 'md' | 'html';
}
