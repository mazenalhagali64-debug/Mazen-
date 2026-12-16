import * as fs from 'fs';
import * as path from 'path';
import { Language } from './types';

export interface ScannedFile {
  id: string; absolutePath: string; name: string; directory: string;
  language: Language; content: string; lines: number; sizeBytes: number;
}
export interface ScanOptions { maxFileSizeBytes?: number; maxFiles?: number; }
const EXT: Record<string, Language> = {
  '.ts':'typescript','.tsx':'typescript','.mts':'typescript','.cts':'typescript',
  '.js':'javascript','.jsx':'javascript','.mjs':'javascript','.cjs':'javascript','.py':'python'
};
const DEFAULT_IGNORE = new Set(['node_modules','.git','dist','build','out','.next','.nuxt','__pycache__','.venv','venv','coverage']);
export function scanRepository(rootDir: string, customIgnore: string[] = [], options: ScanOptions = {}): ScannedFile[] {
  const root=path.resolve(rootDir), ignore=new Set([...DEFAULT_IGNORE,...customIgnore]);
  const maxBytes=options.maxFileSizeBytes ?? 2*1024*1024, maxFiles=options.maxFiles ?? 100000;
  if (!Number.isFinite(maxBytes)||maxBytes<0) throw new Error('maxFileSizeBytes must be non-negative');
  if (!Number.isInteger(maxFiles)||maxFiles<1) throw new Error('maxFiles must be positive');
  const results: ScannedFile[]=[]; const pending=[root];
  let gitignore:string[]=[];
  try { gitignore=fs.readFileSync(path.join(root,'.gitignore'),'utf8').split(/\r?\n/).filter(x=>x&&!x.startsWith('#')); } catch {}
  const ignored=(rel:string,name:string,isDir:boolean)=> {
    if(isDir&&ignore.has(name)) return true;
    let skip=false;
    for(let rule of gitignore){ const neg=rule.startsWith('!'); if(neg) rule=rule.slice(1);
      const clean=rule.replace(/^\//,'').replace(/\/$/,'');
      const re=new RegExp('^'+clean.replace(/[.+^${}()|[\]\\]/g,'\\$&').replace(/\*\*/g,'.*').replace(/\*/g,'[^/]*')+'(?:/.*)?$');
      if(re.test(rel)) skip=!neg;
    } return skip;
  };
  while(pending.length&&results.length<maxFiles){
    const dir=pending.pop()!; let entries:fs.Dirent[];
    try{entries=fs.readdirSync(dir,{withFileTypes:true});}catch{continue;}
    for(const e of entries){
      if(results.length>=maxFiles) break;
      const full=path.join(dir,e.name), rel=path.relative(root,full).split(path.sep).join('/');
      if(e.isSymbolicLink()||ignored(rel,e.name,e.isDirectory())) continue;
      if(e.isDirectory()){pending.push(full);continue;}
      const language=EXT[path.extname(e.name).toLowerCase()];
      if(!e.isFile()||!language) continue;
      try{const st=fs.statSync(full);if(st.size>maxBytes)continue;
        const content=fs.readFileSync(full,'utf8'), d=path.posix.dirname(rel);
        results.push({id:rel,absolutePath:full,name:e.name,directory:d==='.'?'':d,language,content,lines:content?content.split(/\r?\n/).length:0,sizeBytes:st.size});
      }catch{}
    }
  }
  return results.sort((a,b)=>a.id.localeCompare(b.id));
}
