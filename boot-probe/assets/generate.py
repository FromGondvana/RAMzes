"""Rebuild resources for the firmware renderer. Release builds use the stored files."""
from pathlib import Path
import subprocess
import sys
from PIL import ImageFont

HERE = Path(__file__).resolve().parent
FONTS = Path(sys.argv[1] if len(sys.argv)>1 else '/usr/share/fonts/truetype/dejavu')
# Printable ASCII, А..я, Ё and ё. Top-relative offsets keep a common baseline.
alphabet = ''.join(map(chr, range(32,127))) + ''.join(map(chr,range(1040,1104))) + 'Ёё'
for size, weight in [(15,''), (18,'-Bold'), (26,'-Bold')]:
    font = ImageFont.truetype(str(FONTS/f'DejaVuSans{weight}.ttf'),size)
    data = bytearray()
    for ch in alphabet:
        glyph,(x,y) = font.getmask2(ch,mode='L')
        width,height = glyph.size
        data.extend([round(font.getlength(ch)),x+128,y+128,width,height])
        data.extend(bytes(glyph))
    (HERE/f'font{size}.bin').write_bytes(data)

# Rasterize the same vector resource used by the desktop header.
svg = HERE.parents[1]/'frontend/public/branding/RAMzes.svg'
rgba = subprocess.check_output(['ffmpeg','-loglevel','error','-width','64','-height','64',
                               '-i',str(svg),'-frames:v','1','-pix_fmt','rgba','-f','rawvideo','-'])
assert len(rgba) == 64*64*4
(HERE/'pharaoh.rgba').write_bytes(rgba)
