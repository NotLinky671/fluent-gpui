"""Exercise the standalone Button specimen.

The specimen is the Button component on its own: no gallery, no navigation, no
copy. This probe checks the cases WinUI's Button page shows — a text button and
its disable switch, a 50 DIP graphic button, the built-in styles, and the two
wrapping layouts — plus the keyboard path, and captures the light, dark and
high-contrast renders.
"""

import argparse
import ctypes as c
import subprocess
import sys
import time
from pathlib import Path

from smoke_windows import (
    Automation,
    Probe,
    ROOT,
    capture,
    click,
    eventually,
    helpers,
    key,
    named,
    u,
)

TITLE = 'Button'
STANDARD = 'Standard button'
GRAPHIC = 'Graphic button'
DISABLE = 'Disable button'
NO_CLICKS = 'No clicks yet'
FIRST_CLICK = 'You clicked: Standard button'
THIRD_CLICK = 'You clicked: Standard button · 3 clicks'
GRAPHIC_CLICK = 'You clicked: Graphic button'
GRAPHIC_FIRST = 'You clicked: Graphic button · 2 clicks'
STYLES = [
    'Default style button',
    'Accent style button',
    'Subtle style button',
]
STRETCHED = [
    'This is some text that is too long and will get cut off',
    'This is another text that would result in being cut off',
]
WRAPPED = [
    'This is some text that is too long and will get cut off without wrapping',
    'This is another text that would result in being cut off without wrapping',
]
WIDE = 240.0


def executable() -> Path:
    name = 'button.exe' if sys.platform.startswith('win') else 'button'
    return ROOT / 'target' / 'debug' / name


def launch(flags, log):
    app = subprocess.Popen([str(executable()), *flags], stdout=subprocess.DEVNULL, stderr=log)
    hwnd = None
    for _ in range(200):
        if app.poll() is not None:
            raise AssertionError(f'the specimen exited with {app.returncode}: {log}')
        try:
            hwnd = helpers.find_window(app.pid)
            break
        except RuntimeError:
            time.sleep(0.05)
    if hwnd is None:
        app.kill()
        raise AssertionError('the specimen never showed a window')
    time.sleep(0.6)
    return app, hwnd


def exactly(probe, name, role=None):
    matches = named(probe.automation.request('tree'), name, role)
    assert len(matches) == 1, f'{name!r} appears {len(matches)} times in UI Automation'
    return matches[0]


def client_point(probe, name, role=None):
    node = exactly(probe, name, role)
    left, top, width, height = node['bounds']
    ox, oy = helpers.client_origin(probe.hwnd)
    return round(left + width / 2 - ox), round(top + height / 2 - oy)


def press(probe, name, role=None):
    x, y = client_point(probe, name, role)
    click(probe.hwnd, x, y)


def shows(probe, text):
    eventually(
        lambda: any(node['name'] == text for node in probe.automation.request('tree')),
        f'{text!r} never appeared',
    )


def hides(probe, text):
    eventually(
        lambda: not any(node['name'] == text for node in probe.automation.request('tree')),
        f'{text!r} stayed on screen',
    )


def clear_hover(hwnd):
    """Park the pointer outside the window so a hover fade cannot leak into the shot."""
    u.SetCursorPos(2, 2)
    u.PostMessageW(hwnd, 0x0200, 0, 0xFFFF | (0xFFFF << 16))
    time.sleep(0.5)


def focused(probe):
    tree = probe.automation.request('tree')
    return [node['name'] for node in tree if node['focused']]


def tab_to(probe, name, limit=16):
    for _ in range(limit):
        if name in focused(probe):
            return
        key(probe.hwnd, 0x09)
        time.sleep(0.12)
    raise AssertionError(f'Tab never reached {name!r}; focus sits on {focused(probe)}')


