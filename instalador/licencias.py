# Reúne las licencias de las bibliotecas: python instalador/licencias.py <archivo>
import json,subprocess,glob,os,sys
m=json.loads(subprocess.run(["cargo","metadata","--format-version","1","--filter-platform","x86_64-pc-windows-msvc"],capture_output=True, check=True).stdout)
pk={p["id"]:p for p in m["packages"]}; nodos={n["id"]:n for n in m["resolve"]["nodes"]}
cola=[i for i,p in pk.items() if p["name"] in("vitral","vitral-panel")]; vistos=set()
while cola:
    i=cola.pop()
    if i in vistos: continue
    vistos.add(i)
    for d in nodos[i]["deps"]:
        if any(k["kind"] is None for k in d["dep_kinds"]) and not any("proc-macro" in t["kind"] for t in pk[d["pkg"]]["targets"]): cola.append(d["pkg"])
textos={}; sin=[]
for i in sorted(vistos,key=lambda i:pk[i]["name"]):
    p=pk[i]
    if p["name"].startswith("vitral"): continue
    dir=os.path.dirname(p["manifest_path"]); n=f'{p["name"]} {p["version"]} ({p["license"]})'
    fs=[f for f in glob.glob(dir+"/*")+glob.glob(dir+"/LICENSES/*") if os.path.isfile(f) and os.path.basename(f).upper().startswith(("LICENSE","LICENCE","COPYING","NOTICE","LICENSEREF-SLINT-ROYALTY"))]
    if not fs: sin.append(n)
    for f in fs: textos.setdefault(open(f,encoding="utf8",errors="replace").read().strip(),[]).append(n)
with open(sys.argv[1],"w",encoding="utf8") as o:
    o.write("Vitral incluye estas bibliotecas, cada una con la suya.\n\n")
    if sin: o.write("Sin texto propio en su paquete; vale la licencia indicada:\n"+"\n".join("  "+s for s in sin)+"\n\n")
    for t,ns in textos.items(): o.write("\n"+"="*78+"\n"+"\n".join(dict.fromkeys(ns))+"\n"+"-"*78+"\n"+t+"\n")
print(len(vistos)-3,"bibliotecas,",len(textos),"textos, sin texto:",sin)
