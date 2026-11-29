"""Exercise NSH Gallery navigation, search and Windows title-bar hit testing."""

import argparse
import ctypes as c
from ctypes import wintypes as w
from pathlib import Path
import subprocess

from smoke_unified_windows import GalleryAutomation, client_point, click_node, find_gallery, save
from smoke_windows import Probe, ROOT, capture, click, close_app, differs, eventually, has_focus, helpers, named, u

SEARCH = 'Search components'
TOGGLE = 'Toggle navigation'
BACK = 'Go back'
PANE = 'Component navigation'
EDITOR = 'Display name'


def resize(probe, logical_width):
    resize_window = u.SetWindowPos
    resize_window.argtypes = [w.HWND, w.HWND, c.c_int, c.c_int, c.c_int, c.c_int, w.UINT]
    resize_window.restype = w.BOOL
    _, height = helpers['client_size'](probe.hwnd)
    flags = 0x0002 | 0x0004 | 0x0010  # NOMOVE | NOZORDER | NOACTIVATE
    assert resize_window(probe.hwnd, None, 0, 0, round(logical_width * probe.scale), height, flags)


def caption_hit(probe, x, y):
    send_message = u.SendMessageW
    send_message.argtypes = [w.HWND, w.UINT, w.WPARAM, w.LPARAM]
    send_message.restype = w.LPARAM
    ox, oy = helpers['client_origin'](probe.hwnd)
    point = ((ox + x) & 0xffff) | (((oy + y) & 0xffff) << 16)
    return send_message(probe.hwnd, 0x0084, 0, point)  # WM_NCHITTEST


def check_docked_content_edge(probe, contrast_preview):
    frame = capture(probe.hwnd, output_size=None)
    x, y = (round(value * probe.scale) for value in (220, 48))
    border = (255, 255, 255) if contrast_preview else (224, 224, 224)

    def near_border(px, py, tolerance=8):
        return max(abs(actual - expected) for actual, expected in
                   zip(frame.getpixel((px, py)), border)) <= tolerance

    inset = round(16 * probe.scale)
    assert near_border(x + inset, y), 'Missing top edge after the rounded corner'
    for row in (y + inset, frame.height - inset):
        assert near_border(x, row), 'Missing vertical divider beside the docked navigation'
    backdrop = frame.getpixel((x - 1, y))
    corner = frame.getpixel((x, y))
    assert max(abs(a - b) for a, b in zip(corner, backdrop)) <= 6, 'Corner did not expose the backdrop'
    # Curved strokes blend more with the backdrop than the straight edges do.
    arc_tolerance = 64 if contrast_preview else 8
    arc_points = range(1, round(5 * probe.scale) + 1)
    assert any(near_border(x + dx, y + dy, arc_tolerance)
               for dx in arc_points for dy in arc_points), 'Border did not follow the corner'


def check_overlay_corners(closed, overlay, scale, contrast_preview):
    right = round(220 * scale) - 1
    inset = round(16 * scale)
    arc = range(1, round(6 * scale) + 1)
    border = 255 if contrast_preview else 224
    arc_tolerance = 64 if contrast_preview else 8

    def near_border(x, y, tolerance=8):
        return max(abs(channel - border) for channel in overlay.getpixel((x, y))) <= tolerance

    for name, y, inward in (('top', round(48 * scale), 1), ('bottom', overlay.height - 1, -1)):
        assert overlay.getpixel((right, y)) == closed.getpixel((right, y)), f'{name} corner covered the page'
        assert near_border(right - inset, y), f'Missing {name} edge beside the corner'
        assert near_border(right, y + inward * inset), f'Missing right edge beside the {name} corner'
        assert any(near_border(right - dx, y + inward * dy, arc_tolerance)
                   for dx in arc for dy in arc), f'Missing {name} curved border'


