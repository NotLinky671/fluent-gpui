"""Exercise NSH Gallery navigation, theme, and native Windows window backdrops."""

import argparse
from contextlib import contextmanager
import ctypes as c
from ctypes import wintypes as w
from pathlib import Path
import subprocess
import sys

from PIL import ImageFilter, ImageStat

from smoke_unified_windows import GalleryAutomation, client_point, click_node, find_gallery, save
from smoke_windows import Probe, ROOT, capture, click, close_app, differs, eventually, has_focus, helpers, named, post, u

SEARCH = 'Search components'
TOGGLE = 'Toggle navigation'
BACK = 'Go back'
PANE = 'Component navigation'
BASIC_INPUT = 'Basic input'
BUTTON_ENTRY = 'Show Button samples'
EDITOR = 'Display name'
SETTINGS = 'Settings'
THEME_LIGHT = 'App theme, Light'
THEME_DARK = 'App theme, Dark'
BACKDROP = 'Window backdrop, '
PANE_WIDTH = 320
RAIL_WIDTH = 48
DWM_BACKDROPS = {'Solid': 1, 'Mica': 2, 'Acrylic': 3, 'Mica Alt': 4}


def window_backdrop(hwnd):
    query = c.WinDLL('dwmapi').DwmGetWindowAttribute
    query.argtypes = [w.HWND, w.DWORD, c.POINTER(c.c_int), w.DWORD]
    query.restype = c.c_long
    value = c.c_int()
    result = query(hwnd, 38, c.byref(value), c.sizeof(value))  # DWMWA_SYSTEMBACKDROP_TYPE
    assert result == 0, f'DwmGetWindowAttribute failed: {result & 0xffffffff:#010x}'
    return value.value


NAV_PAGES = ('Overview', 'Button', 'Checkbox', 'RadioGroup', 'Switch', 'TextInput',
             'Feedback form', 'Dialog', 'Carousel', 'Icons')


def resize(probe, logical_width, logical_height=None):
    resize_window = u.SetWindowPos
    resize_window.argtypes = [w.HWND, w.HWND, c.c_int, c.c_int, c.c_int, c.c_int, w.UINT]
    resize_window.restype = w.BOOL
    get_window_rect = u.GetWindowRect
    get_window_rect.argtypes, get_window_rect.restype = [w.HWND, c.POINTER(w.RECT)], w.BOOL
    outer = w.RECT()
    assert get_window_rect(probe.hwnd, c.byref(outer))
    client_width, client_height = helpers.client_size(probe.hwnd)
    width = round(logical_width * probe.scale) + outer.right - outer.left - client_width
    height = outer.bottom - outer.top
    if logical_height is not None:
        height += round(logical_height * probe.scale) - client_height
    flags = 0x0002 | 0x0004 | 0x0010  # NOMOVE | NOZORDER | NOACTIVATE
    assert resize_window(probe.hwnd, None, 0, 0, width, height, flags)


def caption_hit(probe, x, y):
    send_message = u.SendMessageW
    send_message.argtypes = [w.HWND, w.UINT, w.WPARAM, w.LPARAM]
    send_message.restype = w.LPARAM
    ox, oy = helpers.client_origin(probe.hwnd)
    point = ((ox + x) & 0xffff) | (((oy + y) & 0xffff) << 16)
    return send_message(probe.hwnd, 0x0084, 0, point)  # WM_NCHITTEST


def check_chrome_icon(probe, point, name, *, striped=False):
    frame = capture(probe.hwnd, output_size=None)
    x, y = point
    radius = round(10 * probe.scale)
    area = frame.crop((x - radius, y - radius, x + radius, y + radius))
    background = area.getpixel((0, 0))
    ink = [
        (col, row)
        for row in range(area.height)
        for col in range(area.width)
        if max(abs(a - b) for a, b in zip(area.getpixel((col, row)), background)) > 64
    ]
    assert ink, f'{name} did not render in the title bar'
    cols, rows = zip(*ink)
    width = (max(cols) - min(cols) + 1) / probe.scale
    # The authored viewBox is 16 DIP, but the paths span only 12 DIP.
    assert 10 <= width <= 14, f'{name} should be a 12 DIP SVG path, got {width:.1f} DIP'
    if striped:
        rows = set(rows)
        assert sum(row - 1 not in rows for row in rows) == 3, 'Menu glyph does not have three separate strokes'


def sidebar_icon_point(probe, page, nodes):
    label = BASIC_INPUT if page == BASIC_INPUT else f'Show {page} samples'
    entries = named(nodes, label, 'Button')
    assert len(entries) == 1, f'Expected one accessible navigation button for {page}'
    left, top, _, height = entries[0]['bounds']
    ox, oy = helpers.client_origin(probe.hwnd)
    return round(left - ox + 29 * probe.scale), round(top - oy + height / 2)


def check_sidebar_icons(probe, nodes, selected, contrast_preview):
    frame = capture(probe.hwnd, output_size=None)
    icon_half = round(10 * probe.scale)
    for page in ('Overview', BASIC_INPUT, *NAV_PAGES[1:]):
        x, y = sidebar_icon_point(probe, page, nodes)
        icon = frame.crop((x - icon_half, y - icon_half, x + icon_half, y + icon_half))
        gutter = frame.crop((x + round(11 * probe.scale), y - icon_half,
                             x + round(17 * probe.scale), y + icon_half))
        background = gutter.getpixel((0, 0))

        def is_ink(pixel):
            return max(abs(a - b) for a, b in zip(pixel, background)) > 64

        ink = [pixel for pixel in icon.get_flattened_data() if is_ink(pixel)]
        assert ink, f'{page} has no visible icon in the sidebar'
        assert not any(map(is_ink, gutter.get_flattened_data())), f'{page} has no icon-to-label gap'
        if contrast_preview:
            # The selected high-contrast row uses dark-on-highlight; others are light-on-black.
            assert any(max(pixel) < 48 if page == selected else min(pixel) > 207
                       for pixel in ink), f'{page} icon does not follow the high-contrast foreground'


