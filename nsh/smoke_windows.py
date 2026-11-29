"""Windows smoke for the 960 × 820 logical-pixel prototype window."""

import argparse
import ctypes as c
from ctypes import wintypes as w
import json
from pathlib import Path
import runpy
import subprocess
import time
from PIL import Image, ImageChops

ROOT = Path(__file__).resolve().parent
helpers = runpy.run_path(str(ROOT.parent / 'scripts' / 'verify-overlays-windows.py'))
u = helpers['user32']
helpers['enable_dpi_awareness']()
g = c.WinDLL('gdi32', use_last_error=True)
for obj, name, args, restype in [
    (u, 'GetWindowDC', [w.HWND], w.HDC),
    (u, 'ReleaseDC', [w.HWND, w.HDC], c.c_int),
    (u, 'PrintWindow', [w.HWND, w.HDC, w.UINT], w.BOOL),
    (g, 'CreateCompatibleDC', [w.HDC], w.HDC),
    (g, 'CreateDIBSection', [w.HDC, c.c_void_p, w.UINT, c.POINTER(c.c_void_p), w.HANDLE, w.DWORD], w.HBITMAP),
    (g, 'SelectObject', [w.HDC, w.HANDLE], w.HANDLE),
    (g, 'DeleteObject', [w.HANDLE], w.BOOL),
    (g, 'DeleteDC', [w.HDC], w.BOOL),
    (u, 'PostMessageW', [w.HWND, w.UINT, w.WPARAM, w.LPARAM], w.BOOL),
]:
    api = getattr(obj, name)
    api.argtypes, api.restype = args, restype

class BitmapInfo(c.Structure):
    _fields_ = [('size', w.DWORD), ('width', w.LONG), ('height', w.LONG),
                ('planes', w.WORD), ('bits', w.WORD), ('compression', w.DWORD),
                ('image_size', w.DWORD), ('x', w.LONG), ('y', w.LONG),
                ('used', w.DWORD), ('important', w.DWORD)]

# Reference points were measured at 150% DPI. Convert at the window's actual DPI.
REFERENCE_SCALE = 1.5


def eventually(check, description, timeout=5):
    deadline = time.monotonic() + timeout
    while time.monotonic() < deadline:
        result = check()
        if result:
            return result
        time.sleep(0.025)
    raise AssertionError(description)


class Automation:
    def __init__(self, hwnd, log):
        self.process = subprocess.Popen(
            ['powershell.exe', '-NoProfile', '-ExecutionPolicy', 'Bypass',
             '-File', str(ROOT / 'read_uia.ps1'),
             '-WindowHandle', str(hwnd)],
            stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=log,
            encoding='utf-8', bufsize=1,
        )

    def request(self, command):
        self.process.stdin.write(command + '\n')
        self.process.stdin.flush()
        response = self.process.stdout.readline()
        assert response, 'UI Automation helper closed its output'
        message = json.loads(response)
        assert 'error' not in message, message.get('error')
        return message['result']

    def snapshot(self, output, name):
        tree = self.request('tree')
        (output / (name + '.json')).write_text(
            json.dumps(tree, ensure_ascii=False, indent=2) + '\n', encoding='utf-8')
        return tree

    def close(self):
        self.process.stdin.close()
        try:
            self.process.wait(timeout=5)
        finally:
            if self.process.poll() is None:
                self.process.kill()
                self.process.wait(timeout=5)
            self.process.stdout.close()


