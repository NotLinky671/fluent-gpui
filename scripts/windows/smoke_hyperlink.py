"""Exercise the standalone HyperlinkButton specimen.

The specimen is WinUI Gallery's HyperlinkButton page: a link with a destination,
one with an icon, a disabled one, and a counter that proves a press reached the
app. This probe checks what WinUI's page shows — the link role in UI Automation,
the 32 DIP box, the text colour in each state, the background that is the only
thing animating, the disabled state, the keyboard path — and that no destination
hint appears, which is the one place WinUI and this library could diverge.

The counting link has no destination on purpose: a press is measured without
opening a browser. The link that does have one is measured, never released on.
"""

import argparse
import subprocess
import sys
import time
from pathlib import Path

from PIL import Image

from smoke_button_specimen import near, topmost
from smoke_windows import (
    Automation,
    Probe,
    ROOT,
    capture,
    click,
    close_app,
    eventually,
    g,
    helpers,
    key,
    named,
    post,
    u,
)

TITLE = 'HyperlinkButton'
DESTINATION = 'Microsoft home page'
WITH_ICON = 'Open settings'
DISABLED = 'Disabled link'
COUNTING = 'Count clicks'
SWITCH = 'Disable the counting link'

# WinUI's `HyperlinkButton`: `ButtonPadding` (11, 5, 11, 6) around a 14 DIP
# label in a 32 DIP box, `ControlCornerRadius` 4, a 1 DIP border that never
# draws. This library rests on the accent button's own blue
# (`SystemAccentColorDark1` in the light theme, `Light2` in the dark one) and
# darkens through `Dark2` / `Dark3` and `Light1` under the pointer and a press.
HEIGHT = 32.0
RADIUS = 4.0

LIGHT_PAGE = (243, 243, 243)
LIGHT_TEXT = (0, 62, 146)
LIGHT_TEXT_HOVER = (0, 20, 100)
LIGHT_TEXT_PRESSED = (0, 99, 190)
# `AccentTextFillColorDisabled` is a neutral at 36 % (`#5C000000` in the light
# theme), not the accent: over the page it lands on 155.
LIGHT_TEXT_DISABLED = (155, 155, 155)
# `SubtleFillColorSecondary` is black at 3.5 % over the page, `…Tertiary` 2.4 %.
LIGHT_FILL_HOVER = (234, 234, 234)
LIGHT_FILL_PRESSED = (237, 237, 237)

DARK_PAGE = (32, 32, 32)
DARK_TEXT = (147, 225, 244)
DARK_TEXT_PRESSED = (76, 195, 255)
# `SubtleFillColorSecondary` is white at 5.9 %, `…Tertiary` 3.9 %.
DARK_FILL_HOVER = (45, 45, 45)
DARK_FILL_PRESSED = (41, 41, 41)


def executable() -> Path:
    return ROOT / 'target' / 'debug' / 'hyperlink_button.exe'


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


def tree(probe):
    for attempt in range(5):
        try:
            return probe.automation.request('tree')
        except AssertionError:
            if attempt == 4:
                raise
            time.sleep(0.1)


def one(probe, name, role=None):
    matches = named(tree(probe), name, role)
    assert len(matches) == 1, f'{name!r} appears {len(matches)} times in UI Automation'
    return matches[0]


def link(probe, name):
    return one(probe, name, 'Hyperlink')


def dip(probe, value):
    return value / probe.scale


def frame(probe):
    return capture(probe.hwnd, output_size=None)


def spot(probe, node, dx, dy):
    left, top, width, height = node['bounds']
    ox, oy = helpers.client_origin(probe.hwnd)
    return (left - ox + round(dx * probe.scale), top - oy + round(dy * probe.scale))


def fill(probe, node):
    """The background just inside the link's left padding, clear of the label."""
    return frame(probe).getpixel(spot(probe, node, 5.0, 16.0))[:3]


