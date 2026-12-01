"""Exercise Basic input -> Button in the native NSH gallery.

The page is the WinUI 3 Gallery Button page written against Fluent NSH's public
button entries: a text button with a disable option, a graphic button, the
built-in styles and long text that wraps. The Source code panel is a
disclosure whose trigger names its state.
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
COLLAPSED = 'Toggle text button source code, collapsed'
EXPANDED = 'Toggle text button source code, expanded'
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


def scroll_pane_to(probe, name, role=None):
    for _ in range(24):
        if client_point(probe, name, role):
            return
        wheel_over(probe, 0.1, 0.5, 1)
    raise AssertionError(f'{name!r} never came into the sidebar')


def scroll_to(probe, name, role=None):
    for _ in range(24):
        if client_point(probe, name, role):
            return
        wheel(probe, 1)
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


def text_example(probe):
    shown(probe, NO_CLICKS)
    assert nodes(probe, TEXT_BUTTON, 'Button'), 'the text button is not a Button'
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
    # NSH 0.7.2's button publishes no expanded state, so the trigger carries
    # it in its name: collapsed and expanded are two names of one button.
    found = shown(probe, COLLAPSED, 'Button')
    assert found[0]['expanded'] is None, found[0]
    click(probe, COLLAPSED)
    shown(probe, EXPANDED, 'Button')
    has_text(probe, 'fluent_button(')
    save(probe, 'source-open')

    # The trigger takes the keyboard, and Space closes the panel again.
    probe.key(0x20)
    shown(probe, COLLAPSED, 'Button')
    gone(probe, 'fluent_button(')

    click(probe, COLLAPSED)
    shown(probe, EXPANDED, 'Button')
    click(probe, COPY)
    shown(probe, COPIED)
    snippet = eventually(
        lambda: clipboard_text() if 'fluent_button(' in clipboard_text() else None,
        'the clipboard did not hold the snippet',
    )
    assert 'ButtonAppearance::Secondary,' in snippet, snippet
    assert 'false,' in snippet, snippet

    # The snippet follows the option: disable the text button, copy again.
    click(probe, DISABLE)
    eventually(
        lambda: nodes(probe, TEXT_BUTTON, 'Button')
        and not nodes(probe, TEXT_BUTTON, 'Button')[0]['enabled'],
        'the text button stayed enabled',
    )
    click(probe, COPY)
    eventually(
        lambda: 'true,' in clipboard_text(),
        'the snippet kept the enabled configuration',
    )
    click(probe, DISABLE)
    save(probe, 'source-copied')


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
    scroll_pane_to(probe, 'Settings', 'Button')
    click(probe, 'Settings', 'Button')
    click(probe, 'App theme, Dark', 'ComboBox')
    eventually(lambda: nodes(probe, 'Light'), 'the theme menu did not open')
    click(probe, 'Light')
    eventually(lambda: max(pixels(probe, (700, 900))) > 200, 'the page stayed dark')


def contrast(probe):
    shown(probe, TEXT_BUTTON, 'Button')
    assert max(pixels(probe, (700, 900))) < 40, 'the high contrast page is not black'
    click(probe, TEXT_BUTTON)
    shown(probe, FIRST_CLICK)
    save(probe, 'contrast')


def exercise(probe, mode):
    open_page(probe)
    if mode == 'contrast':
        contrast(probe)
        return
    text_example(probe)
    graphic_example(probe)
    source_panel(probe)
    styles_and_wrapping(probe)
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