def check_basic_input_chevron(probe, entry):
    left, top, width, height = entry['bounds']
    ox, oy = helpers.client_origin(probe.hwnd)
    right = left + width - ox
    center = top + height / 2 - oy
    frame = capture(probe.hwnd, output_size=None)
    area = frame.crop((round(right - 25 * probe.scale), round(center - 7 * probe.scale),
                       round(right - 4 * probe.scale), round(center + 7 * probe.scale)))
    background = area.getpixel((0, 0))
    ink = [x for x in range(area.width) for y in range(area.height)
           if max(abs(a - b) for a, b in zip(area.getpixel((x, y)), background)) > 64]
    assert ink, 'Basic input chevron did not render'
    width = (max(ink) - min(ink) + 1) / probe.scale
    # The SVG path spans 10 of its 16 authoring units and is drawn in a 12 DIP box.
    assert 6 <= width <= 9, f'Basic input chevron path should span about 7.5 DIP, got {width:.1f} DIP'


def check_sidebar_fill(probe, entry, theme, *, selected=True, hovered=False, pressed=False):
    left, top, width, height = entry['bounds']
    ox, oy = helpers.client_origin(probe.hwnd)
    right = left + width - ox
    y = round(top - oy + height / 2)
    inset = 24 if entry['name'] == BASIC_INPUT else 16
    inside = right - round(inset * probe.scale)
    # Sample the pane left of the row, at the same height: the row fills its own
    # bounds, so the pill's base is only visible outside them.
    backdrop_x = left - ox - round(4 * probe.scale)

    def matches():
        frame = capture(probe.hwnd, output_size=None)
        backdrop = frame.getpixel((backdrop_x, y))
        if not (selected or hovered):
            expected = backdrop
        elif theme == 'contrast':
            expected = (255, 255, 0)
        else:
            overlay = 255 if theme == 'dark' else 0
            secondary, tertiary = (15, 10) if theme == 'dark' else (9, 6)
            alpha = tertiary if pressed or (selected and hovered) else secondary
            expected = tuple(round((channel * (255 - alpha) + overlay * alpha) / 255)
                             for channel in backdrop)
        # A hovered row should have the same fill at its edge and in its interior.
        samples = (inside, right - 1) if hovered else (inside,)
        # The dark Mica backdrop is blue-leaning, and the tint under a row drifts
        # by up to five levels from the pane beside it; the fill itself is still
        # 10-15 levels, so a wider band keeps the check meaningful.
        tolerance = 6 if theme == 'dark' else 2
        return all(abs(a - b) <= tolerance for x in samples
                   for a, b in zip(frame.getpixel((x, y)), expected))

    eventually(matches, f'{entry["name"]} fill differs in {theme} '
                        f'(selected={selected}, hovered={hovered}, pressed={pressed})')


@contextmanager
def desktop_hover(probe, inside, outside):
    window_at = u.WindowFromPoint
    window_at.argtypes, window_at.restype = [w.POINT], w.HWND
    cursor_position = u.GetCursorPos
    cursor_position.argtypes, cursor_position.restype = [c.POINTER(w.POINT)], w.BOOL
    move_cursor = u.SetCursorPos
    move_cursor.argtypes, move_cursor.restype = [c.c_int, c.c_int], w.BOOL
    previous = w.POINT()
    assert cursor_position(c.byref(previous)), 'Cannot read the Windows cursor position'

    def move_to(point):
        assert window_at(w.POINT(*point)) == probe.hwnd, 'The Gallery hover target is covered'
        assert move_cursor(*point), 'Cannot move the Windows cursor'

    try:
        # NSH checks the desktop cursor when Windows sends a mouse-leave message.
        move_to(outside)
        yield move_to
    finally:
        current = w.POINT()
        if cursor_position(c.byref(current)) and (current.x, current.y) in (inside, outside):
            move_cursor(previous.x, previous.y)


def check_chrome_hover(probe, entry, theme):
    left, top, width, height = entry['bounds']
    x, y = round(left + width / 2), round(top + height / 2)
    inside = (x, y)
    outside = (round(left + width + 2 * probe.scale), y)
    ox, oy = helpers.client_origin(probe.hwnd)
    samples = [round(edge - ox) for edge in (left + 6 * probe.scale, left + width - 6 * probe.scale)]
    name = entry['name']

    def matches(hovered):
        frame = capture(probe.hwnd, output_size=None)
        backdrop = frame.getpixel((outside[0] - ox, y - oy))
        if not hovered or not entry['enabled']:
            expected = backdrop
        elif theme == 'contrast':
            expected = (255, 255, 0)
        else:
            overlay, alpha = (255, 15) if theme == 'dark' else (0, 9)
            expected = tuple(round((channel * (255 - alpha) + overlay * alpha) / 255)
                             for channel in backdrop)
        return all(abs(a - b) <= 2 for col in samples
                   for a, b in zip(frame.getpixel((col, y - oy)), expected))

    with desktop_hover(probe, inside, outside) as move_to:
        eventually(lambda: matches(False), f'{name} does not clear its {theme} hover fill')
        move_to(inside)
        eventually(lambda: matches(True), f'{name} has an incorrect {theme} hover fill')
        if theme == 'contrast' and entry['enabled']:
            frame = capture(probe.hwnd, output_size=None)
            radius = round(7 * probe.scale)
            glyph = frame.crop((x - ox - radius, y - oy - radius, x - ox + radius, y - oy + radius))
            assert any(max(pixel) < 48 for pixel in glyph.get_flattened_data()), (
                f'{name} needs a dark icon over its high-contrast highlight')
        move_to(outside)
        eventually(lambda: matches(False), f'{name} does not clear its {theme} hover fill')