class Probe:
    def __init__(self, hwnd, out, automation):
        self.hwnd = hwnd
        self.out = out
        self.automation = automation
        self.scale = helpers['scale_of'](hwnd)
        self.events = []

    def expect_carousel_name(self, name):
        def observed():
            batch = self.automation.request('events')
            self.events.extend(batch)
            return name in batch

        try:
            eventually(observed, f'UI Automation did not report the new Carousel name: {name}')
        finally:
            (self.out / 'uia-carousel-name-events.json').write_text(
                json.dumps(self.events, ensure_ascii=False, indent=2) + '\n', encoding='utf-8')

    def capture(self, name):
        frame = capture(self.hwnd)
        frame.save(self.out / (name + '.png'))
        print(name, frame.size, flush=True)
        return frame

    def wait_for_pixel(self, name, point, color):
        # At low alpha, intermediate frames may already round to the target color.
        # Require consecutive samples before accepting the resting color.
        stable = 0

        def check():
            nonlocal stable
            frame = capture(self.hwnd)
            stable = stable + 1 if frame.getpixel(point) == color else 0
            return frame if stable == 3 else None

        frame = eventually(check, f'{name}: expected {color} at {point}')
        frame.save(self.out / (name + '.png'))
        print(name, frame.size, flush=True)
        return frame

    def snapshot(self, name):
        return self.automation.snapshot(self.out, name)

    def click(self, x, y):
        click(self.hwnd, round(x * self.scale / REFERENCE_SCALE),
              round(y * self.scale / REFERENCE_SCALE))

    def key(self, code):
        key(self.hwnd, code)

    def type_text(self, text):
        encoded = text.encode('utf-16-le')
        for i in range(0, len(encoded), 2):
            post(self.hwnd, 0x0102, int.from_bytes(encoded[i:i + 2], 'little'), 1)

def capture(hwnd, output_size=(1440, 1230)):
    width, height = helpers['client_size'](hwnd)
    dc = u.GetWindowDC(hwnd)
    memory = g.CreateCompatibleDC(dc)
    bits = c.c_void_p()
    info = BitmapInfo(c.sizeof(BitmapInfo), width, -height, 1, 32)
    dib = g.CreateDIBSection(dc, c.byref(info), 0, c.byref(bits), None, 0)
    previous = g.SelectObject(memory, dib)
    try:
        assert u.PrintWindow(hwnd, memory, 3), 'PrintWindow failed'
        image = Image.frombytes('RGB', (width, height), c.string_at(bits, 4 * width * height), 'raw', 'BGRX')
        if output_size is not None and (width, height) != output_size:
            image = image.resize(output_size, Image.Resampling.NEAREST)
        return image
    finally:
        g.SelectObject(memory, previous)
        g.DeleteObject(dib)
        g.DeleteDC(memory)
        u.ReleaseDC(hwnd, dc)

def click(hwnd, x, y):
    point = x | (y << 16)
    for message, state in [(0x0200, 0), (0x0201, 1), (0x0202, 0)]:
        post(hwnd, message, state, point)

def key(hwnd, vk):
    for message, state in [(0x0100, 1), (0x0101, 0xC0000001)]:
        post(hwnd, message, vk, state)


def post(hwnd, message, wparam, lparam):
    if not u.PostMessageW(hwnd, message, wparam, lparam):
        raise c.WinError(c.get_last_error())


def differs(before, after, box):
    return ImageChops.difference(before.crop(box), after.crop(box)).getbbox() is not None


def find_window(pid):
    try:
        candidate = helpers['find_window'](pid)
    except RuntimeError:
        return None
    title = c.create_unicode_buffer(256)
    u.GetWindowTextW(candidate, title, len(title))
    return candidate if title.value == 'Fluent on Native Shell' else None


def close_app(app, hwnd):
    if app.poll() is not None:
        return
    try:
        if hwnd is not None and u.IsWindow(hwnd):
            post(hwnd, 0x0010, 0, 0)
        else:
            app.terminate()
        app.wait(timeout=5)
    finally:
        if app.poll() is None:
            app.kill()
            app.wait(timeout=5)


def named(tree, name, role=None):
    return [node for node in tree if node['name'] == name
            and (role is None or node['role'] == 'ControlType.' + role)]


def has_focus(tree, name):
    return any(node['focused'] for node in named(tree, name))


