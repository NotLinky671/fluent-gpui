"""Exercise Basic input -> Button in the native NSH gallery.

The page is the WinUI 3 Gallery Button page written against Fluent NSH's public
button entries: a text button with a disable option, a graphic button, the
built-in styles and long text that wraps. The Source code panel exposes a
stable Button name and the native ExpandCollapse state.
"""

import argparse
import ctypes as c
from ctypes import wintypes as w
from pathlib import Path
import subprocess
import sys
import time

from smoke_navigation_windows import resize
from smoke_unified_windows import (
    GalleryAutomation,
    click_node,
    client_point,
    find_gallery,
    save,
)
from smoke_windows import Probe, ROOT, capture, eventually, helpers, named, post

TEXT_BUTTON = 'Standard button'
GRAPHIC_BUTTON = 'Graphic button example'
PRIMARY_BUTTON = 'Primary style button'
SUBTLE_BUTTON = 'Subtle style button'
DISABLE = 'Disable button'
NO_CLICKS = 'No clicks yet'
FIRST_CLICK = 'You clicked: Standard button'
SECOND_CLICK = 'You clicked: Standard button · 2 clicks'
GRAPHIC_CLICK = 'You clicked: Graphic button'
GRAPHIC_SECOND = 'You clicked: Graphic button · 2 clicks'
SOURCE = 'Toggle text button source code'
COPY = 'Copy text button source code'
COPIED = 'Copied to the clipboard'


def tree(probe):
    return probe.automation.request('tree')


def nodes(probe, name, role=None):
    return named(tree(probe), name, role)


def shown(probe, name, role=None):
    return eventually(lambda: nodes(probe, name, role), f'{name!r} did not appear')


def gone(probe, name):
    eventually(lambda: not nodes(probe, name), f'{name!r} stayed in the UI Automation tree')


def has_text(probe, fragment):
    return eventually(
        lambda: any(fragment in node['name'] for node in tree(probe)),
        f'no text held {fragment!r}',
    )


def scroll_until_text(probe, fragment):
    for _ in range(24):
        if any(fragment in node['name'] for node in tree(probe)):
            return
        wheel(probe, 1)
    raise AssertionError(f'no text held {fragment!r} after scrolling')


def click(probe, name, role=None):
    click_node(probe, name, role)


def wheel(probe, notches):
    """Scroll the page, with the pointer over its content, not the pane."""
    width, height = helpers.client_size(probe.hwnd)
    x, y = round(width * 0.72), round(height * 0.55)
    where = (x & 0xffff) | ((y & 0xffff) << 16)
    post(probe.hwnd, 0x0200, 0, x | (y << 16))
    for _ in range(notches):
        post(probe.hwnd, 0x020a, (-120 & 0xffff) << 16, where)
        time.sleep(0.03)


def wheel_over(probe, x_share, y_share, notches):
    width, height = helpers.client_size(probe.hwnd)
    x, y = round(width * x_share), round(height * y_share)
    where = (x & 0xffff) | ((y & 0xffff) << 16)
    post(probe.hwnd, 0x0200, 0, x | (y << 16))
    for _ in range(notches):
        post(probe.hwnd, 0x020a, (-120 & 0xffff) << 16, where)
        time.sleep(0.03)


def scroll_to_top(probe):
    """`wheel` only turns downwards, so the page needs its own rewind."""
    width, height = helpers.client_size(probe.hwnd)
    x, y = round(width * 0.72), round(height * 0.55)
    where = (x & 0xffff) | ((y & 0xffff) << 16)
    post(probe.hwnd, 0x0200, 0, x | (y << 16))
    for _ in range(10):
        post(probe.hwnd, 0x020a, (120 & 0xffff) << 16, where)
        time.sleep(0.03)


def scroll_pane_to(probe, name, role=None):
    for _ in range(24):
        if client_point(probe, name, role):
            return
        wheel_over(probe, 0.1, 0.5, 1)
    raise AssertionError(f'{name!r} never came into the sidebar')


