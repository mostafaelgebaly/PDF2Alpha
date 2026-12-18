"""Run against an extracted payload, using temporary documents and account settings."""
import asyncio, base64, json, os, subprocess, sys, tempfile, tomllib
from pathlib import Path
from io import BytesIO
from PIL import Image
from mcp import ClientSession, StdioServerParameters
from mcp.client.stdio import stdio_client
root=Path(sys.argv[1]).resolve()
exe=root/'engine'/'pdf2alpha-mcp.exe'
def local_run(command,*args,**kwargs):
    return subprocess.run([command,*args],cwd=tmp,env=env,capture_output=True,timeout=20,**kwargs)
def check_connection():
    conf=profile/'config.toml'
    original=b"# Custom settings\r\n[mcp_servers.other]\r\ncommand = 'other.exe'\r\n"
    conf.write_bytes(original)
    for i in range(2):
        local_run(exe,'--connect',check=True)
    assert conf.read_bytes().startswith(original)
    server=tomllib.loads(conf.read_text('utf8'))['mcp_servers']['pdf2alpha']
    assert Path(server['command'])==exe and server['default_tools_approval_mode']=='prompt'
    cfg=json.loads(local_run(exe,'--client-config',check=True).stdout)
    assert Path(cfg['mcpServers']['pdf2alpha']['command'])==exe
    local_run(exe,'--disconnect',check=True)
    assert conf.read_bytes()==original
    manual=b"[mcp_servers.pdf2alpha]\ncommand='other.exe'\n"
    conf.write_bytes(manual)
    assert local_run(exe,'--connect').returncode!=0
    local_run(exe,'--disconnect',check=True)
    assert conf.read_bytes()==manual
    print('Temporary account, opt in/out, custom server protection and client config OK')
def probe():
    meta={'io.modelcontextprotocol/protocolVersion':'2026-07-28','io.modelcontextprotocol/clientInfo':{'name':'probe','version':'1'},'io.modelcontextprotocol/clientCapabilities':{}}
    cmds=[{'jsonrpc':'2.0','id':i,'method':m,'params':{'_meta':meta}} for i,m in enumerate(['server/discover','tools/list'])]
    req=b'bad json\n'+b''.join((json.dumps(m)+'\n').encode() for m in cmds)
    res=local_run(exe,input=req,check=True)
    a,b,c=map(json.loads,res.stdout.splitlines())
    assert a['error']['code']==-32700 and b['result']['supportedVersions']==['2026-07-28']
    assert len(c['result']['tools'])==4 and c['result']['resultType']=='complete'
    print('JSON-RPC recovery and discovery OK')
async def test():
    async with stdio_client(StdioServerParameters(command=str(exe),env=env,cwd=tmp)) as pipes:
        async with ClientSession(*pipes) as session:
            hello=await session.initialize()
            assert hello.serverInfo.name=='pdf2alpha'
            await session.send_ping()
            tools=await session.list_tools()
            assert {t.name for t in tools.tools}=={'inspect_pdf','preview_pdf','export_png','open_pdf2alpha'}
            async def call(name,failed=False,**args):
                res=await session.call_tool(name,args)
                assert res.isError==failed,res.content[0].text
                return json.loads(res.content[0].text)
            result=await call('inspect_pdf',path=str(pdf))
            assert result['pages']==4,result
            view=await session.call_tool('preview_pdf',{'path':str(pdf),'page':2})
            assert not view.isError and view.content[1].mimeType=='image/png'
            preview=Image.open(BytesIO(base64.b64decode(view.content[1].data)))
            assert preview.size==(720,1440) and preview.mode=='RGBA'
            params=dict(files=[str(pdf),str(sample)],output=str(tmp),one_folder=True,size='full-hd',quality=1,pages='1,2')
            saved=await call('export_png',**params)
            assert saved['saved']==4
            for i,dims in enumerate([(1440,1080),(960,1920)]):
                row=saved['results'][i]
                assert (row['width'],row['height'])==dims
                out=Path(row['file'])
                assert out.name==f'{pdf.stem}_{i+1:02}.png'
                png=Image.open(out)
                assert png.mode=='RGBA' and png.size==dims
            original=out.read_bytes()
            saved=await call('export_png',**{**params,'size':'256'})
            assert saved['saved']==4 and out.read_bytes()==original
            assert Path(saved['results'][0]['file']).name==f'{pdf.stem} (2)_01.png'
            await call('inspect_pdf',True,path='relative.pdf')
            await call('inspect_pdf',True,path=str(exe))
            await call('preview_pdf',True,path=str(pdf),page=80)
            await call('export_png',True,**params,overwrite=True)
            await call('export_png',True,**{**params,'quality':5})
            await call('export_png',True,**{**params,'size':'bad'})
            assert pdf.read_bytes()==fixture.read_bytes()
            print('MCP client',hello.protocolVersion,'OK for 4 tools, Unicode paths, PNG preview, batch, sizes, naming, duplicate and error handling')
with tempfile.TemporaryDirectory(dir=Path.cwd()) as d:
    tmp=Path(d).resolve()
    profile=tmp/'一 ألفا'
    profile.mkdir()
    env={**os.environ,'CODEX_HOME':str(profile),'USERPROFILE':str(tmp),'LOCALAPPDATA':str(tmp),'APPDATA':str(tmp),'TEMP':str(tmp),'TMP':str(tmp)}
    pdf=tmp/'تصميم 画像.pdf'
    fixture=Path(__file__).resolve().parents[1]/'tests'/'mixed.pdf'
    pdf.write_bytes(fixture.read_bytes())
    sample=tmp/'Alpine Prints.pdf'
    sample.write_bytes((root/'engine'/sample.name).read_bytes())
    check_connection()
    probe()
    asyncio.run(test())
    result=local_run(root/'engine'/'pdf2alpha.exe',pdf,'--pages','3','--size','420','--json',check=True)
    assert json.loads(result.stdout)['width']==420
    print('CLI export OK')

