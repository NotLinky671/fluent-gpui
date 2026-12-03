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
        # A window that has just appeared can swallow the first pointer move, so
        # the pointer is taken away and brought back until the fill changes.
        u.SetCursorPos(2, 2)
        time.sleep(0.2)
        resting = fill(probe, name)
        read = resting
        for _ in range(4):
            u.SetCursorPos(2, 2)
            time.sleep(0.15)
            # Automation bounds are screen coordinates, so the client origin is
            # already folded in; adding it again would park the pointer outside.
            u.SetCursorPos(x + width // 2, y + height // 2)
            time.sleep(0.45)
            read = fill(probe, name)
            if read != resting:
                break
        return read
    finally:
        u.SetCursorPos(2, 2)
        set_window_pos(probe.hwnd, -2, 0, 0, 0, 0, 0x0001 | 0x0002)  # HWND_NOTOPMOST
        time.sleep(0.2)


def topmost(hwnd, on):
    """Lift the specimen above the harness window, which covers the desktop."""
    set_window_pos = c.windll.user32.SetWindowPos
    set_window_pos.argtypes = [
        c.c_void_p, c.c_void_p, c.c_int, c.c_int, c.c_int, c.c_int, c.c_uint,
    ]
    if on:
        set_window_pos(hwnd, -1, 0, 0, 0, 0, 0x0001 | 0x0002)  # HWND_TOPMOST
    else:
        set_window_pos(hwnd, -2, 0, 0, 0, 0, 0x0001 | 0x0002)  # HWND_NOTOPMOST


def fill_samples(probe, name, samples=8, interval=0.0):
    """The fill of the first frames after the pointer lands, with their times.

    `PrintWindow` takes tens of milliseconds, so the 83 ms fade can slip past
    every sample; the caller retries rather than trusting one run. A spacing
    (`interval`, in seconds) stretches the window when the fade is slow.
    """
    x, y, width, height = exactly(probe, name, 'Button')['bounds']
    origin = helpers.client_origin(probe.hwnd)
    point = (x - origin[0] + 5, y - origin[1] + height // 2)
    topmost(probe.hwnd, True)
    try:
        u.SetCursorPos(x + width // 2, y + height // 2)
        out, started, deadline = [], time.perf_counter(), time.perf_counter()
        for _ in range(samples):
            out.append((
                (time.perf_counter() - started) * 1000,
                capture(probe.hwnd, output_size=None).getpixel(point),
            ))
            if interval:
                deadline += interval
                time.sleep(max(0.0, deadline - time.perf_counter()))
        return out
    finally:
        u.SetCursorPos(2, 2)
        topmost(probe.hwnd, False)
        time.sleep(0.2)


def between(actual, resting, settled):
    """True while a sample sits strictly inside the fade from resting to settled."""
    inside = []
    for start, end, seen in zip(resting, settled, actual[:3]):
        low, high = sorted((start, end))
        inside.append(low < seen < high if low != high else seen == low)
    return all(inside)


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


def glyph_point(image, bounds, origin):
    """A stroke core in the label: the pixel that differs most from the fill.

    Picking by distance rather than by darkness works for both ends of the
    palette — dark text on a light fill, white text on the accent.
    """
    x, y, width, height = bounds
    fill = image.getpixel((x - origin[0] + 5, y - origin[1] + height // 2))
    best, spot = -1, None
    for row in range(int(height * 0.3), int(height * 0.7)):
        for column in range(int(width * 0.15), int(width * 0.85)):
            pixel = image.getpixel((x - origin[0] + column, y - origin[1] + row))
            distance = sum(abs(a - b) for a, b in zip(pixel[:3], fill[:3]))
            if distance > best:
                best, spot = distance, (column, row)
    return spot


def hold_label(probe, name, samples=6):
    """The label's stroke colour across a held press, from the rest sample."""
    x, y, width, height = exactly(probe, name, 'Button')['bounds']
    origin = helpers.client_origin(probe.hwnd)
    topmost(probe.hwnd, True)
    try:
        u.SetCursorPos(x + width // 2, y + height // 2)
        time.sleep(0.3)
        image = capture(probe.hwnd, output_size=None)
        spot = glyph_point(image, (x, y, width, height), origin)
        point = (x - origin[0] + spot[0], y - origin[1] + spot[1])
        resting = image.getpixel(point)
        u.mouse_event(0x0002, 0, 0, 0, None)  # MOUSEEVENTF_LEFTDOWN
        try:
            held = [
                capture(probe.hwnd, output_size=None).getpixel(point)
                for _ in range(samples)
            ]
        finally:
            u.mouse_event(0x0004, 0, 0, 0, None)  # MOUSEEVENTF_LEFTUP
        return resting, held
    finally:
        u.SetCursorPos(2, 2)
        topmost(probe.hwnd, False)
        time.sleep(0.2)


def check_press_label(probe):
    """WinUI steps the label to `TextFillColorSecondary` while it is pressed.

    Only the fill is transitioned upstream, so every frame of a held press must
    show the label at one end or the other; a frame in the middle would mean we
    are fading the label too.
    """
    for name in (STYLES[0], STYLES[1]):
        resting, held = hold_label(probe, name)
        settled = held[-1]
        span = abs(sum(settled[:3]) - sum(resting[:3]))
        assert span > 40, f'{name!r} keeps its label at {resting} while held: {held}'
        for pixel in held:
            distance = abs(sum(pixel[:3]) - sum(resting[:3]))
            assert distance <= span * 0.2 or distance >= span * 0.8, (
                f'{name!r} fades its label instead of stepping: {resting} -> {held}'
            )
        print(f'{name}: label {resting} -> {settled} while held')


def check_transition(probe):
    """WinUI fades the fill over 83 ms instead of snapping to the next value.

    A sample strictly between the resting and the hovered value proves the fade;
    only ever seeing the two end points means the fill jumped. The subtle button
    fades from the bare page to 3.5% black, which is nine levels of grey — the
    same window the official gallery shows.
    """
    for name, resting, settled in [
        (STYLES[0], (251, 251, 251), (246, 246, 246)),
        (STYLES[1], (0, 103, 192), (24, 117, 197)),
        (STYLES[2], (243, 243, 243), (234, 234, 234)),
    ]:
        runs = []
        for _ in range(3):
            runs.append(fill_samples(probe, name))
            if any(between(actual, resting, settled) for _, actual in runs[-1]):
                break
        samples = [(round(ms), actual) for run in runs for ms, actual in run]
        assert near(runs[-1][-1][1], settled), (
            f'{name!r} settles on {runs[-1][-1][1]}, not {settled}: {samples}'
        )
        assert any(between(actual, resting, settled) for _, actual in samples), (
            f'{name!r} jumped from {resting} to {settled} with no frame between: '
            f'{samples}'
        )
        print(f'{name}: {samples}')
    clear_hover(probe.hwnd)


def leave_samples(probe, name, samples=10):
    """The fill of the first frames after the pointer leaves, with their times."""
    x, y, width, height = exactly(probe, name, 'Button')['bounds']
    origin = helpers.client_origin(probe.hwnd)
    point = (x - origin[0] + 5, y - origin[1] + height // 2)
    topmost(probe.hwnd, True)
    try:
        u.SetCursorPos(x + width // 2, y + height // 2)
        time.sleep(0.4)
        u.SetCursorPos(2, 2)
        out, started = [], time.perf_counter()
        for _ in range(samples):
            out.append((
                (time.perf_counter() - started) * 1000,
                capture(probe.hwnd, output_size=None).getpixel(point),
            ))
    finally:
        topmost(probe.hwnd, False)
        u.SetCursorPos(2, 2)
    return out


def check_leave(probe):
    """The same transition runs backwards: the fill fades back when the pointer leaves.

    WinUI attaches `BrushTransition` to the background, so the Normal state that
    restoring the resting brush plays is animated too. Only seeing the hovered
    value and then the resting one means the fade back was skipped.
    """
    for name, resting, hovered in [
        (STYLES[0], (251, 251, 251), (246, 246, 246)),
        (STYLES[1], (0, 103, 192), (24, 117, 197)),
        (STYLES[2], (243, 243, 243), (234, 234, 234)),
    ]:
        runs = []
        for _ in range(3):
            runs.append(leave_samples(probe, name))
            if any(between(actual, resting, hovered) for _, actual in runs[-1]):
                break
        samples = [(round(ms), actual) for run in runs for ms, actual in run]
        assert near(runs[-1][-1][1], resting), (
            f'{name!r} stays on {runs[-1][-1][1]} after the pointer leaves, not '
            f'{resting}: {samples}'
        )
        assert any(between(actual, resting, hovered) for _, actual in samples), (
            f'{name!r} jumped back from {hovered} to {resting} with no frame '
            f'between: {samples}'
        )
        print(f'{name} leaving: {samples}')


def exercise(probe):
    for name in [STANDARD, GRAPHIC, DISABLE, *STYLES, *STRETCHED, *WRAPPED]:
        exactly(probe, name)
    assert named(probe.automation.request('tree'), STANDARD, 'Button')[0]['enabled'], (
        'the text button starts disabled'
    )

    check_styles(probe)
    check_leave(probe)
    check_transition(probe)
    check_press_label(probe)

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
    eventually(lambda: near(fill(probe, STANDARD), (245, 245, 245), tolerance=1),
               'the disabled button retained its enabled fill')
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


def check_reactive_label(probe):
    tab_to(probe, 'Save')
    before = label_ink(probe, 'Save')
    key(probe.hwnd, 0x20)
    shows(probe, 'Saved')
    hides(probe, 'Save')
    assert 'Saved' in focused(probe), 'Changing the label moved focus off the button'
    assert label_ink(probe, 'Saved') > before, 'The updated name did not reach the painted label'


def check_subtle_edge(probe, *, dark=False, reduced=False):
    name = STYLES[2]
    x, y, width, height = exactly(probe, name, 'Button')['bounds']
    ox, oy = helpers.client_origin(probe.hwnd)
    edge = (x - ox, y - oy + height // 2)
    interior = (edge[0] + 5, edge[1])
    rest, hover, pressed = (32, 45, 41) if dark else (243, 234, 237)

    def read():
        frame = capture(probe.hwnd, output_size=None)
        return frame.getpixel(interior)[0], frame.getpixel(edge)[0]

    def matches(sample, fill, stroke):
        return abs(sample[0] - fill) <= 1 and abs(sample[1] - stroke) <= 2

    topmost(probe.hwnd, True)
    try:
        for _ in range(3):
            clear_hover(probe.hwnd)
            assert matches(read(), rest, rest), 'Subtle paints while at rest'
            u.SetCursorPos(x + width // 2, y + height // 2)
            samples = [read() for _ in range(10)]
            assert matches(samples[-1], hover, hover), f'Wrong Subtle hover edge or fill: {samples}'
            # Exclude the rounded 8-bit endpoints and test fill and edge in the same frame.
            intermediate = [sample for sample in samples
                            if min(rest, hover) + 1 < sample[0] < max(rest, hover) - 1]
            if reduced:
                assert not intermediate, f'Reduced motion retained a Subtle fade: {samples}'
                break
            if intermediate:
                assert all(abs(stroke - hover) <= 2 for _, stroke in intermediate), (
                    f'Subtle edge faded with its fill: {samples}')
                break
        else:
            raise AssertionError(f'Subtle fill had no sampled transition: {samples}')

        u.mouse_event(0x0002, 0, 0, 0, None)
        try:
            eventually(lambda: matches(read(), pressed, pressed), 'Subtle pressed edge or fill is wrong')
        finally:
            u.mouse_event(0x0004, 0, 0, 0, None)
        eventually(lambda: matches(read(), hover, hover), 'Subtle did not release to hover')
        u.SetCursorPos(2, 2)
        if reduced:
            samples = [read() for _ in range(10)]
            assert matches(samples[-1], rest, rest) and all(
                matches(sample, hover, hover) or matches(sample, rest, rest) for sample in samples
            ), f'Reduced motion retained a Subtle exit fade: {samples}'
        else:
            eventually(lambda: matches(read(), rest, rest), 'Subtle did not return to rest')
    finally:
        u.SetCursorPos(2, 2)
        topmost(probe.hwnd, False)


def check_contrast_buttons(probe):
    ox, oy = helpers.client_origin(probe.hwnd)
    black, white, yellow = (0, 0, 0), (255, 255, 255), (255, 255, 0)
    for name in STYLES:
        bounds = exactly(probe, name, 'Button')['bounds']
        x, y, width, height = bounds
        accent = name == STYLES[1]

        def matches_pair(background, foreground):
            image = capture(probe.hwnd, output_size=None)
            if image.getpixel((x - ox + 5, y - oy + height // 2)) != background:
                return False
            gx, gy = glyph_point(image, bounds, (ox, oy))
            return near(image.getpixel((x - ox + gx, y - oy + gy)), foreground, tolerance=8)

        topmost(probe.hwnd, True)
        try:
            clear_hover(probe.hwnd)
            assert matches_pair(*(yellow, black) if accent else (black, white)), name
            u.SetCursorPos(x + width // 2, y + height // 2)
            eventually(lambda: matches_pair(*(white, black) if accent else (black, yellow)),
                       f'{name} has the wrong high-contrast hover colors')
            u.mouse_event(0x0002, 0, 0, 0, None)
            try:
                eventually(lambda: matches_pair(black, yellow),
                           f'{name} has the wrong high-contrast press colors')
            finally:
                u.mouse_event(0x0004, 0, 0, 0, None)
        finally:
            u.SetCursorPos(2, 2)
            topmost(probe.hwnd, False)


def render(flags, out, name, exercise_case):
    log = out / f'{name}-stderr.txt'
    with log.open('w', encoding='utf-8') as errors:
        app, hwnd = launch(flags, errors)
        automation = Automation(hwnd, errors)
        probe = Probe(hwnd, out, automation)
        try:
            exercise_case(probe)
            clear_hover(hwnd)
            capture(hwnd, output_size=None).save(out / f'{name}.png')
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

    render(['--light'], arguments.out, 'light', exercise)
    render(['--light'], arguments.out, 'light-edge', check_subtle_edge)
    render(['--dark'], arguments.out, 'dark', lambda probe: check_subtle_edge(probe, dark=True))
    render(['--high-contrast-preview'], arguments.out, 'contrast', check_contrast_buttons)
    render(['--light', '--reduced-motion'], arguments.out, 'reduced-motion',
           lambda probe: check_subtle_edge(probe, reduced=True))
    render(['--light', '--verify-reactive-label'], arguments.out, 'reactive-label', check_reactive_label)
    print('Button specimen: interactions, naming, contrast, edge states and motion passed')


if __name__ == '__main__':
    main()

