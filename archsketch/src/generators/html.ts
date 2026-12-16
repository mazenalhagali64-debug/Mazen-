import { RepoGraph } from '../types';

export function generateInteractiveHtml(graph: RepoGraph): string {
  const data = JSON.stringify({ ...graph, rootPath: undefined }).replace(/</g, '\\u003c');
  const title = graph.projectName.replace(/[&<>"']/g, '');
  return `<!DOCTYPE html>
<html lang="en"><head><meta charset="UTF-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>RepoAtlas — ${title}</title>
<style>
:root{color-scheme:dark;font-family:system-ui,sans-serif;background:#0b1020;color:#e5e7eb}
*{box-sizing:border-box}body{margin:0}header{padding:18px 22px;background:#141c2e;border-bottom:1px solid #293449;display:flex;gap:18px;align-items:center;flex-wrap:wrap}
h1{font-size:18px;margin:0}input{flex:1;min-width:220px;padding:10px;border-radius:8px;border:1px solid #34425d;background:#0b1020;color:white}
main{display:grid;grid-template-columns:minmax(0,1fr) 320px;min-height:calc(100vh - 65px)}section{padding:18px}aside{padding:18px;background:#141c2e;border-left:1px solid #293449}
.stats{display:flex;gap:10px;flex-wrap:wrap;margin-bottom:16px}.stat,.node{background:#141c2e;border:1px solid #293449;border-radius:9px;padding:12px}
.stat b{font-size:20px;display:block}.nodes{display:grid;grid-template-columns:repeat(auto-fill,minmax(210px,1fr));gap:10px}
.node{cursor:pointer;text-align:left;color:inherit;width:100%}.node:hover,.node.active{border-color:#60a5fa}.muted{color:#94a3b8;font-size:12px}
a{color:#93c5fd}@media(max-width:760px){main{grid-template-columns:1fr}aside{border-left:0;border-top:1px solid #293449}}
</style></head><body>
<header><h1>RepoAtlas <span class="muted">/ ${title}</span></h1><input id="search" type="search" placeholder="Search modules..."></header>
<main><section><div class="stats">
<div class="stat"><b>${graph.totalFiles}</b><span class="muted">Files</span></div>
<div class="stat"><b>${graph.edges.length}</b><span class="muted">Dependencies</span></div>
<div class="stat"><b>${graph.totalLines.toLocaleString()}</b><span class="muted">Lines</span></div>
<div class="stat"><b>${graph.externalPackages.length}</b><span class="muted">External packages</span></div>
</div><div class="nodes" id="nodes"></div></section>
<aside><h2>Module details</h2><p id="details" class="muted">Select a module to inspect its imports and dependents.</p></aside></main>
<script>
const GRAPH=${data};const list=document.getElementById('nodes');const details=document.getElementById('details');
function selectNode(id){const n=GRAPH.nodes.find(x=>x.id===id);if(!n)return;const incoming=GRAPH.edges.filter(e=>e.to===id).map(e=>e.from);
details.innerHTML='<strong>'+escapeText(n.id)+'</strong><p>Language: '+escapeText(n.language)+'</p><p>Lines: '+n.lines+'</p><p>Imports: '+n.imports.map(escapeText).join('<br>')+'</p><p>Imported by: '+incoming.map(escapeText).join('<br>')+'</p>';}
function escapeText(s){return String(s).replace(/[&<>"']/g,c=>({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;',"'":'&#39;'}[c]));}
function render(q=''){list.innerHTML='';for(const n of GRAPH.nodes){if(!n.id.toLowerCase().includes(q))continue;const b=document.createElement('button');b.className='node';b.innerHTML='<strong>'+escapeText(n.name)+'</strong><div class="muted">'+escapeText(n.id)+' · '+n.language+' · '+n.lines+' lines</div>';b.onclick=()=>selectNode(n.id);list.appendChild(b);}}
document.getElementById('search').addEventListener('input',e=>render(e.target.value.trim().toLowerCase()));render();
</script></body></html>`;
}