def assert_input(probe, name, masked, selection):
    tree = probe.snapshot(name)
    fields = named(tree, 'Display name', 'Edit')
    assert len(fields) == 1, 'The inactive native editor leaked into UI Automation'
    assert fields[0]['focused'] and fields[0]['password'] == masked, fields[0]
    if masked:
        protected = fields[0]['protected']
        assert protected['value_empty'] and protected['text_empty'], protected
    else:
        assert fields[0]['value'] == 'Fluent 文字', 'Plain editor did not expose the fixture through UIA'
    assert named(tree, f'Selection {selection}'), f'Wrong selection: {tree}'


def dialog_smoke(probe):
    scrim = (30, 310)
    for name, dismiss in (
        ('escape', lambda: probe.key(0x1B)),
        ('confirmed', lambda: probe.click(1075, 660)),
        ('backdrop', lambda: probe.click(25, 320)),
    ):
        probe.automation.request('focus Open dialog')
        assert has_focus(probe.automation.request('tree'), 'Open dialog'), 'Trigger did not receive focus'
        probe.key(0x0D)
        probe.wait_for_pixel('dialog-open-' + name, scrim, (147, 147, 147))
        tree = probe.snapshot('dialog-open-' + name + '-uia')
        assert has_focus(tree, 'Cancel'), 'Dialog did not focus its Cancel button'
        assert any(node['dialog'] for node in named(tree, 'Publish changes?')), 'Missing dialog role'
        assert not named(tree, 'Open dialog'), 'Modal background is exposed to UI Automation'
        probe.key(0x09)
        eventually(lambda: has_focus(probe.automation.request('tree'), 'Publish'), 'Tab did not reach Publish')
        probe.key(0x09)
        eventually(lambda: has_focus(probe.automation.request('tree'), 'Cancel'), 'Tab left the modal')
        dismiss()
        tree = probe.snapshot('dialog-closing-' + name + '-uia')
        assert not any(node['dialog'] or node['focused'] for node in tree), 'Closing modal retained UIA focus or role'
        probe.wait_for_pixel('dialog-' + name, scrim, (245, 245, 245))
        tree = probe.snapshot('dialog-' + name + '-uia')
        assert has_focus(tree, 'Open dialog'), 'Trigger focus did not return after exit'


def text_input_smoke(probe, gallery):
    probe.click(145, 425)
    probe.type_text('Fluent 文字')
    selection = (277, 463, 435, 510)
    eventually(lambda: differs(gallery, capture(probe.hwnd), selection), 'Typing did not move the caret')
    at_end = probe.capture('input-caret-end')
    probe.key(0x24)
    eventually(lambda: differs(at_end, capture(probe.hwnd), selection),
               'Home did not report the changed caret range')
    at_start = probe.capture('input-caret-start')
    assert_input(probe, 'input-plain-uia', False, '0–0')
    submission = (70, 516, 450, 546)
    input_text = (81, 411, 375, 441)
    assert differs(gallery, at_start, input_text), 'Native input did not render entered text'

    probe.key(0x71)  # F2 switches editor while the input owns focus.
    eventually(lambda: differs(at_start, capture(probe.hwnd), submission), 'F2 did not switch masking')
    masked = probe.capture('input-masked')
    assert_input(probe, 'input-masked-uia', True, '0–0')
    assert differs(at_start, masked, input_text), 'Masking did not change input glyphs'
    assert not differs(at_start, masked, selection), 'Masking changed the selection display'
    probe.key(0x23)  # End must reach the replacement editor.
    eventually(lambda: differs(masked, capture(probe.hwnd), selection),
               'End did not reach the focused masked editor')
    probe.key(0x71)
    eventually(lambda: not differs(at_start, capture(probe.hwnd), submission),
               'F2 did not restore the plain editor')
    unmasked = probe.capture('input-unmasked')
    assert_input(probe, 'input-unmasked-uia', False, '9–9')
    assert not differs(at_end, unmasked, input_text), 'Unmask did not restore the original glyphs'
    assert not differs(at_end, unmasked, selection), 'Unmask did not preserve the end selection'

    probe.key(0x0D)  # Default single-line submit blurs the native input.
    eventually(lambda: named(probe.automation.request('tree'), 'Submitted: Fluent 文字'),
               'Enter did not submit the exact Unicode value')
    probe.capture('input-submitted')