def scroll_to(probe, name, role=None):
    origin = helpers.client_origin(probe.hwnd)[1]
    for _ in range(32):
        if client_point(probe, name, role):
            return
        # A shorter page can leave the target above the viewport after a wheel
        # tick, so walk in the direction the node actually sits.
        above = shown(probe, name, role)[0]['bounds'][1] - origin < 0
        wheel(probe, -1 if above else 1)
    raise AssertionError(f'{name!r} never came into the client area')


def clipboard_text():
    user32 = c.WinDLL('user32')
    kernel32 = c.WinDLL('kernel32')
    user32.OpenClipboard.argtypes = [w.HWND]
    user32.OpenClipboard.restype = w.BOOL
    user32.GetClipboardData.argtypes = [w.UINT]
    user32.GetClipboardData.restype = w.HANDLE
    kernel32.GlobalLock.argtypes = [w.HGLOBAL]
    kernel32.GlobalLock.restype = c.c_void_p
    kernel32.GlobalUnlock.argtypes = [w.HGLOBAL]
    for _ in range(40):
        if user32.OpenClipboard(None):
            break
        time.sleep(0.05)
    else:
        raise AssertionError('the clipboard stayed busy')
    try:
        handle = user32.GetClipboardData(13)  # CF_UNICODETEXT
        if not handle:
            return ''
        pointer = kernel32.GlobalLock(handle)
        try:
            return c.wstring_at(pointer)
        finally:
            kernel32.GlobalUnlock(handle)
    finally:
        user32.CloseClipboard()


def check_border(probe, label, top, bottom, tolerance=3):
    scroll_to_top(probe)
    scroll_to(probe, label, 'Button')
    time.sleep(0.2)
    origin = helpers.client_origin(probe.hwnd)
    viewport = helpers.client_size(probe.hwnd)[1]
    # The page shrank with the WinUI metrics, so a wheel tick can leave the last
    # row of the target below the client area; keep walking down until both rows
    # fit, then capture, so the sampled coordinates match the pixels.
    for _ in range(8):
        node = shown(probe, label, 'Button')[0]
        x, y, width, height = node['bounds']
        top_row = y - origin[1]
        if 0 <= top_row - 1 and top_row + height + 2 < viewport:
            break
        wheel(probe, 1)
        time.sleep(0.15)
    assert top_row - 1 >= 0 and top_row + height + 2 < viewport, (
        f'{label} sits outside the client area: {top_row} + {height} in {viewport}'
    )
    image = capture(probe.hwnd, output_size=None)
    node = shown(probe, label, 'Button')[0]
    x, y, width, height = node['bounds']
    left, top_row = x - origin[0], y - origin[1]
    middle = left + width // 2
    for edge, rows, want in (
        ('top', range(top_row - 1, top_row + 3), top),
        ('bottom', range(top_row + height - 1, top_row + height + 3), bottom),
    ):
        seen = [(row, image.getpixel((middle, row))) for row in rows]
        # A 1 DIP stroke sits on a fractional device row, so it may spread over
        # two rows; the expected colour has to show up on one of them.
        if not any(all(abs(got[i] - want[i]) <= tolerance for i in range(3)) for _, got in seen):
            raise AssertionError(f'{label} {edge} edge is {seen}, expected {want}')


def pixels(probe, point):
    return capture(probe.hwnd, output_size=None).getpixel(point)


def open_page(probe):
    resize(probe, 1040, 690)
    # Basic input is a group: its entries appear when the group opens.
    click(probe, 'Basic input')
    click(probe, 'Show Button samples', 'Button')
    eventually(
        lambda: any(node['focused'] and node['name'] == 'Button' for node in tree(probe)),
        'the Button page did not take the keyboard',
    )


