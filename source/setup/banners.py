"""Render the project's vector artwork to NSIS bitmap resources."""
from io import BytesIO
from pathlib import Path
import resvg_py
from PIL import Image
here=Path(__file__).parent
def svg(name):
    return (here.parent/'ui'/name).read_text('utf8').split('>',1)[1].rsplit('</svg>',1)[0]
def bitmap(name,w,h,body):
    doc=f'<svg width="{w}" height="{h}" viewBox="0 0 {w} {h}" xmlns="http://www.w3.org/2000/svg">{body}</svg>'
    raster=resvg_py.svg_to_bytes(svg_string=doc)
    Image.open(BytesIO(raster)).convert('RGB').save(here/(name+'.bmp'))
bitmap('welcome',328,628,f"""
<defs><linearGradient id="b" x2="0.45" y2="1">
<stop stop-color="#f4f6ff"/><stop offset=".55" stop-color="#e4e5ff"/><stop offset="1" stop-color="#ccbfff"/>
</linearGradient></defs>
<rect width="328" height="628" fill="url(#b)"/>
<g stroke="#ffffff" fill="none" opacity=".67" stroke-width="2">
<circle cx="44" cy="-130" r="325"/><circle cx="44" cy="-130" r="345"/>
<circle cx="350" cy="750" r="341"/><circle cx="350" cy="750" r="330"/>
</g>
<g transform="translate(131 76) scale(1.65)">{svg('logo.svg')}</g>
<g transform="translate(-14 204) scale(.865)">{svg('art.svg')}</g>
<path fill="#a4abff" d="M0 560Q150 561 328 433V628H0Z"/>
<path fill="#7977f7" d="M0 504Q140 586 328 540V628H0Z"/>
<path fill="#5144e7" d="M0 593Q225 550 328 612V628H0Z"/>
""")
bitmap('header',300,114,f"""
<rect width="300" height="114" fill="white"/>
<g transform="translate(186 21) scale(1.8)">{svg('logo.svg')}</g>""")