def carousel_smoke(probe, gallery):
    slide_point = (720, 710)
    first = (230, 242, 251)
    second = (232, 245, 236)
    last = (244, 236, 250)
    assert gallery.getpixel(slide_point) == first, 'Wrong initial slide'
    probe.automation.request('invoke Previous')
    probe.wait_for_pixel('carousel-wrapped', slide_point, last)
    probe.expect_carousel_name('Carousel, slide 3 of 3. Validate. Check interaction and accessibility.')
    probe.click(800, 950)
    probe.wait_for_pixel('carousel-first', slide_point, first)
    probe.expect_carousel_name('Carousel, slide 1 of 3. Design. Build a clear visual hierarchy.')
    probe.click(720, 710)
    probe.key(0x27)
    probe.wait_for_pixel('carousel-next', slide_point, second)
    tree = probe.snapshot('carousel-next-uia')
    current_slide = 'Carousel, slide 2 of 3. Develop. Compose native controls and layouts.'
    group = named(tree, current_slide, 'Group')
    probe.expect_carousel_name(current_slide)
    assert len(group) == 1 and group[0]['focused'], 'Focused carousel did not expose its selected slide'
    assert not any(named(tree, title) for title in ('Design', 'Develop', 'Validate')), 'Peeks leaked into UI Automation'
    initial = probe.capture('carousel-before-reversal')
    moving_box = (565, 687, 880, 890)
    probe.key(0x27)
    eventually(lambda: differs(initial, capture(probe.hwnd), moving_box),
               'Carousel did not animate through an intermediate frame')
    moving = probe.capture('carousel-moving')
    probe.key(0x25)
    eventually(lambda: differs(moving, capture(probe.hwnd), moving_box),
               'Carousel did not animate after reversal')
    probe.wait_for_pixel('carousel-reversed', slide_point, second)


def system_accessibility(mode):
    spi = u.SystemParametersInfoW
    spi.argtypes = (w.UINT, w.UINT, c.c_void_p, w.UINT)
    spi.restype = w.BOOL
    if mode == 'reduced-motion':
        enabled = w.BOOL()
        assert spi(0x1042, 0, c.byref(enabled), 0), 'Could not read Windows animation effects'
        assert not enabled.value, 'Turn off Windows Accessibility > Visual effects > Animation effects'
        return None

    class HighContrast(c.Structure):
        _fields_ = [('size', w.UINT), ('flags', w.DWORD), ('scheme', w.LPWSTR)]

    state = HighContrast(c.sizeof(HighContrast))
    assert spi(0x0042, state.size, c.byref(state), 0), 'Could not read Windows contrast settings'
    assert state.flags & 1, 'Enable a Windows contrast theme first'
    system_color = u.GetSysColor
    system_color.argtypes, system_color.restype = [c.c_int], w.DWORD

    def rgb(index):
        value = system_color(index)
        return tuple((value >> shift) & 255 for shift in (0, 8, 16))

    return rgb(5), rgb(8), rgb(13), rgb(14)  # window, text, highlight, highlight text


def wait_for_focus(probe, name):
    eventually(lambda: has_focus(probe.automation.request('tree'), name),
               f'{name} did not receive focus')


def first_change(probe, name, before, region):
    def check():
        frame = capture(probe.hwnd)
        return frame if differs(before, frame, region) else None

    frame = eventually(check, f'{name}: no changed frame')
    frame.save(probe.out / (name + '.png'))
    return frame