def glyph(probe, node):
    """The label's stroke: the pixel that differs most from the link's fill."""
    image = frame(probe)
    left, top, width, height = node['bounds']
    ox, oy = helpers.client_origin(probe.hwnd)
    background = image.getpixel(spot(probe, node, 5.0, 16.0))[:3]
    best, found = -1, None
    for row in range(int(height * 0.25), int(height * 0.75)):
        for column in range(int(11 * probe.scale), int(width * 0.9)):
            pixel = image.getpixel((left - ox + column, top - oy + row))[:3]
            distance = sum(abs(a - b) for a, b in zip(pixel, background))
            if distance > best:
                best, found = distance, pixel
    return found


def hover(probe, name, settle=0.30):
    node = link(probe, name)
    left, top, width, height = node['bounds']
    ox, oy = helpers.client_origin(probe.hwnd)
    topmost(probe.hwnd, True)
    u.SetCursorPos(left + width // 2, top + height // 2)
    time.sleep(settle)
    return node


def unhover(probe):
    ox, oy = helpers.client_origin(probe.hwnd)
    u.SetCursorPos(ox + 5, oy + 600)
    time.sleep(0.25)


def hold(probe, name, settle=0.30):
    """Press the link and keep the button down, so the pressed state is stable."""
    node = link(probe, name)
    left, top, width, height = node['bounds']
    ox, oy = helpers.client_origin(probe.hwnd)
    point = (left - ox + width // 2) | ((top - oy + height // 2) << 16)
    topmost(probe.hwnd, True)
    u.SetCursorPos(left + width // 2, top + height // 2)
    post(probe.hwnd, 0x0200, 0, point)
    post(probe.hwnd, 0x0201, 1, point)
    time.sleep(settle)
    return node


def release(probe, away=True):
    """Let the button up, off the link when `away`, so no press is reported."""
    if away:
        unhover(probe)
    post(probe.hwnd, 0x0202, 0, 0)
    time.sleep(0.2)


def press(probe, name):
    node = link(probe, name)
    left, top, width, height = node['bounds']
    ox, oy = helpers.client_origin(probe.hwnd)
    x, y = left - ox + width // 2, top - oy + height // 2
    u.SetCursorPos(ox + x, oy + y)
    u.SetForegroundWindow(probe.hwnd)
    time.sleep(0.15)
    click(probe.hwnd, x, y)


def check_roles(probe):
    for name in (DESTINATION, WITH_ICON, DISABLED, COUNTING):
        assert link(probe, name), f'{name!r} is not a hyperlink in UI Automation'
    assert not link(probe, DISABLED)['enabled'], 'the disabled link reports itself enabled'
    assert link(probe, COUNTING)['enabled'], 'the counting link reports itself disabled'


def check_box(probe):
    node = link(probe, COUNTING)
    _, _, _, height = node['bounds']
    measured = dip(probe, height)
    assert abs(measured - HEIGHT) <= 1.0, (
        f'the link is {measured:.1f} DIP tall, not the {HEIGHT} DIP button box'
    )


def check_rest(probe, *, dark=False):
    unhover(probe)
    node = link(probe, COUNTING)
    page = DARK_PAGE if dark else LIGHT_PAGE
    text = DARK_TEXT if dark else LIGHT_TEXT
    assert near(fill(probe, node), page), (
        f'a resting link paints {fill(probe, node)}, not the page {page}'
    )
    assert near(glyph(probe, node), text, tolerance=14), (
        f'a resting link draws its text {glyph(probe, node)}, not {text}'
    )


def check_disabled_colour(probe):
    node = link(probe, DISABLED)
    actual = glyph(probe, node)
    assert near(actual, LIGHT_TEXT_DISABLED, tolerance=14), (
        f'a disabled link draws its text {actual}, not {LIGHT_TEXT_DISABLED}'
    )


def check_hover(probe, *, dark=False):
    node = hover(probe, COUNTING)
    fill_hover = DARK_FILL_HOVER if dark else LIGHT_FILL_HOVER
    text_hover = DARK_TEXT if dark else LIGHT_TEXT_HOVER
    assert near(fill(probe, node), fill_hover), (
        f'hovering paints {fill(probe, node)}, not SubtleFillColorSecondary {fill_hover}'
    )
    assert near(glyph(probe, node), text_hover, tolerance=14), (
        f'hovering draws the text {glyph(probe, node)}, not {text_hover}'
    )


def check_pressed(probe, *, dark=False):
    # The destination link: the press is let go away from it, so no browser
    # opens and no click is reported.
    node = hold(probe, DESTINATION)
    try:
        fill_pressed = DARK_FILL_PRESSED if dark else LIGHT_FILL_PRESSED
        text_pressed = DARK_TEXT_PRESSED if dark else LIGHT_TEXT_PRESSED
        assert near(fill(probe, node), fill_pressed), (
            f'pressing paints {fill(probe, node)}, not SubtleFillColorTertiary {fill_pressed}'
        )
        assert near(glyph(probe, node), text_pressed, tolerance=14), (
            f'pressing draws the text {glyph(probe, node)}, not {text_pressed}'
        )
    finally:
        release(probe)


def check_click(probe):
    press(probe, COUNTING)
    eventually(lambda: named(tree(probe), 'Clicks: 1'), 'a press did not reach the app')
    press(probe, COUNTING)
    eventually(lambda: named(tree(probe), 'Clicks: 2'), 'a second press did not reach the app')


def check_keyboard(probe):
    # The click above left the keyboard on the link; Enter must press it again.
    key(probe.hwnd, 0x0D)
    eventually(lambda: named(tree(probe), 'Clicks: 3'), 'Enter did not press the focused link')


def check_disabled(probe):
    assert not named(tree(probe), 'Clicks: 4')
    box = one(probe, SWITCH)
    left, top, width, height = box['bounds']
    ox, oy = helpers.client_origin(probe.hwnd)
    click(probe.hwnd, left - ox + width // 2, top - oy + height // 2)
    eventually(lambda: not link(probe, COUNTING)['enabled'],
               'the switch did not disable the counting link')
    # WinUI checks `!IsEnabled` first, so a disabled hyperlink never reaches the
    # PointerOver or Pressed state: no fill, and the text keeps the disabled grey.
    node = hover(probe, COUNTING)
    assert near(fill(probe, node), LIGHT_PAGE), (
        f'a disabled link paints a hover fill {fill(probe, node)}')
    assert near(glyph(probe, node), LIGHT_TEXT_DISABLED, tolerance=14), (
        f'hovering a disabled link draws its text {glyph(probe, node)}')
    hold(probe, COUNTING)
    assert near(fill(probe, node), LIGHT_PAGE), (
        f'pressing a disabled link paints {fill(probe, node)}')
    assert near(glyph(probe, node), LIGHT_TEXT_DISABLED, tolerance=14), (
        f'pressing a disabled link draws its text {glyph(probe, node)}')
    release(probe)
    press(probe, COUNTING)
    time.sleep(0.3)
    assert not named(tree(probe), 'Clicks: 4'), 'a disabled link still pressed'
    click(probe.hwnd, left - ox + width // 2, top - oy + height // 2)
    eventually(lambda: link(probe, COUNTING)['enabled'],
               'the switch did not enable the counting link again')


def check_no_hint(probe):
    """WinUI's HyperlinkButton shows no destination bubble; this one must not."""
    hover(probe, DESTINATION, settle=0.9)
    names = [node['name'] for node in tree(probe)]
    assert not any('microsoft.com' in name for name in names), (
        f'a destination hint appeared: {[name for name in names if "microsoft" in name]}'
    )
    unhover(probe)


def screen_pixel(x, y):
    """One pixel off the composited screen, fast enough to see an 83 ms ramp.

    `PrintWindow` costs tens of milliseconds, which is the whole transition; a
    screen read costs microseconds.
    """
    dc = u.GetDC(0)
    try:
        value = g.GetPixel(dc, x, y)
    finally:
        u.ReleaseDC(0, dc)
    return (value & 0xFF, (value >> 8) & 0xFF, (value >> 16) & 0xFF)


def ramp(probe, node, seconds=0.30):
    """The fill just inside the link's left padding, sampled while hovering.

    The pointer starts away from the link and the sample waits for the resting
    fill, so a previous fade cannot be mistaken for this one.
    """
    left, top, width, height = node['bounds']
    x = left + round(5.0 * probe.scale)
    y = top + round(16.0 * probe.scale)
    topmost(probe.hwnd, True)
    unhover(probe)
    deadline = time.monotonic() + 1.5
    while time.monotonic() < deadline and not near(screen_pixel(x, y), LIGHT_PAGE):
        time.sleep(0.01)
    time.sleep(0.1)
    u.SetCursorPos(left + width // 2, top + height // 2)
    samples = []
    start = time.perf_counter()
    while time.perf_counter() - start < seconds:
        samples.append((time.perf_counter() - start, screen_pixel(x, y)))
    return samples


def check_fade(probe):
    """The fill ramps over the 83 ms `BrushTransition` instead of jumping."""
    unhover(probe)
    node = link(probe, COUNTING)
    samples = ramp(probe, node)
    between = [
        (elapsed, pixel) for elapsed, pixel in samples
        if not near(pixel, LIGHT_PAGE) and not near(pixel, LIGHT_FILL_HOVER)
    ]
    assert between, (
        'the fill jumped to its hover value: '
        f'{len(samples)} samples, all page or final'
    )
    assert near(samples[-1][1], LIGHT_FILL_HOVER), (
        f'the fade never finished: it ends on {samples[-1][1]}'
    )
    unhover(probe)


def check_instant_fade(probe):
    """Reduced motion drops the 83 ms fill transition.

    With the transition the fill passes through values between the page and the
    hover colour; without it the pointer's first painted frame is already the
    hover colour and no sample ever lands in between.
    """
    unhover(probe)
    node = link(probe, COUNTING)
    samples = ramp(probe, node)
    between = [
        (elapsed, pixel) for elapsed, pixel in samples
        if not near(pixel, LIGHT_PAGE) and not near(pixel, LIGHT_FILL_HOVER)
    ]
    assert not between, (
        f'reduced motion still fades: {len(between)} samples between the page and '
        f'the hover fill, the first at {between[0][0] * 1000:.0f} ms'
    )
    assert near(samples[-1][1], LIGHT_FILL_HOVER), (
        f'the fill never reached the hover colour: it ends on {samples[-1][1]}'
    )
    unhover(probe)


def exercise(probe):
    check_roles(probe)
    check_box(probe)
    check_rest(probe)
    check_disabled_colour(probe)
    check_hover(probe)
    check_fade(probe)
    check_pressed(probe)
    check_click(probe)
    check_keyboard(probe)
    check_disabled(probe)
    check_no_hint(probe)
    check_rest(probe)


def exercise_dark(probe):
    check_roles(probe)
    check_box(probe)
    check_rest(probe, dark=True)
    check_hover(probe, dark=True)
    check_pressed(probe, dark=True)
    check_rest(probe, dark=True)


def exercise_contrast(probe):
    assert not one(probe, 'Dark theme')['enabled'], 'contrast must take precedence over preview theme'
    node = link(probe, COUNTING)
    hover(probe, COUNTING)
    text = glyph(probe, node)
    assert text[0] > 200 and text[1] > 200 and text[2] < 80, (
        f'a high-contrast link draws {text}, not the system highlight'
    )
    unhover(probe)


def render(flags, out, name, exercise_case):
    log = out / f'{name}-stderr.txt'
    with log.open('wb') as errors:
        app, hwnd = launch(flags, errors)
        automation = None
        try:
            automation = Automation(hwnd, errors)
            probe = Probe(hwnd, out, automation)
            exercise_case(probe)
            probe.capture(name)
        finally:
            try:
                if automation is not None:
                    automation.close()
            finally:
                close_app(app, hwnd)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('--out', type=Path, default=ROOT / 'target' / 'windows-hyperlink')
    arguments = parser.parse_args()
    arguments.out.mkdir(parents=True, exist_ok=True)
    render(['--light'], arguments.out, 'light', exercise)
    render(['--dark'], arguments.out, 'dark', exercise_dark)
    render(['--high-contrast-preview'], arguments.out, 'contrast', exercise_contrast)
    render(['--light', '--reduced-motion'], arguments.out, 'reduced-motion', check_instant_fade)
    print('HyperlinkButton specimen: role, box, text states, fill transition, disabled state, '
          'keyboard and the missing destination hint passed')


if __name__ == '__main__':
    sys.exit(main())
