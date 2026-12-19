"""Run from repository root with python3-xlib, Pillow, xdotool and xvfb-run."""
import os
import statistics
import subprocess
import sys
import tempfile
import time
from pathlib import Path

if '--isolated' not in sys.argv:
    with tempfile.TemporaryDirectory() as home:
        env = dict(os.environ, HOME=home, XDG_RUNTIME_DIR=home)
        subprocess.run(['xvfb-run', '-a', '-s', '-screen 0 1400x1000x24', sys.executable,
                        __file__, '--isolated'], env=env, check=True)
    sys.exit(0)

from PIL import ImageGrab
from Xlib import display, X


def xdo(*args):
    return subprocess.check_output(['xdotool', *map(str, args)], text=True).strip()


app = subprocess.Popen(['target/debug/sentez-studio', 'examples/hello-world/game.snplace'])
try:
    d = display.Display()
    root = d.screen().root
    for _ in range(150):
        try:
            win = xdo('search', '--onlyvisible', '--pid', app.pid).splitlines()[0]
            break
        except (subprocess.CalledProcessError, IndexError):
            assert app.poll() is None
            time.sleep(.1)
    else:
        raise RuntimeError('Studio window did not map')
    xdo('windowfocus', win)
    geometry = d.create_resource_object('window', int(win)).get_geometry()
    area = (0, 0, geometry.width, geometry.height)
    origin = (geometry.width // 2, geometry.height // 2)
    xdo('mousemove', *origin)
    time.sleep(4)
    Path('shots').mkdir(exist_ok=True)
    ImageGrab.grab(area).save('shots/native-edit.png')
    xdo('mousemove',520,385,'click',1,'mousemove',*origin)
    time.sleep(1)
    ImageGrab.grab(area).save('shots/native-selection.png')
    xdo('key','Escape')
    time.sleep(.4)
    d.xfixes_query_version()
    def cursor_visible():
        return any(pixel >> 24 for pixel in d.xfixes_get_cursor_image(root).cursor_image)
    before = cursor_visible()
    xdo('mousedown', 3)
    time.sleep(.7)
    timings = []
    for _ in range(6):
        def patch():
            return root.get_image(origin[0]-130,origin[1]-120,260,240,X.ZPixmap,0xffffffff).data
        old = patch()
        start = time.perf_counter()
        xdo('mousemove_relative', '--', 27, 9)
        while patch() == old:
            if time.perf_counter() - start > 4:
                raise RuntimeError('no change in viewport')
            time.sleep(.005)
        timings.append(round(1000*(time.perf_counter()-start), 2))
        time.sleep(.5)
    ImageGrab.grab(area).save('shots/native-rotate.png')
    hidden = not cursor_visible()
    grabbed = root.query_pointer()
    xdo('mouseup', 3)
    time.sleep(1)
    released = root.query_pointer()
    print('cursor visible before / hidden during / visible after',before,hidden,cursor_visible())
    print('origin',origin,'held',(grabbed.root_x,grabbed.root_y),'released',(released.root_x,released.root_y))
    print('XTest invocation to changed Xvfb patch (ms)', timings, 'median',statistics.median(timings))
    assert (released.root_x,released.root_y)==origin
    assert (grabbed.root_x,grabbed.root_y)==origin
    assert before and hidden and cursor_visible()
    xdo('key','F7')
    time.sleep(1)
    ImageGrab.grab(area).save('shots/native-stats.png')
finally:
    app.terminate()
    app.wait(timeout=8)