def reduced_motion_smoke(probe, gallery):
    scrim = (30, 310)
    scrim_region = (30, 310, 31, 311)
    surface_region = (290, 535, 1140, 610)
    probe.automation.request('focus Open dialog')
    wait_for_focus(probe, 'Open dialog')
    probe.key(0x0D)
    opened = first_change(probe, 'reduced-dialog-first-open', gallery, scrim_region)
    assert opened.getpixel(scrim) == (147, 147, 147), 'Dialog faded in under reduced motion'
    settled = probe.wait_for_pixel('reduced-dialog-resting', scrim, (147, 147, 147))
    assert not differs(opened, settled, surface_region), 'Dialog surface entered at an intermediate scale'
    wait_for_focus(probe, 'Cancel')
    probe.snapshot('reduced-dialog-open-uia')

    probe.key(0x1B)
    closed = first_change(probe, 'reduced-dialog-first-close', settled, scrim_region)
    assert closed.getpixel(scrim) == (245, 245, 245), 'Dialog faded out under reduced motion'
    assert not differs(gallery, closed, surface_region), 'Dialog surface remained visible on exit'
    wait_for_focus(probe, 'Open dialog')
    probe.snapshot('reduced-dialog-closed-uia')

    probe.click(720, 710)
    eventually(lambda: has_focus(probe.automation.request('tree'),
                                 'Carousel, slide 1 of 3. Design. Build a clear visual hierarchy.'),
               'Carousel did not receive focus')
    slide_region = (63, 680, 1376, 899)
    for name, keycode, color in (('wrap', 0x25, (244, 236, 250)),
                                 ('return', 0x27, (230, 242, 251)),
                                 ('next', 0x27, (232, 245, 236))):
        before = capture(probe.hwnd)
        probe.key(keycode)
        changed = first_change(probe, 'reduced-carousel-first-' + name, before, slide_region)
        resting = probe.wait_for_pixel('reduced-carousel-resting-' + name, (720, 710), color)
        assert not differs(changed, resting, slide_region), f'Carousel animated during {name}'
    probe.snapshot('reduced-carousel-uia')
    print('Reduced motion: immediate Dialog and Carousel frames; focus restored', flush=True)


def has_color(frame, region, color):
    sample = frame.crop(region)
    return any(pixel == color for _, pixel in sample.getcolors(sample.width * sample.height))