def check_sidebar_hover(probe, entry, theme, stage, *, selected):
    left, top, width, height = entry['bounds']
    y = round(top + height / 2)
    inside = (round(left + width - 16 * probe.scale), y)
    outside = (round(left + width + 3 * probe.scale), y)
    with desktop_hover(probe, inside, outside) as move_to:
        move_to(inside)
        check_sidebar_fill(probe, entry, theme, selected=selected, hovered=True)
        if theme == 'contrast':
            frame = capture(probe.hwnd, output_size=None)
            ox, oy = helpers.client_origin(probe.hwnd)
            radius = round(10 * probe.scale)
            for start, end in [(19, 39), (41, 110)]:
                area = frame.crop((round(left - ox + start * probe.scale), y - oy - radius,
                                   round(left - ox + end * probe.scale), y - oy + radius))
                assert any(max(pixel) < 48 for pixel in area.get_flattened_data()), (
                    'High-contrast hover needs dark text and icon over the highlight')
        save(probe, stage)
        move_to(outside)
        check_sidebar_fill(probe, entry, theme, selected=selected)


def check_sidebar_press(probe, entry, theme, stage):
    """Holding the pointer down on an item paints SubtleFillColorTertiary."""
    if theme == 'contrast':
        return
    left, top, width, height = entry['bounds']
    x = round(left + width - 16 * probe.scale)
    y = round(top + height / 2)
    previous = w.POINT()
    assert u.GetCursorPos(c.byref(previous)), 'Cannot read the Windows cursor position'
    assert u.SetCursorPos(x, y), 'Cannot move the Windows cursor'
    u.mouse_event(0x0002, 0, 0, 0, 0)
    try:
        check_sidebar_fill(probe, entry, theme, selected=True, hovered=True, pressed=True)
        save(probe, stage)
    finally:
        u.mouse_event(0x0004, 0, 0, 0, 0)
        u.SetCursorPos(previous.x, previous.y)


def check_content_edge(probe, theme, pane_width=PANE_WIDTH):
    frame = capture(probe.hwnd, output_size=None)
    x, y = (round(value * probe.scale) for value in (pane_width, 48))
    inset = round(16 * probe.scale)
    pixel = frame.getpixel
    backdrop = pixel((x - 1, y))
    edge_samples = (
        ((x + inset, y), (x + inset, y - 1)),
        ((x, y + inset), (x - 1, y + inset)),
        ((x, frame.height - inset), (x - 1, frame.height - inset)),
    )
    if theme == 'contrast':
        # The preview uses WindowColor black across the pane, content and divider.
        for point in ((x - 1, y), (x + inset, y + inset), (x, y),
                      *(point for point, _ in edge_samples)):
            assert max(pixel(point)) <= 3, f'High-contrast content edge is not black at {point}'
        return

    alpha = 25 if theme == 'dark' else 15

    def distance(first, second):
        return max(abs(a - b) for a, b in zip(first, second))

    def stroke_over(background):
        return tuple(round((255 - alpha) * channel / 255) for channel in background)

    # Inner-edge fill lets the stroke blend directly with the adjacent window backdrop.
    for point, reference in edge_samples:
        outside, stroke = pixel(reference), pixel(point)
        expected = stroke_over(outside)
        assert distance(stroke, expected) <= 2 and sum(stroke) < sum(outside), (
            f'{theme} content edge at {point} is {stroke}, expected {expected} over {outside}')
    assert distance(pixel((x, y)), backdrop) <= 2, 'Corner did not expose the backdrop'
    arc_points = range(1, round(5 * probe.scale) + 1)
    assert any(distance(pixel((x + dx, y + dy)), stroke_over(backdrop)) <= 2
               for dx in arc_points for dy in arc_points), 'Border did not follow the corner'


