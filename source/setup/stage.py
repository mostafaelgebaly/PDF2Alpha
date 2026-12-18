"""Assemble the exact allowlist used by both distributables. Python 3.11+."""
import hashlib, os, shutil, zipfile
from pathlib import Path
here=Path(__file__).resolve().parent
base=here.parent.parent
stage=base/'stage'
release=base/'target'/'release'
source=base/'source'
stage.mkdir(exist_ok=True)
(stage/'engine').mkdir(exist_ok=True)
paths=[]
def take(p,name):
    dest=stage/name
    dest.parent.mkdir(exist_ok=True,parents=True)
    shutil.copyfile(p,dest)
    paths.append(dest)
for p,n in [('studio.exe','PDF2Alpha.exe'),('pdf2alpha.exe','engine/pdf2alpha.exe'),('pdf2alpha-mcp.exe','engine/pdf2alpha-mcp.exe')]:
    take(release/p,n)
for n in ['pdfium.dll','Alpine Prints.pdf']:
    take(base/'engine'/n,'engine/'+n)
assert hashlib.sha256((stage/'engine/pdfium.dll').read_bytes()).hexdigest()=='42d87f68957d745ce9377dfb1d8d63691e19082a7ec29ff421d22779d3142b29'
for p in sorted((base/'licenses').rglob('*')):
    if p.is_file() and p.suffix in ['.txt','.md','.ijg']:
        take(p,p.relative_to(base))
take(here/'README.md','README.md')
guide=(here/'guide.html').read_text('utf8')
for name in ['logo','art']:
    guide=guide.replace('{{'+name+'}}',(source/'ui'/(name+'.svg')).read_text('utf8'))
(stage/'Quick start.html').write_text(guide,'utf8')
paths.append(stage/'Quick start.html')
def check(p):
    b=p.read_bytes().lower()
    for prefix in [os.environ['USERPROFILE'],str(base),os.environ['COMPUTERNAME'] if len(os.environ.get('COMPUTERNAME',''))>8 else os.environ['USERPROFILE']]:
        for enc in ('utf8','utf-16le'):
            assert prefix.lower().encode(enc) not in b, f'Local identity in {p}'
for p in paths:
    check(p)
    assert not p.is_symlink()
assert set(paths)=={p for p in stage.rglob('*') if p.is_file()},'Unexpected files under stage'
dirs={d for p in paths for d in p.parents if d==stage or d.is_relative_to(stage)}
script=[f'!define PAYLOAD_KB {sum(p.stat().st_size for p in paths)//1024 + 160}','!macro InstallPayload']
for folder in sorted(dirs):
    suffix='' if folder==stage else '\\'+str(folder.relative_to(stage))
    script.append('  SetOutPath "$INSTDIR'+suffix+'"')
    for p in sorted(paths):
        if p.parent==folder:
            script.append('  File "..\\..\\stage\\'+str(p.relative_to(stage))+'"')
script+=['!macroend','!macro RemovePayload']
for p in paths:
    script.append('  Delete "$INSTDIR\\'+str(p.relative_to(stage))+'"')
for folder in sorted(dirs,reverse=True):
    if folder!=stage: script.append('  RMDir "$INSTDIR\\'+str(folder.relative_to(stage))+'"')
script.append('!macroend')
(here/'payload.nsh').write_text('\n'.join(script)+'\n','utf8')
with zipfile.ZipFile(base/'PDF2Alpha-2.1-Portable-x64.zip','w',compression=zipfile.ZIP_DEFLATED,compresslevel=9) as z:
    for p in paths:
        z.write(p,'PDF2Alpha/'+p.relative_to(stage).as_posix())
print(len(paths),'files staged and checked')

