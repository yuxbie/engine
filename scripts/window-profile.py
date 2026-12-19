"""From repo root: xvfb-run -a /usr/bin/python3 scripts/window-profile.py"""
import copy, ctypes, json, math, statistics, subprocess, tempfile, time
from pathlib import Path
from Xlib import display, X
from Xlib.ext import xtest


def scene(path):
    data = json.loads(Path('examples/hello-world/game.snplace').read_text())
    ws = data['children'][0]
    base = ws['children'][0]
    data['children'] = [ws]
    ws['children'] = []
    for i in range(1200):
        part = copy.deepcopy(base)
        props = part['props']
        props['CFrame']['CFrame']['position'] = dict(x=i % 40 * 5 - 100, y=i % 3, z=i // 40 * 5 - 130)
        props['Size'] = {'Vector3': dict(x=3, y=3, z=3)}
        props['Name'] = {'String': f'Block{i}'}
        ws['children'].append(part)
    path.write_text(json.dumps(data))


def measure():
    d = display.Display()
    root = d.screen().root
    x11 = ctypes.CDLL('libX11.so.6')
    x11.XOpenDisplay.restype = ctypes.c_void_p
    xd = ctypes.c_void_p(x11.XOpenDisplay(None))
    test = ctypes.CDLL('libXtst.so.6')
    def move(dx):
        test.XTestFakeRelativeMotionEvent(xd, dx, 0, 0)
        x11.XFlush(xd)
    def sample():
        return root.get_image(560, 460, 100, 80, X.ZPixmap, 0xffffffff).data
    def pos():
        p = root.query_pointer()
        return p.root_x, p.root_y
    def report(tag, values):
        print(tag, len(values), 'mean/p95 ms', round(statistics.mean(values)*1000, 2),
              round(sorted(values)[math.ceil(len(values)*.95)-1]*1000, 2), flush=True)
    now = time.perf_counter
    time.sleep(5)
    windows = [w for w in root.query_tree().children if w.get_geometry().width > 600]
    assert windows, 'no Studio window'
    w = windows[-1]
    w.set_input_focus(X.RevertToParent, X.CurrentTime)
    root.warp_pointer(610, 500)
    d.sync()
    time.sleep(1)
    def ticks():
        return sum(map(int, Path(f'/proc/{app.pid}/stat').read_text().split()[13:15]))
    idle = ticks()
    time.sleep(2)
    print('CPU ticks during 2s idle:', ticks()-idle, flush=True)
    start = pos()
    xtest.fake_input(d, X.ButtonPress, 3)
    d.sync()
    time.sleep(1)
    delays = []
    during = []
    for i in range(24):
        before = sample()
        t = now()
        move(7 if i%2 else -7)
        while sample() == before:
            if now()-t > 3:
                raise RuntimeError(('no pixel response', start, pos()))
            time.sleep(.002)
        delays.append(now()-t)
        time.sleep(.35)
        during.append(pos())
    report('isolated input', delays)
    prev = sample()
    stamps = []
    t = next_input = now()
    while now()-t < 8:
        if now() >= next_input:
            move(2 if int((now()-t)*3)%2 else -2)
            next_input = now()+.016
        cur = sample()
        if prev != cur:
            stamps.append(now())
            prev = cur
        time.sleep(.002)
    time.sleep(.5)
    xtest.fake_input(d, X.ButtonRelease, 3)
    d.sync()
    time.sleep(.5)
    print('cursor before/during/after:', start, set(during), pos())
    report('visible frames', [b-a for a,b in zip(stamps,stamps[1:])][3:])
    assert set(during)=={start} and pos()==start


with tempfile.TemporaryDirectory() as folder:
    path = Path(folder)/'grid.snplace'
    scene(path)
    app = subprocess.Popen(['target/debug/sentez-studio', str(path)])
    try:
        measure()
    finally:
        app.terminate()
        app.wait()