def label_ink(probe, name):
    """Measure the painted glyphs of a button label, the probe's font evidence."""
    image = capture(probe.hwnd, output_size=None)
    origin = helpers.client_origin(probe.hwnd)
    x, y, width, height = exactly(probe, name, 'Button')['bounds']
    left, top = x - origin[0], y - origin[1]
    interior = image.crop((left + 6, top + 6, left + width - 6, top + height - 6))
    raw = interior.tobytes()
    step = interior.width * 3
    columns = [
        index // 3 % interior.width
        for index in range(0, len(raw), 3)
        if raw[index] + raw[index + 1] + raw[index + 2] < 3 * 140
    ]
    assert columns, f'the label of {name!r} painted no glyphs'
    return max(columns) - min(columns) + 1


def fill(probe, name):
    """The painted fill just inside a button's left edge, clear of its label."""
    image = capture(probe.hwnd, output_size=None)
    origin = helpers.client_origin(probe.hwnd)
    x, y, width, height = exactly(probe, name, 'Button')['bounds']
    return image.getpixel((x - origin[0] + 5, y - origin[1] + height // 2))


def hover_fill(probe, name):
    """The fill while the pointer rests on the button, as WinUI composites it.

    WinUI only lights a button up for a real pointer, and the harness window
    covers the desktop, so the specimen is lifted above it for the measurement
    and put back afterwards.
    """
    x, y, width, height = exactly(probe, name, 'Button')['bounds']
    set_window_pos = c.windll.user32.SetWindowPos
    set_window_pos.argtypes = [
        c.c_void_p, c.c_void_p, c.c_int, c.c_int, c.c_int, c.c_int, c.c_uint,
    ]
    set_window_pos(probe.hwnd, -1, 0, 0, 0, 0, 0x0001 | 0x0002)  # HWND_TOPMOST
    try:
        # Automation bounds are screen coordinates, so the client origin is
        # already folded in; adding it again would park the pointer outside.
        u.SetCursorPos(x + width // 2, y + height // 2)
        time.sleep(0.8)
        return fill(probe, name)
    finally:
        u.SetCursorPos(2, 2)
        set_window_pos(probe.hwnd, -2, 0, 0, 0, 0, 0x0001 | 0x0002)  # HWND_NOTOPMOST
        time.sleep(0.2)


def near(actual, expected, tolerance=2):
    return all(abs(a - b) <= tolerance for a, b in zip(actual[:3], expected))


def check_styles(probe):
    """WinUI's three button fills, at rest and under the pointer.

    The page behind the specimen is `#F3F3F3`, so a translucent fill composites
    to a value this probe can predict: `ControlFillColorDefault` is white at
    70 % (251), its hover layer #F9F9F9 at 50 % (246), the accent fill is
    `#0067C0` and its hover layer is that same colour at 90 % (24, 117, 197).
    """
    default, accent, subtle = STYLES
    assert near(fill(probe, default), (251, 251, 251)), (
        f'the default button rests on {fill(probe, default)}, not ControlFillColorDefault'
    )
    assert near(fill(probe, accent), (0, 103, 192)), (
        f'the accent button rests on {fill(probe, accent)}, not AccentFillColorDefault'
    )
    assert near(fill(probe, subtle), (243, 243, 243)), (
        f'the subtle button rests on {fill(probe, subtle)}, not the page'
    )
    assert near(hover_fill(probe, default), (246, 246, 246)), (
        f'the default button hovers to {hover_fill(probe, default)}, '
        'not ControlFillColorSecondary'
    )
    assert near(hover_fill(probe, accent), (24, 117, 197)), (
        f'the accent button hovers to {hover_fill(probe, accent)}, not the accent at 90%'
    )
    assert near(hover_fill(probe, subtle), (234, 234, 234)), (
        f'the subtle button hovers to {hover_fill(probe, subtle)}, '
        'not SubtleFillColorSecondary'
    )
    clear_hover(probe.hwnd)


def exercise(probe):
    for name in [STANDARD, GRAPHIC, DISABLE, *STYLES, *STRETCHED, *WRAPPED]:
        exactly(probe, name)
    assert named(probe.automation.request('tree'), STANDARD, 'Button')[0]['enabled'], (
        'the text button starts disabled'
    )

    check_styles(probe)

    press(probe, STANDARD, 'Button')
    shows(probe, FIRST_CLICK)
    # WinUI draws buttons in Segoe UI Variable Text at 14 DIP; the same label
    # measures 149 device pixels at 150 %. The platform default here is
    # Microsoft YaHei UI, which paints 163, so this catches a lost UI_FONT.
    ink = label_ink(probe, STANDARD)
    expected = round(149 * probe.scale / 1.5)
    assert abs(ink - expected) <= 5, f'the label paints {ink} device pixels, not about {expected}'
    press(probe, STANDARD, 'Button')
    shows(probe, 'You clicked: Standard button · 2 clicks')

    press(probe, DISABLE, 'CheckBox')
    eventually(
        lambda: not named(probe.automation.request('tree'), STANDARD, 'Button')[0]['enabled'],
        'the switch never disabled the text button',
    )
    press(probe, STANDARD, 'Button')
    time.sleep(0.4)
    assert not any(
        node['name'] == 'You clicked: Standard button · 3 clicks'
        for node in probe.automation.request('tree')
    ), 'a disabled button changed its output'

    press(probe, DISABLE, 'CheckBox')
    eventually(
        lambda: named(probe.automation.request('tree'), STANDARD, 'Button')[0]['enabled'],
        'the switch never re-enabled the text button',
    )
    press(probe, STANDARD, 'Button')
    shows(probe, THIRD_CLICK)

    press(probe, GRAPHIC, 'Button')
    shows(probe, GRAPHIC_CLICK)
    tab_to(probe, GRAPHIC)
    key(probe.hwnd, 0x20)
    shows(probe, GRAPHIC_FIRST)

    scale = probe.scale
    pane = helpers.client_size(probe.hwnd)[0]
    for name in WRAPPED:
        left, top, width, height = exactly(probe, name, 'Button')['bounds']
        assert width <= WIDE * scale + 1, f'{name!r} is {width / scale} DIP wide, past the cap'
        assert height >= 60 * scale, f'{name!r} did not grow into three lines ({height / scale} DIP)'
    for name in STRETCHED:
        left, top, width, height = exactly(probe, name, 'Button')['bounds']
        assert width >= pane - 74 * scale, f'{name!r} did not stretch ({width / scale} DIP)'


def render(flags, out, name, contrast):
    log = out / f'{name}-stderr.txt'
    with log.open('w', encoding='utf-8') as errors:
        app, hwnd = launch(flags, errors)
        automation = Automation(hwnd, errors)
        probe = Probe(hwnd, out, automation)
        try:
            if contrast is None:
                exercise(probe)
            clear_hover(hwnd)
            image = capture(hwnd, output_size=None)
            image.save(out / f'{name}.png')
            if contrast is not None:
                background = image.getpixel((4, image.height - 4))
                assert all(channel <= contrast for channel in background), (
                    f'the {name} render is not on its expected backdrop: {background}'
                )
        finally:
            automation.close()
            subprocess.run(['taskkill', '/PID', str(app.pid), '/T', '/F'],
                           stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, check=False)
            app.wait(timeout=10) if app.poll() is not None else None


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('--out', type=Path, default=ROOT / 'target' / 'windows-button-specimen')
    arguments = parser.parse_args()
    arguments.out.mkdir(parents=True, exist_ok=True)

    render([], arguments.out, 'light', None)
    render(['--dark'], arguments.out, 'dark', 40)
    render(['--high-contrast-preview'], arguments.out, 'contrast', 5)
    print('Button specimen: cases, disable, keyboard, wrapping, light, dark and contrast passed')


if __name__ == '__main__':
    main()