def check_overlay_material(closed, overlay, scale, theme, *, transparent=True):
    def dip(value):
        return round(value * scale)

    def distance(a, b):
        return max(abs(x - y) for x, y in zip(a, b))

    contrast = theme == 'contrast'
    edge = dip(PANE_WIDTH)
    exposed = (edge + dip(32), dip(64), overlay.width - dip(20), overlay.height)
    assert not differs(closed, overlay, exposed), 'The pane changed the exposed page beyond its shadow'

    shadow_point = (edge + dip(3), dip(330))
    before = closed.getpixel(shadow_point)
    after = overlay.getpixel(shadow_point)
    if contrast:
        assert after == before, 'High contrast pane cast a shadow'
    else:
        assert sum(after) <= sum(before) - 6, 'Missing shadow beside the pane'

    right = edge - 1
    inset = dip(16)
    arc = range(1, dip(6) + 1)
    alpha = 25 if theme == 'dark' else 15

    def stroke_over(background):
        return tuple(round((255 - alpha) * channel / 255) for channel in background)

    def near_border(x, y, fill, tolerance=8):
        expected = (255,) * 3 if contrast else stroke_over(overlay.getpixel(fill))
        return distance(overlay.getpixel((x, y)), expected) <= tolerance

    for name, y, inward in (('top', dip(48), 1), ('bottom', overlay.height - 1, -1)):
        cutout = overlay.getpixel((right, y))
        outside = overlay.getpixel((edge, y))
        assert distance(cutout, outside) <= 5, f'{name} corner covered the page'
        assert near_border(right - inset, y, (right - inset, y + inward * dip(4))), \
            f'Missing {name} edge beside the corner'
        assert near_border(right, y + inward * inset, (right - dip(4), y + inward * inset)), \
            f'Missing right edge beside the {name} corner'
        assert any(near_border(right - dx, y + inward * dy, (right - dip(6), y + inward * dip(6)),
                               64 if contrast else 8)
                   for dx in arc for dy in arc), f'Missing {name} curved border'

    # The right end of the TextInput heading sits behind empty pane space.
    # Blur must remove its sharp edges, but leave a broad change of tone.
    title = (dip(124), dip(63), dip(184), dip(100))
    def gradient(frame):
        x0, y0, x1, y1 = title
        return max(distance(frame.getpixel((x, y)), frame.getpixel((x + 1, y)))
                   for x in range(x0, x1) for y in range(y0, y1))

    assert gradient(closed) >= 60, 'The backdrop probe missed the heading'
    # Suppress one-pixel grain before checking for a sharp heading edge.
    assert gradient(overlay.filter(ImageFilter.GaussianBlur(1))) <= 4, (
        'A sharp page heading showed through the pane')
    near_title = overlay.getpixel((dip(166), dip(75)))
    blank = overlay.getpixel((dip(280), dip(75)))
    # A flat section of the pane must show fine grain only in Acrylic mode.
    x0, x1 = dip(210), dip(280)
    y0, y1 = dip(240), dip(260)
    grain = [distance(overlay.getpixel((x, y)), overlay.getpixel((x + 1, y)))
             for x in range(x0, x1) for y in range(y0, y1)]
    if contrast or not transparent:
        expected = 0 if contrast else (249 if theme == 'light' else 44)
        assert near_title == blank == (expected,) * 3, 'The solid fallback leaked backdrop content'
        assert max(grain) == 0, 'The solid fallback has Acrylic grain'
    else:
        assert sum(delta > 0 for delta in grain) >= len(grain) / 10, (
            'Acrylic has no visible grain in a flat part of the pane')
        assert max(grain) <= 5, 'Acrylic grain is too strong'
        def sample(x, y):
            samples = [max(overlay.getpixel((sx, sy)))
                       for sx in range(dip(x - 4), dip(x + 4))
                       for sy in range(dip(y - 4), dip(y + 4))]
            return sum(samples) / len(samples)

        background = sample(280, 75)
        heading = sample(166, 75)
        if theme == 'light':
            # The pane's ghost of the page behind it is faint: the brighter
            # `surface` and the layered ink moved it from about 3.2 to 1.3, and
            # an opaque pane would measure exactly 0.0 in both samples.
            assert background - heading >= 1, 'The light Acrylic did not sample the page'
        else:
            assert 42 <= background <= 50, 'The dark Acrylic tint is incorrect'
            assert heading - background >= 0.5, 'The dark Acrylic did not sample the page'


