import * as path from 'path';
import { builtinModules } from 'module';
import * as ts from 'typescript';
import { ScannedFile } from './scanner';
import { DependencyEdge, FileNode, RepoGraph } from './types';

const ENTRY=new Set(['index.ts','index.js','main.ts','main.js','app.ts','app.js','cli.ts','cli.js','server.ts','server.js','main.py','app.py','cli.py','manage.py','__main__.py']);
const EXTS=['.ts','.tsx','.js','.jsx','.mts','.mjs','.cts','.cjs'];
function jsImports(s:string):string[]{return [...new Set(ts.preProcessFile(s,true,true).importedFiles.map(x=>x.fileName))];}
function pyImports(s:string):string[]{
 const out=new Set<string>();
 const code=s.replace(/#.*$/gm,'').replace(/\\\r?\n/g,' ').replace(/\(([^()]*)\)/g,m=>m.replace(/\r?\n/g,' '));
 for(const raw of code.split(/\r?\n/)){
  const line=raw.trim();const f=/^from\s+([.\w]+)\s+import\s+(.+)$/.exec(line);
  if(f){for(const p of f[2].replace(/[()]/g,'').split(',')){const n=p.trim().split(/\s+as\s+/)[0];if(n)out.add(f[1]+':'+n);}continue;}
  const m=/^import\s+(.+)$/.exec(line);if(m)for(const p of m[1].split(',')){const n=p.trim().split(/\s+as\s+/)[0];if(n)out.add(n);}
 }
 return [...out];
}
function resolveJs(from:string,spec:string,set:Set<string>):string|null{
 if(!spec.startsWith('.'))return null;
 const base=path.posix.normalize(path.posix.join(path.posix.dirname(from),spec));
 if(set.has(base))return base;
 const stem=base.replace(/\.[cm]?jsx?$/,'');
 for(const b of new Set([base,stem]))for(const ext of EXTS)if(set.has(b+ext))return b+ext;
 for(const ext of EXTS){const idx=path.posix.join(base,'index'+ext);if(set.has(idx))return idx;}
 return null;
}
function resolvePy(from:string,spec:string,set:Set<string>):string|null{
 let base='';
 if(spec.startsWith('.')){
  const m=/^(\.+)(.*)$/.exec(spec);if(!m)return null;
  let dir=path.posix.dirname(from);
  for(let i=1;i<m[1].length;i++){dir=path.posix.dirname(dir);if(dir==='.')dir='';}
  base=path.posix.join(dir,m[2].replace(/\./g,'/'));
 } else base=spec.replace(/\./g,'/');
 for(const root of (spec.startsWith('.')?['']:['','src'])){
  const p=path.posix.join(root,base);
  if(set.has(p+'.py'))return p+'.py';
  const init=path.posix.join(p,'__init__.py');if(set.has(init))return init;
 }
 return null;
}
export function buildRepoGraph(rootDir:string,files:ScannedFile[]):RepoGraph{
 const root=path.resolve(rootDir),set=new Set(files.map(f=>f.id));
 const nodes:FileNode[]=[],edges:DependencyEdge[]=[],external=new Set<string>(),edgeSet=new Set<string>();
 for(const file of files){
  const raw=file.language==='python'?pyImports(file.content):jsImports(file.content);
  const imports:string[]=[],deps:string[]=[];
  for(const item of raw){
   let spec=item,found:string|null=null;
   if(file.language==='python'){
    const [mod,name]=item.split(':');spec=mod;
    const sub=name&&name!=='*'?mod+(mod.endsWith('.')?'':'.')+name:null;
    found=(sub?resolvePy(file.id,sub,set):null)||resolvePy(file.id,mod,set);
   } else found=resolveJs(file.id,spec,set);
   if(found&&found!==file.id){
    if(!imports.includes(found))imports.push(found);
    const key=file.id+'->'+found;
    if(!edgeSet.has(key)){edgeSet.add(key);edges.push({from:file.id,to:found});}
   } else if(!found&&!/^([.]|@\/|~|#)/.test(spec)){
    const js=file.language!=='python';
    const pkg=spec.startsWith('@')?spec.split('/').slice(0,2).join('/'):spec.split(js?'/':'.')[0];
    const builtin=js&&(spec.startsWith('node:')||builtinModules.includes(pkg));
    if(pkg&&!builtin){if(!deps.includes(pkg))deps.push(pkg);external.add(pkg);}
   }
  }
  nodes.push({id:file.id,name:file.name,directory:file.directory,language:file.language,lines:file.lines,sizeBytes:file.sizeBytes,isEntryPoint:ENTRY.has(file.name.toLowerCase()),imports:imports.sort(),externalDeps:deps.sort()});
 }
 return {projectName:path.basename(root)||'project',rootPath:root,generatedAt:new Date().toISOString(),totalFiles:nodes.length,totalLines:nodes.reduce((s,n)=>s+n.lines,0),nodes,edges,externalPackages:[...external].sort()};
}