def exercise(probe, contrast_preview):
    def tree():
        return probe.automation.request('tree')

    def shown(name, role=None):
        return eventually(lambda: named(tree(), name, role), f'{name!r} did not appear')

    def hidden(name):
        eventually(lambda: not named(tree(), name), f'{name!r} still in the UIA tree')

    def focused(name):
        eventually(lambda: has_focus(tree(), name), f'{name!r} did not receive focus')

    def select(page):
        click_node(probe, f'Show {page} samples', 'Button')
        focused(page)

    def search(query):
        click_node(probe, SEARCH, 'Edit')
        focused(SEARCH)
        probe.type_text(query)
        eventually(lambda: named(tree(), SEARCH, 'Edit')[0]['value'] == query,
                   f'The native search field did not receive {query!r}')

    shown(PANE)
    shown('Primary')
    assert not shown(BACK)[0]['enabled']
    width, _ = helpers['client_size'](probe.hwnd)
    assert caption_hit(probe, round(width * 0.77), round(24 * probe.scale)) == 2, 'Missing drag region'
    assert caption_hit(probe, width - round(16 * probe.scale), round(24 * probe.scale)) == 20, 'Missing native close hit target'
    assert caption_hit(probe, *client_point(probe, TOGGLE, 'Button')) == 1, 'Drag region intercepts navigation'
    assert caption_hit(probe, *client_point(probe, SEARCH, 'Edit')) == 1, 'Drag region intercepts search'
    if contrast_preview:
        frame = capture(probe.hwnd, output_size=None)
        # The three caption glyphs need visible light strokes over the black preview.
        for offset in (23, 69, 115):
            x = width - round(offset * probe.scale)
            y = round(24 * probe.scale)
            area = frame.crop((x - 13, y - 13, x + 13, y + 13))
            visible = any(min(pixel) > 96 for pixel in area.get_flattened_data())
            assert visible, f'Caption glyph at {offset} DIP is invisible in the contrast preview'
    check_docked_content_edge(probe, contrast_preview)
    save(probe, 'docked')

    select('Button')
    hidden('Select all channels')
    click_node(probe, 'Primary', 'Button')
    shown('Activations: 1 · Primary')
    search('text input')
    shown('Show TextInput samples')
    hidden('Show Button samples')
    save(probe, 'search-filtered')
    probe.key(0x0d)  # Enter activates the first match.
    focused('TextInput')
    hidden('Primary')
    click_node(probe, EDITOR, 'Edit')
    focused(EDITOR)
    probe.type_text('Fluent 文字')
    shown('Selection 9–9')
    select('Button')
    shown('Activations: 1 · Primary')
    click_node(probe, BACK, 'Button')
    focused('TextInput')
    assert shown(EDITOR, 'Edit')[0]['value'] == 'Fluent 文字'

    search('zzzzz')
    shown('No matching components')
    probe.key(0x0d)
    shown('No matching components')
    probe.key(0x1b)
    focused(TOGGLE)
    hidden('No matching components')
    assert shown(SEARCH)[0]['value'] == ''

    click_node(probe, TOGGLE, 'Button')
    hidden(PANE)
    shown(EDITOR)
    resize(probe, 560)
    editor_point = eventually(lambda: client_point(probe, EDITOR, 'Edit'), 'Background editor not visible')
    save(probe, 'narrow-closed')
    closed_frame = capture(probe.hwnd, output_size=None)
    click_node(probe, TOGGLE, 'Button')
    shown(PANE)
    hidden(EDITOR)
    assert not shown(BACK)[0]['enabled']
    focused(TOGGLE)
    probe.key(0x09)  # Tab moves through title bar and sidebar only.
    focused(SEARCH)
    probe.key(0x09)
    focused('Show Overview samples')
    for page in ('Button', 'Checkbox', 'RadioGroup', 'Switch', 'TextInput',
                 'Feedback form', 'Dialog', 'Carousel'):
        probe.key(0x09)
        focused(f'Show {page} samples')
    probe.key(0x09)
    focused(TOGGLE)
    save(probe, 'overlay')
    overlay_frame = capture(probe.hwnd, output_size=None)
    right_of_pane = (round(230 * probe.scale), round(64 * probe.scale),
                     overlay_frame.width - round(20 * probe.scale), overlay_frame.height)
    assert not differs(closed_frame, overlay_frame, right_of_pane), 'The pane changed the exposed page'
    check_overlay_corners(closed_frame, overlay_frame, probe.scale, contrast_preview)
    probe.key(0x1b)
    hidden(PANE)
    focused(TOGGLE)
    shown(EDITOR)

    click_node(probe, TOGGLE, 'Button')
    shown(PANE)
    assert editor_point[0] > round(220 * probe.scale), 'Editor is under the pane'
    click(probe.hwnd, *editor_point)
    hidden(PANE)
    focused(TOGGLE)
    assert shown(EDITOR, 'Edit')[0]['value'] == 'Fluent 文字'

    search('combobox')
    shown(PANE)
    hidden(EDITOR)
    select('Feedback form')
    hidden(PANE)
    shown('Feedback category')
    resize(probe, 1040)
    hidden(PANE)  # The previously closed docked pane stays closed.
    click_node(probe, TOGGLE, 'Button')
    shown(PANE)
    shown('Feedback category')
    save(probe, 'redocked')
    print('Navigation: native hit targets, routing, search, state retention and narrow pane passed', flush=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--exe', type=Path, default=ROOT / 'target/debug/fluent-nsh-gallery.exe')
    parser.add_argument('--out', type=Path, default=ROOT / 'target/windows-navigation-smoke')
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
                exercise(probe, args.contrast_preview)
            except AssertionError:
                save(probe, 'failure')
                raise
        finally:
            try:
                if automation is not None:
                    automation.close()
            finally:
                close_app(app, hwnd)


if __name__ == '__main__':
    main()