def check_overlay_colors(closed, overlay, scale):
    def sample(frame, area):
        pixels = frame.crop(tuple(round(value * scale) for value in area))
        return ImageStat.Stat(pixels).mean[:3]

    purple_area = (52, 214, 99, 253)
    blue_area = (240, 214, 285, 253)
    r, g, b = sample(closed, purple_area)
    assert b > r + 15 and r > g + 25, 'Acrylic probe missed the purple carousel preview'
    r, g, b = sample(closed, blue_area)
    assert b > g + 20 and g > r + 30, 'Acrylic probe missed the blue carousel card'

    r, g, b = sample(overlay, purple_area)
    assert b > g + 9 and r > g + 5, f'Acrylic hid the purple carousel preview: {r:.1f}, {g:.1f}, {b:.1f}'
    r, g, b = sample(overlay, blue_area)
    assert b > g + 6 and g > r + 8, f'Acrylic hid the blue carousel card: {r:.1f}, {g:.1f}, {b:.1f}'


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
        focused('Fluent NSH Gallery' if page == 'Overview' else page)

    def check_button_header(pane_inset, top_margin):
        def bounds():
            title = next((node for node in named(tree(), 'Button') if node['focused']), None)
            body = next(
                (node for node in tree() if node['name'].startswith('A button starts an action')),
                None,
            )
            return title and body and (title['bounds'], body['bounds'])

        (left, top, _, _), (body_left, _, _, _) = eventually(
            bounds, 'Button heading did not receive focus')
        ox, oy = helpers.client_origin(probe.hwnd)
        # The docked and rail layouts add a 1 DIP content border.
        border = 1 if pane_inset else 0
        x = (left - ox) / probe.scale - pane_inset - border
        body_x = (body_left - ox) / probe.scale - pane_inset - border
        y = (top - oy) / probe.scale - 48 - border
        pixel = 1 / probe.scale
        assert abs(x - body_x) <= pixel, (
            f'Button heading starts at {x:.1f} DIP but its body starts at {body_x:.1f} DIP')
        assert abs(y - top_margin) <= pixel, (
            f'Button heading top inset is {y:.1f} DIP, expected {top_margin} DIP')

    def footer_position():
        button = shown(SETTINGS, 'Button')[0]
        _, top, _, height = button['bounds']
        _, oy = helpers.client_origin(probe.hwnd)
        _, client_height = helpers.client_size(probe.hwnd)
        inset = (oy + client_height - top - height) / probe.scale
        assert 6 <= inset <= 11, f'Settings footer is {inset:.1f} DIP from the bottom'
        return top

    def search(query):
        click_node(probe, SEARCH, 'Edit')
        focused(SEARCH)
        probe.type_text(query)
        eventually(lambda: named(tree(), SEARCH, 'Edit')[0]['value'] == query,
                   f'The native search field did not receive {query!r}')

    def pane_width(expected):
        def matches():
            panes = named(tree(), PANE)
            return len(panes) == 1 and abs(panes[0]['bounds'][2] - expected * probe.scale) <= 1

        eventually(matches, f'Expected a {expected} DIP navigation pane')

    def client_width(expected):
        eventually(lambda: abs(helpers.client_size(probe.hwnd)[0] - expected * probe.scale) <= 1,
                   f'Expected a {expected} DIP client area')

    def rail():
        pane_width(RAIL_WIDTH)
        hidden('Controls')
        shown(BASIC_INPUT, 'Button')
        hidden(BUTTON_ENTRY)
        footer_position()

    pane_width(PANE_WIDTH)
    footer_position()
    hidden(THEME_LIGHT)
    shown('Primary')
    hidden(BACK)
    home_toggle = client_point(probe, TOGGLE, 'Button')
    home_toggle_x = home_toggle[0]
    check_chrome_icon(probe, home_toggle, TOGGLE, striped=True)
    width, _ = helpers.client_size(probe.hwnd)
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
    check_content_edge(probe, 'contrast' if contrast_preview else 'light')
    group = shown(BASIC_INPUT, 'Button')[0]
    assert group['expanded'] == 'Collapsed'
    check_basic_input_chevron(probe, group)
    hidden(BUTTON_ENTRY)
    check_sidebar_hover(probe, group, 'contrast' if contrast_preview else 'light',
                        'sidebar-hover', selected=False)
    left, top, width, height = group['bounds']
    ox, oy = helpers.client_origin(probe.hwnd)
    click(probe.hwnd, round(left + width - ox - 14 * probe.scale), round(top + height / 2 - oy))
    child = shown(BUTTON_ENTRY, 'Button')[0]
    group = shown(BASIC_INPUT, 'Button')[0]
    assert group['expanded'] == 'Expanded'
    check_basic_input_chevron(probe, group)
    assert child['bounds'][0] > group['bounds'][0], 'Button is not indented under Basic input'
    assert not named(tree(), BACK), 'Expanding Basic input changed navigation history'
    click_node(probe, BASIC_INPUT, 'Button')
    hidden(BUTTON_ENTRY)
    search('button')
    shown(BUTTON_ENTRY, 'Button')
    probe.key(0x1b)
    hidden(BUTTON_ENTRY)
    click_node(probe, BASIC_INPUT, 'Button')
    shown(BUTTON_ENTRY, 'Button')
    nodes = tree()
    theme = 'contrast' if contrast_preview else 'light'
    # This assertion samples resting icons. Move the real cursor out of the pane
    # so a desktop hover cannot substitute high-contrast highlight colors.
    ox, oy = helpers.client_origin(probe.hwnd)
    x, y = helpers.client_size(probe.hwnd)[0] // 2, round(80 * probe.scale)
    outside = (ox + x, oy + y)
    with desktop_hover(probe, outside, outside):
        post(probe.hwnd, 0x0200, 0, x | (y << 16))
        for label in (BASIC_INPUT, *(f'Show {page} samples' for page in NAV_PAGES[1:]), BUTTON_ENTRY):
            check_sidebar_fill(probe, named(nodes, label, 'Button')[0], theme, selected=False)
        check_sidebar_icons(probe, nodes, 'Overview', contrast_preview)
    overview = named(nodes, 'Show Overview samples', 'Button')[0]
    check_sidebar_fill(probe, overview, theme)
    save(probe, 'docked')
    check_sidebar_hover(probe, overview, theme, 'sidebar-selected-hover', selected=True)
    check_sidebar_press(probe, overview, theme, 'sidebar-selected-pressed')

    click(probe.hwnd, *sidebar_icon_point(probe, 'Button', nodes))
    check_button_header(PANE_WIDTH, 24)
    hidden('Primary')
    hidden('Actions and visual emphasis')
    shown(BACK, 'Button')
    back_point = client_point(probe, BACK, 'Button')
    toggle_x, _ = client_point(probe, TOGGLE, 'Button')
    assert abs(back_point[0] - home_toggle_x) <= 1, 'Back did not take the leading button slot'
    assert back_point[0] < toggle_x, 'Back must precede the navigation toggle'
    assert caption_hit(probe, *back_point) == 1, 'Drag region intercepts Back'
    check_chrome_icon(probe, back_point, BACK)
    save(probe, 'with-history')
    for button in (BACK, TOGGLE):
        check_chrome_hover(probe, shown(button, 'Button')[0], theme)
    click_node(probe, BACK, 'Button')
    focused('Fluent NSH Gallery')
    hidden(BACK)
    assert client_point(probe, TOGGLE, 'Button')[0] == home_toggle_x, 'Empty Back slot still occupies space'

    click_node(probe, 'Primary', 'Button')
    shown('Activations: 1 · Primary')
    select('Button')
    hidden('Activations: 1 · Primary')
    hidden('Select all channels')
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
    hidden('Activations: 1 · Primary')
    click_node(probe, BACK, 'Button')
    focused('TextInput')
    assert shown(EDITOR, 'Edit')[0]['value'] == 'Fluent 文字'

    search('zzzzz')
    shown('No matching components')
    footer_position()
    probe.key(0x0d)
    shown('No matching components')
    probe.key(0x1b)
    focused(TOGGLE)
    hidden('No matching components')
    assert shown(SEARCH)[0]['value'] == ''

    for width in (1007, 641):
        resize(probe, width)
        client_width(width)
        rail()
        assert shown(EDITOR, 'Edit')[0]['value'] == 'Fluent 文字'
    check_content_edge(probe, theme, pane_width=RAIL_WIDTH)
    save(probe, 'compact-rail')
    click_node(probe, TOGGLE, 'Button')
    pane_width(PANE_WIDTH)
    shown('Controls')
    hidden(EDITOR)
    save(probe, 'compact-overlay')
    probe.key(0x1b)
    rail()
    focused(TOGGLE)
    probe.key(0x09)
    focused(SEARCH)
    def focused_name():
        return next((node['name'] for node in tree() if node['focused']), None)

    current = SEARCH
    for _ in range(16):
        if current == BASIC_INPUT:
            break
        probe.key(0x09)
        current = eventually(lambda: (name := focused_name()) and name != current and name,
                             f'Tab did not move focus from {current!r}')
    focused(BASIC_INPUT)
    probe.key(0x0d)
    pane_width(PANE_WIDTH)
    focused(BASIC_INPUT)
    shown(BUTTON_ENTRY, 'Button')
    probe.key(0x09)
    focused(BUTTON_ENTRY)
    probe.key(0x0d)
    hidden('Primary')
    rail()
    check_button_header(RAIL_WIDTH, 24)
    save(probe, 'button-compact')
    resize(probe, 640)
    client_width(640)
    hidden(PANE)
    check_button_header(0, 12)
    save(probe, 'button-narrow')
    resize(probe, 641)
    client_width(641)
    rail()
    click_node(probe, BACK, 'Button')
    focused('TextInput')
    assert shown(EDITOR, 'Edit')[0]['value'] == 'Fluent 文字'
    select('Overview')
    shown('Activations: 1 · Primary')
    click_node(probe, BACK, 'Button')
    focused('TextInput')

    resize(probe, 640)
    client_width(640)
    hidden(PANE)
    resize(probe, 1008)
    client_width(1008)
    pane_width(PANE_WIDTH)
    click_node(probe, TOGGLE, 'Button')
    rail()
    shown(EDITOR)
    resize(probe, 560)
    client_width(560)
    hidden(PANE)
    editor_point = eventually(lambda: client_point(probe, EDITOR, 'Edit'), 'Background editor not visible')
    save(probe, 'narrow-closed')
    closed_frame = capture(probe.hwnd, output_size=None)
    click_node(probe, TOGGLE, 'Button')
    shown(PANE)
    hidden(EDITOR)
    disabled_back = shown(BACK, 'Button')[0]
    assert not disabled_back['enabled']
    check_chrome_hover(probe, disabled_back, theme)
    focused(TOGGLE)
    probe.key(0x09)  # Tab moves through title bar and sidebar only.
    focused(SEARCH)
    probe.key(0x09)
    for label in ('Show Overview samples', BASIC_INPUT, *(f'Show {page} samples' for page in NAV_PAGES[1:])):
        focused(label)
        probe.key(0x09)
    focused(SETTINGS)
    probe.key(0x09)
    focused(TOGGLE)
    # Keep the desktop cursor off the sidebar while sampling its resting colors.
    ox, oy = helpers.client_origin(probe.hwnd)
    outside = (ox + round(closed_frame.width * 0.77), oy + round(24 * probe.scale))
    with desktop_hover(probe, outside, outside):
        save(probe, 'overlay')
        check_sidebar_icons(probe, tree(), 'TextInput', contrast_preview)
        check_sidebar_fill(probe, shown('Show TextInput samples', 'Button')[0], theme)
        overlay_frame = capture(probe.hwnd, output_size=None)
    check_overlay_material(closed_frame, overlay_frame, probe.scale, theme)
    probe.key(0x1b)
    hidden(PANE)
    focused(TOGGLE)
    shown(EDITOR)

    click_node(probe, TOGGLE, 'Button')
    shown(PANE)
    click(probe.hwnd, round((PANE_WIDTH + 24) * probe.scale), editor_point[1])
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
    rail()  # The previously collapsed docked pane stays compact.
    click_node(probe, TOGGLE, 'Button')
    pane_width(PANE_WIDTH)
    shown('Feedback category')
    save(probe, 'redocked')

    select('Icons')
    hidden('Feedback category')
    shown('20957 variants')
    save(probe, 'icons-catalog')
    first_icon = 'Copy access time, 20 DIP · Filled'
    point = eventually(lambda: client_point(probe, first_icon, 'Button'),
                       'The first virtual icon tile is not visible')
    assert sum(node['name'].startswith('Copy ') for node in tree() if node['name']) < 100
    ox, oy = helpers.client_origin(probe.hwnd)
    x, y = point
    wheel_point = ((ox + x) & 0xffff) | (((oy + y) & 0xffff) << 16)
    post(probe.hwnd, 0x0200, 0, x | (y << 16))
    for _ in range(10):
        post(probe.hwnd, 0x020a, (-120 & 0xffff) << 16, wheel_point)
    hidden(first_icon)
    save(probe, 'icons-scrolled')
    icon_search = 'Search icons'
    click_node(probe, icon_search, 'Edit')
    focused(icon_search)
    probe.type_text('zzzzzz')
    shown('No matching icons')
    for _ in 'zzzzzz':
        probe.key(0x08)  # Backspace through the native edit.
    probe.type_text('add circle')
    eventually(lambda: named(tree(), icon_search, 'Edit')[0]['value'] == 'add circle',
               'The icon search did not retain the native input')
    click_node(probe, '24 DIP', 'Button')
    click_node(probe, 'Color', 'Button')
    shown('1 variant')
    shown('Copy add circle, 24 DIP · Color', 'Button')
    save(probe, 'icons-filtered')
    click_node(probe, BACK, 'Button')
    focused('Feedback form')
    hidden(icon_search)
    select('Icons')
    shown('Copy add circle, 24 DIP · Color', 'Button')
    assert shown(icon_search, 'Edit')[0]['value'] == 'add circle'
    resize(probe, 560)
    eventually(lambda: client_point(probe, 'Copy add circle, 24 DIP · Color', 'Button'),
               'The filtered icon tile is not visible at narrow width')
    save(probe, 'icons-narrow')

    def select_state(expanded, name):
        eventually(lambda: any(node['focused'] and node['expanded'] == expanded
                               for node in named(tree(), name, 'ComboBox')),
                   f'Selector did not keep focus with {expanded=} and {name=}')

    def assert_native_backdrop(name):
        eventually(lambda: window_backdrop(probe.hwnd) == DWM_BACKDROPS[name],
                   f'The existing HWND did not receive the {name} DWM backdrop')

    def choose_backdrop(current, target, *, keyboard=False):
        click_node(probe, BACKDROP + current, 'ComboBox')
        select_state('Expanded', BACKDROP + current)
        if keyboard:
            probe.key(0x28)  # Down: Mica to Mica Alt.
            probe.key(0x0d)  # Enter.
        else:
            click_node(probe, target)
        select_state('Collapsed', BACKDROP + target)
        assert_native_backdrop(target)

    def chrome_pixels():
        frame = capture(probe.hwnd, output_size=None)
        scale = probe.scale
        return tuple(frame.getpixel((x, y)) for x, y in (
            (frame.width - round(225 * scale), round(20 * scale)),
            (round(6 * scale), round(120 * scale)),
        ))

    click_node(probe, TOGGLE, 'Button')
    shown(PANE)
    footer_position()
    click_node(probe, SETTINGS, 'Button')
    focused(SETTINGS)
    hidden(PANE)
    hidden('Search icons')
    shown('Appearance & behavior')
    save(probe, 'settings-narrow')
    if not contrast_preview:
        probe.key(0x09)
        select_state('Collapsed', THEME_LIGHT)
    resize(probe, 1040)
    pane_width(PANE_WIDTH)
    footer_position()
    settings_entry = shown(SETTINGS, 'Button')[0]
    check_sidebar_hover(probe, settings_entry, theme, 'settings-hover', selected=True)
    save(probe, 'settings-docked')

    def canvas_is(channel):
        def matches():
            frame = capture(probe.hwnd, output_size=None)
            pixel = frame.getpixel((frame.width - round(44 * probe.scale),
                                    frame.height - round(36 * probe.scale)))
            # The page sits on WinUI's content layer, so it is either the opaque
            # canvas or that canvas composited as `LayerFillColorDefault` over
            # the window backdrop.
            # The strip above the content is the window backdrop; keep clear of
            # the caption text in the middle of the title bar.
            backdrop = frame.getpixel((round((PANE_WIDTH + 40) * probe.scale),
                                       round(8 * probe.scale)))
            alpha, level = (76 / 255, 58) if channel < 128 else (128 / 255, 255)
            layered = tuple(alpha * level + (1 - alpha) * behind for behind in backdrop[:3])
            # A page may paint the opaque canvas, leave the layer bare, or paint a
            # translucent fill over it; all three read as the theme's canvas colour.
            return (all(abs(value - channel) <= 3 for value in pixel[:3])
                    or all(abs(value - expected) <= 12
                           for value, expected in zip(pixel[:3], layered)))
        eventually(matches, f'Gallery canvas did not switch to #{channel:02x}{channel:02x}{channel:02x}')

    supports_material = sys.getwindowsversion().build >= 22621
    if contrast_preview or not supports_material:
        backdrop = shown(BACKDROP + 'Solid', 'ComboBox')[0]
        assert not backdrop['enabled'], 'The solid fallback enabled the backdrop picker'
        if contrast_preview:
            shown('High contrast uses a solid backdrop.')
            assert chrome_pixels() == ((0, 0, 0), (0, 0, 0)), 'Contrast chrome is not solid'
        else:
            shown('System backdrops are unavailable on this version of Windows.')
        if supports_material:
            # A window opened without composition keeps DWM's default AUTO (0).
            assert window_backdrop(probe.hwnd) in (0, DWM_BACKDROPS['Solid'])
    else:
        shown(BACKDROP + 'Mica', 'ComboBox')
        assert_native_backdrop('Mica')
        choose_backdrop('Mica', 'Mica Alt', keyboard=True)
        canvas_is(243)
        save(probe, 'settings-mica-alt')
        choose_backdrop('Mica Alt', 'Acrylic')
        canvas_is(243)
        save(probe, 'settings-acrylic')
        choose_backdrop('Acrylic', 'Solid')
        eventually(lambda: chrome_pixels() == ((255, 255, 255), (255, 255, 255)),
                   'Solid light chrome is not opaque')
        canvas_is(243)
        save(probe, 'settings-solid')
        choose_backdrop('Solid', 'Mica')
        canvas_is(243)
        save(probe, 'settings-mica')

    if contrast_preview:
        theme = shown(THEME_DARK, 'ComboBox')[0]
        assert not theme['enabled'], 'High contrast enabled the theme picker'
        shown('High contrast is active.')
        click_node(probe, THEME_DARK, 'ComboBox')
        probe.key(0x09)
        probe.key(0x28)
        theme = shown(THEME_DARK, 'ComboBox')[0]
        assert not theme['focused'] and theme['expanded'] == 'Collapsed', theme
        hidden('Light')
        canvas_is(0)
        save(probe, 'settings-contrast')
    else:
        canvas_is(243)
        click_node(probe, THEME_LIGHT, 'ComboBox')
        select_state('Expanded', THEME_LIGHT)
        shown('Dark')
        save(probe, 'settings-theme-options')
        probe.key(0x1b)
        select_state('Collapsed', THEME_LIGHT)
        probe.key(0x28)
        select_state('Expanded', THEME_LIGHT)
        probe.key(0x28)
        probe.key(0x0d)
        select_state('Collapsed', THEME_DARK)
        canvas_is(32)
        if supports_material:
            assert_native_backdrop('Mica')
            eventually(lambda: all(max(pixel) < 70 for pixel in chrome_pixels()),
                       'Mica chrome did not switch to dark')
            check_content_edge(probe, 'dark')
            save(probe, 'settings-mica-dark')
            choose_backdrop('Mica', 'Solid')
            eventually(lambda: chrome_pixels() == ((41, 41, 41), (41, 41, 41)),
                       'Solid dark chrome is not opaque')
            canvas_is(32)
            check_content_edge(probe, 'dark')
            save(probe, 'settings-solid-dark')
            choose_backdrop('Solid', 'Mica')
        settings_entry = shown(SETTINGS, 'Button')[0]
        check_sidebar_fill(probe, settings_entry, 'dark')
        save(probe, 'settings-dark')
        check_sidebar_hover(probe, shown('Show TextInput samples', 'Button')[0],
                            'dark', 'sidebar-hover-dark', selected=False)
        check_sidebar_hover(probe, settings_entry, 'dark', 'settings-hover-dark', selected=True)
        if supports_material:
            choose_backdrop('Mica', 'Solid')
        select('Carousel')
        resize(probe, 560)
        client_width(560)
        hidden(PANE)
        ox, oy = helpers.client_origin(probe.hwnd)
        outside = (ox + round(455 * probe.scale), oy + round(24 * probe.scale))
        with desktop_hover(probe, outside, outside):
            closed_colors = capture(probe.hwnd, output_size=None)
        click_node(probe, TOGGLE, 'Button')
        shown(PANE)
        with desktop_hover(probe, outside, outside):
            overlay_colors = capture(probe.hwnd, output_size=None)
        closed_colors.save(probe.out / 'acrylic-colors-closed.png')
        overlay_colors.save(probe.out / 'acrylic-colors-open.png')
        check_overlay_colors(closed_colors, overlay_colors, probe.scale)
        probe.key(0x1b)
        hidden(PANE)
        resize(probe, 1040)
        client_width(1040)
        click_node(probe, BACK, 'Button')
        focused(SETTINGS)
        if supports_material:
            choose_backdrop('Solid', 'Mica')
        select('TextInput')
        canvas_is(32)
        assert shown(EDITOR, 'Edit')[0]['value'] == 'Fluent 文字'
        save(probe, 'text-input-dark')
        for button in (BACK, TOGGLE):
            check_chrome_hover(probe, shown(button, 'Button')[0], 'dark')
        resize(probe, 560)
        client_width(560)
        hidden(PANE)
        dark_closed = capture(probe.hwnd, output_size=None)
        click_node(probe, TOGGLE, 'Button')
        shown(PANE)
        hidden(EDITOR)
        ox, oy = helpers.client_origin(probe.hwnd)
        outside = (ox + round(dark_closed.width * 0.77), oy + round(24 * probe.scale))
        with desktop_hover(probe, outside, outside):
            save(probe, 'overlay-dark')
            dark_overlay = capture(probe.hwnd, output_size=None)
        check_overlay_material(dark_closed, dark_overlay, probe.scale, 'dark')
        probe.key(0x1b)
        hidden(PANE)
        focused(TOGGLE)
        resize(probe, 1040)
        client_width(1040)
        click_node(probe, BACK, 'Button')
        focused(SETTINGS)
        click_node(probe, THEME_DARK, 'ComboBox')
        select_state('Expanded', THEME_DARK)
        probe.key(0x26)
        probe.key(0x0d)
        select_state('Collapsed', THEME_LIGHT)
        canvas_is(243)
        save(probe, 'settings-light-restored')

    _, height = helpers.client_size(probe.hwnd)
    resize(probe, 1040, 440)
    footer_top = footer_position()
    ox, oy = helpers.client_origin(probe.hwnd)
    x, y = round(140 * probe.scale), round(240 * probe.scale)
    where = ((ox + x) & 0xffff) | (((oy + y) & 0xffff) << 16)
    post(probe.hwnd, 0x0200, 0, x | (y << 16))
    for _ in range(6):
        post(probe.hwnd, 0x020a, (-120 & 0xffff) << 16, where)
    eventually(lambda: client_point(probe, 'Show Icons samples', 'Button'), 'Short sidebar did not scroll')
    assert footer_position() == footer_top, 'Settings scrolled with the component list'
    save(probe, 'settings-footer-scrolled')
    resize(probe, 1040, height / probe.scale)
    print('Navigation: hit targets, routing, state retention, icon filters, pinned Settings, theme and backdrop passed', flush=True)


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