def high_contrast_smoke(probe, gallery, colors):
    surface, ink, focus, action_text = colors
    assert gallery.getpixel((30, 310)) == surface, 'Gallery canvas ignored the contrast palette'
    assert gallery.getpixel((720, 410)) == surface, 'Native editor background ignored the palette'
    assert gallery.getpixel((720, 402)) == ink, 'TextInput border is missing'
    assert gallery.getpixel((720, 710)) == surface, 'Carousel retained the decorative slide color'
    assert has_color(gallery, (715, 676, 725, 683), ink), 'Carousel slide border is missing'
    assert has_color(gallery, (59, 368, 210, 396), ink), 'TextInput label ignored the palette'
    assert has_color(gallery, (525, 752, 825, 838), ink), 'Carousel text ignored the palette'
    assert has_color(gallery, (70, 197, 215, 231), focus), 'Primary action fill ignored the palette'
    assert has_color(gallery, (70, 197, 215, 231), action_text), 'Primary action text ignored the palette'

    probe.automation.request('focus Open dialog')
    wait_for_focus(probe, 'Open dialog')
    frame = probe.capture('contrast-trigger-focused')
    assert has_color(frame, (95, 185, 205, 193), focus), 'Primary button focus outline is missing'
    probe.key(0x0D)
    def complete_dialog():
        frame = capture(probe.hwnd)
        # The top-left gallery heading is fully covered by the modal backdrop.
        return frame if not has_color(frame, (35, 40, 495, 85), ink) else None

    eventually(complete_dialog, 'Underlying text remained visible behind the contrast dialog')
    wait_for_focus(probe, 'Cancel')
    eventually(lambda: has_color(capture(probe.hwnd), (680, 647, 955, 686), focus),
               'Cancel focus outline did not render')
    dialog = probe.capture('contrast-dialog-open')
    assert has_color(dialog, (260, 524, 285, 675), ink), 'Dialog surface border is missing'
    assert has_color(dialog, (298, 540, 735, 607), ink), 'Dialog title or body ignored the palette'
    tree = probe.snapshot('contrast-dialog-uia')
    assert any(node['dialog'] for node in named(tree, 'Publish changes?')), 'Missing contrast dialog role'
    assert not named(tree, 'Open dialog'), 'Contrast dialog exposed its background'
    probe.key(0x1B)
    wait_for_focus(probe, 'Open dialog')

    probe.click(145, 425)
    wait_for_focus(probe, 'Display name')
    probe.type_text('Fluent')
    eventually(lambda: any(node['value'] == 'Fluent' for node in
                           named(probe.automation.request('tree'), 'Display name', 'Edit')),
               'Native contrast field did not receive text')
    field = probe.capture('contrast-input-focused')
    assert has_color(field, (86, 412, 170, 440), ink), 'Native editor text ignored the palette'
    assert field.getpixel((720, 402)) == focus, 'TextInput focus border is missing'
    probe.snapshot('contrast-input-uia')

    probe.click(720, 710)
    probe.key(0x27)
    wait_for_focus(probe, 'Carousel, slide 2 of 3. Develop. Compose native controls and layouts.')
    carousel_frame = probe.capture('contrast-carousel-focused')
    assert carousel_frame.getpixel((720, 676)) == focus, 'Carousel focus border is missing'
    probe.snapshot('contrast-carousel-uia')
    print('High contrast: text, surfaces, borders and native keyboard focus verified', flush=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--exe', type=Path, default=ROOT / 'target/debug/fluent-nsh.exe')
    parser.add_argument('--out', type=Path, default=ROOT / 'target/windows-smoke')
    parser.add_argument('--mode', choices=('normal', 'reduced-motion', 'high-contrast'), default='normal')
    parser.add_argument('--system-settings', action='store_true',
                        help='require the chosen Windows setting instead of using a Gallery preview')
    args = parser.parse_args()
    if args.system_settings and args.mode == 'normal':
        parser.error('--system-settings requires an accessibility mode')
    colors = ((0, 0, 0), (255, 255, 255), (255, 255, 0), (0, 0, 0))
    launch = [str(args.exe.resolve(strict=True))]
    if args.system_settings:
        colors = system_accessibility(args.mode)
    elif args.mode == 'reduced-motion':
        launch.append('--reduced-motion')
    elif args.mode == 'high-contrast':
        launch.append('--high-contrast-preview')
    args.out.mkdir(parents=True, exist_ok=True)
    with (args.out / 'native.log').open('wb') as log:
        app = subprocess.Popen(launch, stdout=log, stderr=log)
        hwnd = None
        automation = None
        try:
            hwnd = eventually(lambda: find_window(app.pid), 'No titled NSH prototype window', timeout=15)
            automation = Automation(hwnd, log)
            probe = Probe(hwnd, args.out, automation)
            size = helpers['client_size'](hwnd)
            expected = (round(960 * probe.scale), round(820 * probe.scale))
            assert size == expected, f'Expected {expected} client pixels at {probe.scale:.0%}, got {size}'
            print(f'Client {size}, DPI scale {probe.scale:.0%}', flush=True)
            print(f'Mode {args.mode}, source: ' + ('Windows' if args.system_settings else 'Gallery'), flush=True)
            expected_background = colors[0] if args.mode == 'high-contrast' else (245, 245, 245)
            # The gallery heading distinguishes a complete black contrast frame from a blank surface.
            if args.mode == 'high-contrast':
                eventually(lambda: has_color(capture(hwnd), (35, 40, 495, 85), colors[1]),
                           'Contrast gallery heading did not render')
            gallery = probe.wait_for_pixel('gallery', (30, 310), expected_background)
            probe.snapshot('gallery-uia')
            if args.mode == 'reduced-motion':
                reduced_motion_smoke(probe, gallery)
            elif args.mode == 'high-contrast':
                high_contrast_smoke(probe, gallery, colors)
            else:
                automation.request('watch')
                dialog_smoke(probe)
                text_input_smoke(probe, gallery)
                carousel_smoke(probe, gallery)
                print('Dialog, TextInput and Carousel native smoke passed', flush=True)
        finally:
            try:
                if automation is not None:
                    automation.close()
            finally:
                close_app(app, hwnd)


if __name__ == '__main__':
    main()