def label_ink(probe, label):
    """Dark pixels inside a button, the probe's way to see the font weight."""
    image = capture(probe.hwnd, output_size=None)
    origin = helpers.client_origin(probe.hwnd)
    x, y, width, height = shown(probe, label, 'Button')[0]['bounds']
    left, top = x - origin[0], y - origin[1]
    interior = image.crop((left + 6, top + 6, left + width - 6, top + height - 6))
    raw = interior.tobytes()
    return sum(1 for i in range(0, len(raw), 3) if raw[i] + raw[i + 1] + raw[i + 2] < 3 * 128)


def text_example(probe):
    shown(probe, NO_CLICKS)
    assert nodes(probe, TEXT_BUTTON, 'Button'), 'the text button is not a Button'
    # WinUI's Button style sets FontWeight="Normal" at 14 DIP. Semibold used to
    # paint 1071 dark pixels here; the normal weight paints 738.
    ink = label_ink(probe, TEXT_BUTTON)
    # WinUI draws the label in Segoe UI Variable Text at 14 DIP, normal
    # weight. That paints 538 dark pixels here; the semibold weight it
    # replaced paints 766, and Microsoft YaHei UI painted 738 at the normal weight.
    assert 470 < ink < 620, f'the standard label paints {ink} dark pixels'
    click(probe, TEXT_BUTTON)
    shown(probe, FIRST_CLICK)

    click(probe, DISABLE)
    eventually(
        lambda: not nodes(probe, TEXT_BUTTON, 'Button')[0]['enabled'],
        'the disabled option left the button enabled',
    )
    save(probe, 'text-disabled')
    click(probe, TEXT_BUTTON)
    time.sleep(0.3)
    assert not nodes(probe, SECOND_CLICK), 'a disabled button still fired'
    click(probe, DISABLE)
    eventually(
        lambda: nodes(probe, TEXT_BUTTON, 'Button')[0]['enabled'],
        'the button stayed disabled',
    )
    click(probe, TEXT_BUTTON)
    shown(probe, SECOND_CLICK)
    save(probe, 'text-button')


def graphic_example(probe):
    found = shown(probe, GRAPHIC_BUTTON, 'Button')
    assert len(found) == 1, f'the graphic button has {len(found)} nodes'
    click(probe, GRAPHIC_BUTTON)
    shown(probe, GRAPHIC_CLICK)
    # The keyboard reaches it too: it holds the focus the click gave it.
    probe.key(0x20)  # Space
    shown(probe, GRAPHIC_SECOND)
    save(probe, 'graphic-button')


def source_panel(probe):
    assert disclosure_state(probe, SOURCE, 'Collapsed')['focusable']
    gone(probe, COPY)
    probe.automation.request('focus ' + SOURCE)
    focused(probe, SOURCE)
    probe.key(0x09)  # Tab must skip the collapsed copy action.
    focused(probe, GRAPHIC_BUTTON)

    click(probe, SOURCE, 'Button')
    disclosure_state(probe, SOURCE, 'Expanded')
    has_text(probe, 'fluent_button(')
    save(probe, 'source-open')
    focused(probe, SOURCE)
    probe.key(0x09)
    focused(probe, COPY)
    probe.key(0x20)
    shown(probe, COPIED)
    save_snippet(probe, 'text-enabled', 'let disabled = signal(false);')

    probe.automation.request('collapse ' + SOURCE)
    disclosure_state(probe, SOURCE, 'Collapsed')
    focused(probe, SOURCE)
    gone(probe, COPY)
    assert not any('fn example()' in node['name'] for node in tree(probe))

    click(probe, DISABLE)
    eventually(lambda: not nodes(probe, TEXT_BUTTON, 'Button')[0]['enabled'],
               'the text button stayed enabled')
    probe.automation.request('focus ' + SOURCE)
    focused(probe, SOURCE)
    probe.key(0x20)
    disclosure_state(probe, SOURCE, 'Expanded')
    click(probe, COPY, 'Button')
    save_snippet(probe, 'text-disabled', 'let disabled = signal(true);')
    click(probe, DISABLE)
    save(probe, 'source-copied')
    click(probe, SOURCE, 'Button')
    disclosure_state(probe, SOURCE, 'Collapsed')
    probe.automation.request('expand ' + SOURCE)
    disclosure_state(probe, SOURCE, 'Expanded')
    probe.key(0x20)
    disclosure_state(probe, SOURCE, 'Collapsed')


