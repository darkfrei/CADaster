#!/usr/bin/env python3
# drives the REAL window of the program under Xvfb (rule 14): mouse, keys, wheel, a picture of the screen.
#   Xvfb :77 -screen 0 1400x900x24 &   DISPLAY=:77 CADASTER_SOFT=1 ./cadaster --open x.cdc &   then:
#   DISPLAY=:77 python3 tools/work/xdrive.py click:1100:218 type:16 key:Return wait:2 shot:/tmp/a.png
# words: click:x:y  rclick:x:y (right button)  size:W:H (the window)  move:x:y  type:text  key:Name (Return, Tab, Escape ...)  wheel:n (down)  wait:seconds  shot:file.png
#        hold:Shift_L ... release:Shift_L (also Control_L): a key held over the words between
# needs python3-xlib and the program "import" (ImageMagick). Screen coordinates = window coordinates when the window
# stands at 0 0 (it does under Xvfb without a window manager).
import sys, time, subprocess
from Xlib import display, X, XK
from Xlib.ext import xtest
d = display.Display()
def win():
    def walk(w):
        for c in w.query_tree().children:
            n = c.get_wm_name()
            if n and 'CADaster' in str(n) and c.get_attributes().map_state == X.IsViewable: return c
            r = walk(c)
            if r: return r
    return walk(d.screen().root)
def focus():
    w = win()
    if w: w.set_input_focus(X.RevertToParent, X.CurrentTime); d.sync()
def move(x, y):
    xtest.fake_input(d, X.MotionNotify, x=x, y=y); d.sync(); time.sleep(0.15)
def click(x, y):
    move(x, y)
    xtest.fake_input(d, X.ButtonPress, 1); d.sync(); time.sleep(0.08)
    xtest.fake_input(d, X.ButtonRelease, 1); d.sync(); time.sleep(0.3)
NAMES={' ':'space','-':'minus','+':'plus','/':'slash','(':'parenleft',')':'parenright','.':'period','"':'quotedbl','{':'braceleft','}':'braceright','=':'equal',':':'colon',',':'comma','_':'underscore'}
def key(name, shift=False):
    ks = XK.string_to_keysym(NAMES.get(name, name))
    code = d.keysym_to_keycode(ks)
    shift = shift or (d.keycode_to_keysym(code, 0) != ks and d.keycode_to_keysym(code, 1) == ks)
    s = d.keysym_to_keycode(XK.string_to_keysym('Shift_L'))
    if shift: xtest.fake_input(d, X.KeyPress, s)
    xtest.fake_input(d, X.KeyPress, code); xtest.fake_input(d, X.KeyRelease, code)
    if shift: xtest.fake_input(d, X.KeyRelease, s)
    d.sync(); time.sleep(0.05)
focus()
for a in sys.argv[1:]:
    w = a.split(':')
    if w[0] == 'click': click(int(w[1]), int(w[2]))
    elif w[0] == 'rclick':
        move(int(w[1]), int(w[2])); xtest.fake_input(d, X.ButtonPress, 3); d.sync(); time.sleep(0.08); xtest.fake_input(d, X.ButtonRelease, 3); d.sync(); time.sleep(0.3)
    elif w[0] == 'size':
        win().configure(x=0, y=0, width=int(w[1]), height=int(w[2])); d.sync(); time.sleep(2); focus()
    elif w[0] == 'move': move(int(w[1]), int(w[2]))
    elif w[0] == 'type':
        for c in a[5:]: key(c)
    elif w[0] == 'wheel':
        for _ in range(int(w[1])):
            xtest.fake_input(d, X.ButtonPress, 5); xtest.fake_input(d, X.ButtonRelease, 5); d.sync(); time.sleep(0.2)
    elif w[0] == 'key': key(w[1])
    elif w[0] in ('hold', 'release'):
        xtest.fake_input(d, X.KeyPress if w[0] == 'hold' else X.KeyRelease, d.keysym_to_keycode(XK.string_to_keysym(w[1]))); d.sync(); time.sleep(0.05)
    elif w[0] == 'wait': time.sleep(float(w[1]))
    elif w[0] == 'shot': time.sleep(1); subprocess.run(['import', '-window', 'root', w[1]], check=True)
