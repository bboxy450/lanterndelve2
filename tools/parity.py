#!/usr/bin/env python3
# Lanterndelve 2 — https://github.com/bboxy450/lanterndelve2
# Origin and credit policy: https://github.com/bboxy450/lanterndelve2/blob/main/ATTRIBUTION.md
# Reusing this? Keep this notice and credit it as "Copied from", "Adapted from" or "Inspired by" Lanterndelve 2.
"""Side by side with the original: the same game (seed, hero, land) shot from Lanterndelve in headless Chrome and
from this cartridge in lanternkit, put next to each other, with numbers to say how far apart they are.

    python3 tools/parity.py [scene ...]        # scenes: title pick keep vale mire barrow ash frost storm hollow; `+ui` keeps the windows, `+i` (any key) presses it, `+bot` lets the built-in player fight

Needs ../lanterndelve (served here on a free port), ../lanternkit, Chrome and Pillow. Writes target/parity/.
Numbers per scene: mean brightness of each (0-255), the colour cast (mean r, g, b), and `diff`, the mean absolute
difference of the two pictures blurred to 1/8 size (what the eye reads as "the same picture"); lower is closer.
"""
import os, subprocess, sys, socket, threading, http.server, functools
import numpy
from PIL import Image, ImageDraw, ImageFilter, ImageStat

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(HERE)
JS = os.path.join(ROOT, '..', 'lanterndelve')
KIT = os.path.join(ROOT, '..', 'lanternkit')
OUT = os.path.join(ROOT, 'target', 'parity')
W, H = 960, 513  # what headless Chrome gives a 960x600 window
# the original's page with everything but the picture hidden (title: its words stay, as the cartridge keeps them)
BARE = "if (location.search) for (const e of document.body.children) if (e.tagName !== 'CANVAS') e.style.visibility = 'hidden'"
LANDS = ['keep', 'vale', 'mire', 'barrow', 'ash', 'frost', 'storm', 'hollow']
HEROES = {'keep': 'ember', 'vale': 'ember', 'mire': 'tide', 'barrow': 'rime', 'ash': 'dusk', 'frost': 'ember', 'storm': 'tide', 'hollow': 'rime'}

def serve():
    s = socket.socket(); s.bind(('127.0.0.1', 0)); port = s.getsockname()[1]; s.close()
    class Quiet(http.server.SimpleHTTPRequestHandler):
        def log_message(self, *a): pass
    h = functools.partial(Quiet, directory=JS)
    srv = http.server.ThreadingHTTPServer(('127.0.0.1', port), h)
    threading.Thread(target=srv.serve_forever, daemon=True).start()
    return port

def shoot(scene, port):
    js, rs = os.path.join(OUT, scene + '-js.png'), os.path.join(OUT, scene + '-rs.png')
    # `vale+ui`: the same, with the bar and windows; `keep+i`: and the key i pressed (a window opened)
    scene, _, extra = scene.partition('+')
    ui, key = extra != '', extra if extra not in ('', 'ui', 'bot') else None
    bot = extra == 'bot'  # `mire+bot`: the built-in player takes the cards and fights
    if scene in ('title', 'pick'):  # `pick`: the title's button pressed, the heroes on the table
        url, boot, frames = f'http://127.0.0.1:{port}/', None, 240
        if scene == 'pick': ui, key = True, None
    else:
        z = '' if scene == 'keep' else f'&zone={scene}'
        url, boot, frames = f'http://127.0.0.1:{port}/?play&seed=3&hero={HEROES[scene]}{z}' + ('&bot' if bot else ''), f'3 {HEROES[scene]}' + ('' if scene == 'keep' else f' {scene}') + ('' if ui else ' bare') + (' bot' if bot else ''), 240
    subprocess.run(['node', os.path.join(JS, 'tools', 'shot.mjs'), url, '960x600', 'wait:4500'] + ([] if ui else ['eval:' + BARE]) + ([f'key:{key}', 'wait:400'] if key else []) + (['click:480,402', 'wait:600'] if scene == 'pick' else []) + ['wait:100', 'shot:' + js], check=True, capture_output=True)
    env = dict(os.environ)
    if boot: env['LANTERN_BOOT'] = boot
    if key: env['LANTERN_PRESS'] = f'{frames - 30}:{key}'
    if scene == 'pick': env['LANTERN_PRESS'] = f'{frames - 30}:13'
    wasm = os.path.join(ROOT, 'target', 'wasm32-unknown-unknown', 'release', 'lanterndelve2.wasm')
    subprocess.run(['cargo', 'run', '--release', '-q', '--', 'shot', wasm, rs, str(frames), f'{W}x{H}'], cwd=KIT, env=env, check=True, capture_output=True)
    return js, rs

def compare(scene, js, rs):
    a, b = Image.open(js).convert('RGB'), Image.open(rs).convert('RGB').resize((W, H))
    a = a.resize((W, H))
    small = lambda im: im.resize((W // 8, H // 8), Image.BOX).filter(ImageFilter.GaussianBlur(1))
    sa, sb = small(a), small(b)
    d = float(abs(numpy.asarray(sa, 'f4') - numpy.asarray(sb, 'f4')).mean())
    ma, mb = ImageStat.Stat(a).mean, ImageStat.Stat(b).mean
    pic = Image.new('RGB', (W * 2 + 8, H + 24), (20, 18, 28))
    pic.paste(a, (0, 24)); pic.paste(b, (W + 8, 24))
    dr = ImageDraw.Draw(pic)
    dr.text((8, 6), f'{scene}: the original (three.js)', fill=(233, 226, 208))
    dr.text((W + 16, 6), f'{scene}: Lanterndelve 2 (bboxy450-wasm)   diff {d:.1f}', fill=(233, 226, 208))
    pic.save(os.path.join(OUT, scene + '.png'))
    lum = lambda m: 0.2126 * m[0] + 0.7152 * m[1] + 0.0722 * m[2]
    return f'{scene:7} diff {d:5.1f}  bright js {lum(ma):5.1f} rs {lum(mb):5.1f}  rgb js {ma[0]:5.1f} {ma[1]:5.1f} {ma[2]:5.1f}  rs {mb[0]:5.1f} {mb[1]:5.1f} {mb[2]:5.1f}'

if __name__ == '__main__':
    os.makedirs(OUT, exist_ok=True)
    scenes = sys.argv[1:] or ['title'] + LANDS
    port = serve()
    total = 0.
    for s in scenes:
        line = compare(s, *shoot(s, port))
        total += float(line.split()[2])
        print(line, flush=True)
    print(f'mean diff {total / len(scenes):.2f} over {len(scenes)} scenes -> {OUT}')