def focused(probe, name):
    return eventually(lambda: any(node['focused'] for node in nodes(probe, name, 'Button')),
                      f'{name!r} did not receive focus')


def disclosure_state(probe, name, state):
    return eventually(lambda: next((node for node in nodes(probe, name, 'Button')
                                    if node['expanded'] == state), None),
                      f'{name!r} did not report {state}')


def save_snippet(probe, filename, fragment):
    def copied():
        snippet = clipboard_text()
        return snippet if fragment in snippet else None

    snippet = eventually(copied, f'The clipboard did not hold {filename}')
    (probe.out / f'{filename}.rs').write_text(snippet, encoding='utf-8')


def copy_other_examples(probe):
    for label, filename, fragment in (
        ('graphic button', 'graphic', '"Graphic button example".into()'),
        ('built-in styles', 'styles', 'let last = signal('),
        ('long text', 'wrapping', '.max_w(px(240.0))'),
    ):
        toggle = f'Toggle {label} source code'
        copy = f'Copy {label} source code'
        scroll_to(probe, toggle, 'Button')
        click(probe, toggle, 'Button')
        disclosure_state(probe, toggle, 'Expanded')
        scroll_to(probe, copy, 'Button')
        click(probe, copy, 'Button')
        save_snippet(probe, filename, fragment)
        click(probe, toggle, 'Button')
        disclosure_state(probe, toggle, 'Collapsed')
        gone(probe, copy)


def styles_and_wrapping(probe):
    scroll_to(probe, PRIMARY_BUTTON, 'Button')
    shown(probe, SUBTLE_BUTTON, 'Button')
    click(probe, PRIMARY_BUTTON)
    shown(probe, 'Last activated: Primary style button')
    click(probe, SUBTLE_BUTTON)
    shown(probe, 'Last activated: Subtle style button')
    save(probe, 'styles')

    scroll_until_text(probe, 'too long to sit on one line')
    scroll_until_text(probe, 'capped button')
    save(probe, 'wrapping')

    # WinUI draws the border as ControlElevationBorderBrush: a 16% black band
    # that the light dictionary flips onto the bottom edge and the dark one
    # leaves along the top. The accent brush carries the flip in both themes,
    # so its 40% edge always lands along the bottom.
    check_border(probe, PRIMARY_BUTTON, (34, 120, 194), (9, 65, 113))
    check_border(probe, TEXT_BUTTON, (222, 222, 222), (182, 182, 182))


def navigation(probe):
    click(probe, 'Show Checkbox samples', 'Button')
    gone(probe, TEXT_BUTTON)
    click(probe, 'Show Button samples', 'Button')
    eventually(
        lambda: any(node['focused'] and node['name'] == 'Button' for node in tree(probe)),
        'returning did not focus the heading',
    )
    # The page state outlives the trip away.
    shown(probe, SECOND_CLICK)
    save(probe, 'returned')


def narrow(probe):
    resize(probe, 560, 690)
    eventually(
        lambda: nodes(probe, TEXT_BUTTON, 'Button'),
        'the text button left the narrow window',
    )
    click(probe, TEXT_BUTTON)
    shown(probe, 'You clicked: Standard button · 3 clicks')
    save(probe, 'narrow')
    resize(probe, 1040, 690)


def dark(probe):
    scroll_pane_to(probe, 'Settings', 'Button')
    click(probe, 'Settings', 'Button')
    click(probe, 'App theme, Light', 'ComboBox')
    eventually(lambda: nodes(probe, 'Dark'), 'the theme menu did not open')
    click(probe, 'Dark')
    eventually(
        lambda: nodes(probe, 'App theme, Dark', 'ComboBox'),
        'the theme did not turn dark',
    )
    click(probe, 'Show Button samples', 'Button')
    eventually(lambda: max(pixels(probe, (700, 900))) < 90, 'the page stayed light')
    save(probe, 'dark')
    scroll_to(probe, TEXT_BUTTON, 'Button')
    check_border(probe, TEXT_BUTTON, (53, 53, 53), (48, 48, 48))
    scroll_to(probe, PRIMARY_BUTTON, 'Button')
    check_border(probe, PRIMARY_BUTTON, (36, 107, 170), (15, 81, 141))
    scroll_pane_to(probe, 'Settings', 'Button')
    click(probe, 'Settings', 'Button')
    click(probe, 'App theme, Dark', 'ComboBox')
    eventually(lambda: nodes(probe, 'Light'), 'the theme menu did not open')
    click(probe, 'Light')
    eventually(lambda: max(pixels(probe, (700, 900))) > 200, 'the page stayed dark')


def contrast(probe):
    shown(probe, TEXT_BUTTON, 'Button')
    assert max(pixels(probe, (700, 900))) < 40, 'the high contrast page is not black'
    # In a high contrast theme the elevation border gives way to the text ink,
    # so the edge is white against a black button rather than a faint veil.
    image = capture(probe.hwnd, output_size=None)
    origin = helpers.client_origin(probe.hwnd)
    node = shown(probe, TEXT_BUTTON, 'Button')[0]
    x, y, width, height = node['bounds']
    left, top = x - origin[0], y - origin[1]
    # The stroke sits on a fractional device row at 150% DPI, so it may be
    # spread over two rows; one of them has to be the full ink.
    rows = [(row, image.getpixel((left + width // 2, row)))
            for row in range(top - 1, top + 3)]
    assert any(min(colour) > 200 for _, colour in rows), (
        f'the high contrast edge is {rows}, expected the ink')
    click(probe, TEXT_BUTTON)
    shown(probe, FIRST_CLICK)
    save(probe, 'contrast')


def exercise(probe, mode):
    open_page(probe)
    if mode == 'contrast':
        contrast(probe)
        print('Button: the high contrast preview passed', flush=True)
        return
    text_example(probe)
    graphic_example(probe)
    source_panel(probe)
    styles_and_wrapping(probe)
    scroll_to_top(probe)
    copy_other_examples(probe)
    navigation(probe)
    narrow(probe)
    dark(probe)
    print('Button: examples, disable, keyboard, disclosure, clipboard, states and themes passed',
          flush=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--exe', type=Path, default=ROOT / 'target/debug/fluent-nsh-gallery.exe')
    parser.add_argument('--out', type=Path, default=ROOT / 'target/windows-button-smoke')
    parser.add_argument('--contrast-preview', action='store_true')
    args = parser.parse_args()
    args.out.mkdir(parents=True, exist_ok=True)
    flags = ['--high-contrast-preview'] if args.contrast_preview else []
    with (args.out / 'native.log').open('wb') as log:
        app = subprocess.Popen([str(args.exe.resolve()), *flags], stdout=log, stderr=log)
        hwnd = automation = None
        try:
            hwnd = eventually(lambda: find_gallery(app.pid), 'Gallery did not open', 15)
            automation = GalleryAutomation(hwnd, log)
            probe = Probe(hwnd, args.out, automation)
            try:
                exercise(probe, 'contrast' if args.contrast_preview else 'light')
            except AssertionError:
                save(probe, 'failure')
                raise
        finally:
            try:
                if automation is not None:
                    automation.close()
            finally:
                close = getattr(sys.modules['smoke_windows'], 'close_app')
                close(app, hwnd)


if __name__ == '__main__':
    main()
