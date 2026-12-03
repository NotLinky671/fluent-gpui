"""Exercise the standalone DropDownButton specimen.

The specimen is the control on its own: a text trigger, an icon trigger and a
switch that disables both. This probe checks what WinUI's DropDownButton page
shows — the flyout's place and size, choosing a command, the keyboard path, the
disabled state — plus the pixels WinUI gives the trigger and its rows.
"""

import argparse
import json
import subprocess
import sys
import time
from pathlib import Path

from PIL import ImageChops

from smoke_button_specimen import fill_samples, glyph_point, near, topmost
from smoke_windows import (
    Automation,
    Probe,
    ROOT,
    capture,
    click,
    close_app,
    eventually,
    helpers,
    key,
    named,
    u,
)

TITLE = 'DropDownButton'
TEXT = 'Email actions'
ICON = 'More actions'
DISABLE = 'Disable buttons'
ROWS = ['Send', 'Reply', 'Reply all']
NO_ACTION = 'No action yet'
STATE = 'Collapsed'

# WinUI's flyout: `MenuFlyoutPresenter` MinWidth and the 4 DIP the menu sits
# below its trigger.
MENU_MIN_WIDTH = 98.0  # 96 DIP content + the two 1 DIP borders
MENU_GAP = 4.0
MENU_RADIUS = 8.0
ROW_HEIGHT = 30.0
TRIGGER_HEIGHT = 32.0


def executable() -> Path:
    return ROOT / 'target' / 'debug' / 'drop_down_button.exe'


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
    # UI Automation occasionally fails a walk while a popup is being built or
    # torn down ("Unrecognized error"), so a walk is worth another try.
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


def role(node):
    return node['role'].removeprefix('ControlType.')


def menu(probe):
    return [node for node in tree(probe) if role(node) == 'Menu']


def rows(probe):
    return [node for node in tree(probe) if role(node) == 'MenuItem']


def dip(probe, value):
    return value / probe.scale


def client_point(probe, name):
    node = one(probe, name)
    left, top, width, height = node['bounds']
    ox, oy = helpers.client_origin(probe.hwnd)
    return round(left + width / 2 - ox), round(top + height / 2 - oy)


def press(probe, name):
    x, y = client_point(probe, name)
    ox, oy = helpers.client_origin(probe.hwnd)
    u.SetCursorPos(ox + x, oy + y)
    u.SetForegroundWindow(probe.hwnd)
    time.sleep(0.15)
    click(probe.hwnd, x, y)


def shows(probe, check, description):
    eventually(lambda: check(probe), description)


def open_menu(probe):
    assert not menu(probe), 'the flyout is open before the trigger was pressed'
    for attempt in range(3):
        press(probe, TEXT)
        try:
            eventually(lambda: menu(probe), '')
            return menu(probe)[0]
        except AssertionError:
            if attempt == 2:
                raise AssertionError(
                    f'the trigger never opened the flyout; the tree holds '
                    f'{[node["name"] for node in tree(probe)]}'
                )


def closed(probe):
    return not menu(probe)


def check_closed_state(probe):
    trigger = one(probe, TEXT, 'Button')
    assert trigger['expanded'] == 'Collapsed', f'the trigger starts {trigger["expanded"]}'
    assert trigger['enabled'], 'the trigger starts disabled'
    assert round(dip(probe, trigger['bounds'][3]), 1) == TRIGGER_HEIGHT, (
        f'the trigger is {dip(probe, trigger["bounds"][3])} DIP high, not {TRIGGER_HEIGHT}'
    )
    assert closed(probe), 'a flyout is on screen before anything was pressed'
    assert any(node['name'] == NO_ACTION for node in tree(probe)), 'the output line is missing'


def check_flyout_place(probe):
    trigger = one(probe, TEXT, 'Button')
    panel = open_menu(probe)
    left, top, width, height = panel['bounds']
    tleft, ttop, twidth, theight = trigger['bounds']
    gap = dip(probe, top - (ttop + theight))
    assert abs(gap - MENU_GAP) < 0.7, f'the flyout sits {gap} DIP below its trigger, not {MENU_GAP}'
    assert abs(dip(probe, left - tleft)) < 0.7, 'the flyout is not left-aligned with its trigger'
    assert abs(dip(probe, width) - MENU_MIN_WIDTH) < 0.7, (
        f'the short-content flyout is {dip(probe, width)} DIP wide, not {MENU_MIN_WIDTH}')
    assert dip(probe, height) > 3 * ROW_HEIGHT, 'the flyout is shorter than its three rows'
    names = [row['name'] for row in rows(probe)]
    assert names == ROWS, f'the flyout holds {names}, not {ROWS}'
    for row in rows(probe):
        assert abs(dip(probe, row['bounds'][3]) - ROW_HEIGHT) < 0.7, (
            f'{row["name"]!r} is {dip(probe, row["bounds"][3])} DIP high, not {ROW_HEIGHT}'
        )
    expanded = one(probe, TEXT, 'Button')
    assert expanded['expanded'] == 'Expanded', 'the trigger does not report Expanded'
    assert any(node['name'] == 'Expanded' for node in tree(probe)), 'the specimen did not see the open request'


def ensure_closed(probe):
    if menu(probe):
        key(probe.hwnd, 0x1B)
        eventually(lambda: closed(probe), 'Escape left the flyout open')


def check_choice(probe):
    ensure_closed(probe)
    panel = open_menu(probe)
    # This probe selects the middle command after entry. Its UIA bounds
    # move with the slide, so wait until it reaches the panel's center.
    _, top, _, height = panel['bounds']
    def middle_row_arrived():
        _, row_top, _, row_height = one(probe, 'Reply', 'MenuItem')['bounds']
        return abs(row_top + row_height / 2 - (top + height / 2)) <= 1
    eventually(middle_row_arrived, 'the middle menu command did not settle')
    press(probe, 'Reply')
    eventually(lambda: closed(probe), 'choosing a command left the flyout open')
    eventually(
        lambda: any(node['name'] == 'Reply' and role(node) == 'Text' for node in tree(probe)),
        'choosing a command did not report it',
    )
    trigger = one(probe, TEXT, 'Button')
    assert trigger['expanded'] == 'Collapsed', 'the trigger still reports Expanded after a choice'
    assert trigger['focused'], 'the keyboard did not come back to the trigger after a choice'


def check_escape(probe):
    ensure_closed(probe)
    open_menu(probe)
    key(probe.hwnd, 0x1B)
    eventually(lambda: closed(probe), 'Escape left the flyout open')
    trigger = one(probe, TEXT, 'Button')
    assert trigger['expanded'] == 'Collapsed', 'Escape left the trigger Expanded'
    assert trigger['focused'], 'Escape did not bring the keyboard back to the trigger'


def check_keyboard(probe):
    ensure_closed(probe)
    trigger = one(probe, TEXT, 'Button')
    if not trigger['focused']:
        press(probe, TEXT)
        ensure_closed(probe)
    key(probe.hwnd, 0x20)
    eventually(lambda: menu(probe), 'Space on the trigger did not open the flyout')
    assert closed(probe) is False
    key(probe.hwnd, 0x1B)
    eventually(lambda: closed(probe), 'Escape left the flyout open after the keyboard opened it')


def check_icon_trigger(probe):
    ensure_closed(probe)
    press(probe, ICON)
    eventually(lambda: menu(probe), 'the icon trigger never opened its flyout')
    names = [row['name'] for row in rows(probe)]
    assert names == ROWS, f'the icon flyout holds {names}, not {ROWS}'
    icon = one(probe, ICON, 'Button')
    assert icon['expanded'] == 'Expanded', 'the icon trigger does not report Expanded'
    key(probe.hwnd, 0x1B)
    eventually(lambda: closed(probe), 'Escape left the icon flyout open')


def check_disabled(probe):
    ensure_closed(probe)
    press(probe, DISABLE)
    eventually(
        lambda: not one(probe, TEXT, 'Button')['enabled'],
        'the switch did not disable the trigger',
    )
    assert not one(probe, ICON, 'Button')['enabled'], 'the icon trigger stayed enabled'
    press(probe, TEXT)
    time.sleep(0.6)
    assert closed(probe), 'a disabled trigger still opened its flyout'
    trigger = one(probe, TEXT, 'Button')
    assert trigger['expanded'] == 'Collapsed', 'a disabled trigger reports Expanded'
    press(probe, DISABLE)
    eventually(
        lambda: one(probe, TEXT, 'Button')['enabled'],
        'the switch did not re-enable the trigger',
    )
    open_menu(probe)


def fill(probe, name):
    origin = helpers.client_origin(probe.hwnd)
    x, y, width, height = one(probe, name, 'Button')['bounds']
    image = capture(probe.hwnd, output_size=None)
    return image.getpixel((round(x - origin[0] + 5), round(y - origin[1] + height / 2)))


def clear_hover(hwnd):
    u.SetCursorPos(2, 2)
    u.PostMessageW(hwnd, 0x0200, 0, 0xFFFF | (0xFFFF << 16))
    time.sleep(0.4)


def check_pixels(probe, resting_value, hover_value):
    ensure_closed(probe)
    clear_hover(probe.hwnd)
    resting = fill(probe, TEXT)
    assert abs(resting[0] - resting_value) <= 1, (
        f'the trigger rests on {resting}, not ControlFillColorDefault ({resting_value})'
    )
    x, y = client_point(probe, TEXT)
    ox, oy = helpers.client_origin(probe.hwnd)
    u.SetCursorPos(ox + x, oy + y)
    # The hover fill is lighter than the rest fill in the dark theme and darker in
    # the light one, so the wait only asks for a value away from the rest fill.
    eventually(lambda: abs(fill(probe, TEXT)[0] - hover_value) <= 1,
               f'the trigger did not settle at ControlFillColorSecondary ({hover_value})')
    clear_hover(probe.hwnd)


def trigger_pixels(probe, resting, hover, pressed, *, dark=False, contrast=False):
    ensure_closed(probe)
    x, y, width, height = bounds = one(probe, TEXT, 'Button')['bounds']
    ox, oy = origin = helpers.client_origin(probe.hwnd)
    left, top = x - ox, y - oy
    right_padding = round(11 * probe.scale)
    chevron_start = width - right_padding - round(12 * probe.scale)

    def read():
        frame = capture(probe.hwnd, output_size=None)
        gx, gy = glyph_point(frame, bounds, origin)
        label = frame.getpixel((left + gx, top + gy))[:3]
        fill_pixel = frame.getpixel((left + 5, top + height // 2))[:3]
        chevron = max(
            (frame.getpixel((left + col, top + row))[:3]
             for col in range(chevron_start, width - right_padding)
             for row in range(height // 3, height * 2 // 3)),
            key=lambda pixel: sum(abs(a - b) for a, b in zip(pixel, fill_pixel)),
        )
        center = left + width // 2
        edges = (frame.getpixel((center, top))[0],
                 frame.getpixel((center, top + height - 1))[0])
        return label, chevron, edges

    def matches(sample, colors, edges=None):
        label, chevron, actual_edges = sample
        return (near(label, colors[0], tolerance=8)
                and near(chevron, colors[1], tolerance=9)
                and (edges is None or actual_edges == edges))

    topmost(probe.hwnd, True)
    try:
        clear_hover(probe.hwnd)
        sample = read()
        top_edge, bottom_edge = sample[2]
        if not contrast:
            assert top_edge > bottom_edge + 2, (
                'DropDownButton is missing the strong top edge in dark mode' if dark else
                'DropDownButton is missing the strong bottom edge in light mode')
        assert matches(sample, resting), f'wrong resting foregrounds: {sample}'
        u.SetCursorPos(x + width // 2, y + height // 2)
        hover_edges = (255, 255) if contrast else None
        pressed_edges = (0, 0) if contrast else None
        eventually(lambda: matches(read(), hover, hover_edges),
                   'the trigger did not reach its hover foregrounds and edges')
        u.mouse_event(0x0002, 0, 0, 0, None)
        try:
            eventually(lambda: matches(read(), pressed, pressed_edges),
                       'the trigger did not reach its pressed foregrounds and edges')
        finally:
            u.mouse_event(0x0004, 0, 0, 0, None)
        eventually(lambda: menu(probe), 'releasing the trigger did not open its menu')
        ensure_closed(probe)
        if contrast:
            press(probe, DISABLE)
            eventually(lambda: not one(probe, TEXT, 'Button')['enabled'], 'trigger stayed enabled')
            clear_hover(probe.hwnd)
            sample = read()
            assert matches(sample, ((192, 192, 192), (183, 183, 183))), (
                f'wrong high-contrast disabled foregrounds: {sample}')
            press(probe, DISABLE)
            eventually(lambda: one(probe, TEXT, 'Button')['enabled'], 'trigger stayed disabled')
    finally:
        u.SetCursorPos(2, 2)
        topmost(probe.hwnd, False)


def check_menu_motion(probe, *, reduced=False):
    """Sample native pixels without UIA round trips during the short transitions."""
    ensure_closed(probe)
    panel = open_menu(probe)
    x, y, width, height = panel['bounds']
    ox, oy = helpers.client_origin(probe.hwnd)
    left, top = x - ox, y - oy
    inset = round(6 * probe.scale)
    column = left + width - inset
    stripe = range(top + inset, top + height - inset)

    def read_stripe(frame=None):
        if frame is None:
            frame = capture(probe.hwnd, output_size=None)
        return [frame.getpixel((column, row))[0] for row in stripe]

    def ink_mask(image):
        return image.convert('L').point(lambda value: 255 if value < 112 else 0)

    # The final command is distinctive: track its actual glyphs, not just
    # the amount of visible background (a static clip could also pass that).
    box = (left, top, left + width, top + height)

    # The right interior edge is light acrylic (or its solid fallback)
    # when open, page gray when closed. Avoid captions and rounded corners.
    previous = None
    stable_count = 0

    def steady_frame():
        nonlocal previous, stable_count
        frame = capture(probe.hwnd, output_size=None)
        image = frame.crop(box)
        if all(value >= 246 for value in read_stripe(frame)):
            stable_count = stable_count + 1 if previous == image.tobytes() else 1
        else:
            stable_count = 0
        previous = image.tobytes()
        return image if stable_count >= 3 else None

    final_image = eventually(steady_frame, 'menu did not reach its full height')
    last = rows(probe)[-1]['bounds']
    row_top = round(last[1] - oy - top)
    row_bottom = round(row_top + last[3])
    text_left = round(10 * probe.scale)
    text_box = (text_left, row_top, width - inset, row_bottom)
    steady = ink_mask(final_image.crop(text_box))
    glyph_box = steady.getbbox()
    assert glyph_box is not None, 'last menu command has no visible text'
    glyph = steady.crop(glyph_box)
    glyph_x = text_left + glyph_box[0]
    glyph_y = row_top + glyph_box[1]
    glyph_count = glyph.histogram()[255]

    def glyph_offset(image):
        mask = ink_mask(image)
        scores = []
        for dy in range(-min(height // 2, glyph_y), 1):
            candidate = mask.crop((glyph_x, glyph_y + dy,
                                   glyph_x + glyph.width, glyph_y + dy + glyph.height))
            differences = ImageChops.difference(candidate, glyph).histogram()[255]
            score = 1 - differences / (glyph_count + max(glyph_count, candidate.histogram()[255]))
            scores.append((score, dy))
        return max(scores)

    ensure_closed(probe)
    eventually(lambda: all(value == 243 for value in read_stripe()),
               'menu did not return to the page background')
    tx, ty = client_point(probe, TEXT)

    snapshots = []

    def sample(action, seconds, *, record=False):
        start = time.perf_counter()
        action()
        frames = []
        while time.perf_counter() - start < seconds:
            frame = capture(probe.hwnd, output_size=None)
            stripe_pixels = read_stripe(frame)
            frames.append((round((time.perf_counter() - start) * 1000, 1),
                           stripe_pixels[0], stripe_pixels[-1],
                           sum(value >= 246 for value in stripe_pixels), min(stripe_pixels), max(stripe_pixels)))
            if record:
                snapshots.append(frame.crop(box))
        return frames

    opening = sample(lambda: click(probe.hwnd, tx, ty), 0.55, record=True)
    eventually(lambda: menu(probe), 'menu did not open after motion sample')
    closing = sample(lambda: key(probe.hwnd, 0x1B), 0.3)
    eventually(lambda: closed(probe), 'menu did not close after motion sample')
    offsets = [glyph_offset(image) for image in snapshots]
    evidence = {'open': opening, 'close': closing, 'stripe_height': len(stripe),
                'glyph_offsets': offsets}
    name = 'reduced-motion' if reduced else 'light'
    (probe.out / f'{name}-menu-motion.json').write_text(json.dumps(evidence, indent=2))
    assert opening[-1][3] == len(stripe) and closing[-1][4:] == (243, 243), evidence
    if reduced:
        assert all(frame[3] in (0, len(stripe)) for frame in opening), evidence
        assert all(frame[4:] == (243, 243) or frame[4] >= 246 for frame in closing), evidence
        assert all(dy == 0 for score, dy in offsets if score >= 0.95), evidence
    else:
        partial = [frame for frame in opening if 0 < frame[3] < len(stripe)]
        assert partial, 'menu appeared without a reveal frame: ' + str(evidence)
        assert any(frame[1] >= 246 and frame[2] == 243 for frame in partial), (
            'menu did not reveal away from its trigger: ' + str(evidence))
        assert any(score >= 0.95 and dy <= -round(4 * probe.scale)
                   for score, dy in offsets), (
            'menu text stayed in its final position during entry: ' + str(evidence))
        assert offsets[-1][0] >= 0.95 and offsets[-1][1] == 0, evidence
        assert any(243 < frame[4] <= frame[5] < 247 for frame in closing), (
            'menu disappeared without an intermediate opacity: ' + str(evidence))


def check_reduced_motion(probe):
    check_menu_motion(probe, reduced=True)
    clear_hover(probe.hwnd)
    samples = fill_samples(probe, TEXT, samples=12)
    values = [pixel[0] for _, pixel in samples]
    assert values[-1] == 246 and all(value in (251, 246) for value in values), (
        f'the trigger faded with reduced motion enabled: {values}')


def check_menu_border(probe, *, dark=False, contrast=False):
    ensure_closed(probe)
    panel = open_menu(probe)
    x, y, width, height = panel['bounds']
    ox, oy = helpers.client_origin(probe.hwnd)
    left, top = x - ox, y - oy
    border = 2 if contrast else 1
    assert abs(dip(probe, width) - (96 + 2 * border)) < 0.7

    def arrived():
        _, row_y, _, row_h = one(probe, 'Reply', 'MenuItem')['bounds']
        return abs(row_y + row_h / 2 - (y + height / 2)) <= 1

    eventually(arrived, 'menu did not settle before border sampling')
    previous = None
    stable = 0
    def settled_frame():
        nonlocal previous, stable
        frame = capture(probe.hwnd, output_size=None)
        pixels = frame.crop((left, top, left + width, top + height)).tobytes()
        stable = stable + 1 if pixels == previous else 1
        previous = pixels
        return frame if stable >= 3 else None
    frame = eventually(settled_frame, 'menu border never stopped moving')
    # Read all four straight edges, well clear of corners and text.
    edge = 255 if contrast else (26 if dark else 229)
    fill_range = (0, 0) if contrast else ((38, 53) if dark else (244, 252))
    interior = round(5 * probe.scale)
    for dx, dy, step_x, step_y in ((0, height // 4, 1, 0),
                                  (width - 1, height // 4, -1, 0),
                                  (width // 2, 0, 0, 1),
                                  (width // 2, height - 1, 0, -1)):
        pixels = [frame.getpixel((left + dx + i * step_x,
                                  top + dy + i * step_y))[:3]
                  for i in range(interior + 1)]
        solid = max(1, int(border * probe.scale))
        assert all(near(pixel, (edge,) * 3, tolerance=2) for pixel in pixels[:solid]), (
            f'menu border is not the WinUI stroke: {pixels}')
        assert all(fill_range[0] <= channel <= fill_range[1] for channel in pixels[interior]), pixels
        if contrast and border * probe.scale == solid:
            assert near(pixels[solid], (0, 0, 0), tolerance=2), pixels
    tag = 'contrast' if contrast else ('dark' if dark else 'light')
    frame.crop((left, top, left + width, top + height)).save(probe.out / f'{tag}-menu-border.png')
    ensure_closed(probe)


def check_dark(probe):
    check_pixels(probe, 45, 50)
    check_menu_border(probe, dark=True)


def exercise(probe):
    check_closed_state(probe)
    check_menu_motion(probe)
    check_menu_border(probe)
    check_flyout_place(probe)
    check_choice(probe)
    check_escape(probe)
    check_keyboard(probe)
    check_pixels(probe, 251, 246)
    trigger_pixels(probe, ((26, 26, 26), (86, 86, 86)),
                   ((26, 26, 26), (141, 141, 141)), ((93, 93, 93), (140, 140, 140)))
    check_icon_trigger(probe)
    check_disabled(probe)


def exercise_dark(probe):
    check_closed_state(probe)
    check_flyout_place(probe)
    check_choice(probe)
    check_icon_trigger(probe)
    check_dark(probe)
    trigger_pixels(probe, ((255, 255, 255), (200, 200, 200)),
                   ((255, 255, 255), (154, 154, 154)),
                   ((206, 206, 206), (148, 148, 148)), dark=True)


def exercise_contrast(probe):
    assert not one(probe, 'Dark theme')['enabled'], 'contrast must take precedence over preview theme'
    check_menu_border(probe, contrast=True)
    trigger_pixels(probe, ((255, 255, 255), (243, 243, 243)),
                   ((255, 255, 0), (243, 243, 0)), ((255, 255, 0), (243, 243, 0)),
                   contrast=True)


def transparency_enabled():
    # Match the library's WinRT query; do not change the user's preference.
    result = subprocess.run([
        'powershell.exe', '-NoProfile', '-Command',
        '[Windows.UI.ViewManagement.UISettings, Windows, ContentType=WindowsRuntime]::new().AdvancedEffectsEnabled',
    ], check=True, capture_output=True, text=True, timeout=15)
    value = result.stdout.strip().lower()
    assert value in ('true', 'false'), result.stdout
    return value == 'true'


def check_material_preview(probe, *, dark=False, contrast=False, enabled=True):
    before = capture(probe.hwnd, output_size=None)
    panel = open_menu(probe)
    x, y, width, height = panel['bounds']
    ox, oy = helpers.client_origin(probe.hwnd)
    left, top = x - ox, y - oy
    after = capture(probe.hwnd, output_size=None)
    # Sample the strip between menu rows. It spans blue and purple backing,
    # well away from the labels, borders and rounded corners.
    points = [(left + round(offset * probe.scale), top + round(37 * probe.scale))
              for offset in (20, 30, 40, 50, 60, 70, 80, 88)]
    raw = [before.getpixel(point)[:3] for point in points]
    filtered = [after.getpixel(point)[:3] for point in points]
    assert raw[0] == (0, 120, 212) and raw[-1] == (146, 84, 222), raw
    if contrast or not enabled:
        expected = (0, 0, 0) if contrast else ((44, 44, 44) if dark else (249, 249, 249))
        assert all(near(pixel, expected, tolerance=1) for pixel in filtered), filtered
    else:
        # Color must survive, but its high-frequency boundary and chroma
        # must be softened: a solid surface or an untinted blur cannot pass.
        distance = lambda a, b: sum(abs(x - y) for x, y in zip(a, b))
        assert distance(filtered[0], filtered[-1]) >= 8, filtered
        assert distance(filtered[0], filtered[-1]) < distance(raw[0], raw[-1]), filtered
        assert all(max(pixel) - min(pixel) < max(original) - min(original)
                   for pixel, original in zip(filtered, raw)), filtered
        assert max(distance(a, b) for a, b in zip(filtered, filtered[1:])) < 40, filtered
        assert all((max(pixel) < 150 if dark else min(pixel) > 190)
                   for pixel in filtered), filtered
    name = 'contrast' if contrast else ('dark' if dark else 'light')
    crop = (left - 12, top - round(42 * probe.scale),
            left + round(260 * probe.scale), top + round(140 * probe.scale))
    before.crop(crop).save(probe.out / f'material-{name}-before.png')
    after.crop(crop).save(probe.out / f'material-{name}-after.png')
    (probe.out / f'material-{name}.json').write_text(json.dumps({
        'transparency_enabled': enabled, 'background': raw, 'menu': filtered,
    }, indent=2))
    ensure_closed(probe)


def check_theme_switch(probe, *, material=False, enabled=True):
    """Switch Light -> Dark -> Light in one live specimen."""
    ensure_closed(probe)
    if not material:
        check_choice(probe)
    for index, dark in enumerate((False, True, False)):
        expected = 'On' if dark else 'Off'
        eventually(lambda: one(probe, 'Dark theme')['toggle'] == expected,
                   'theme switch did not report its new state')
        canvas = 32 if dark else 243
        eventually(lambda: near(capture(probe.hwnd, output_size=None).getpixel((850, 400)),
                                (canvas,) * 3, tolerance=2),
                   'window surface did not follow the theme switch')
        if material:
            check_material_preview(probe, dark=dark, enabled=enabled)
        else:
            check_menu_border(probe, dark=dark)
            assert any(n['name'] == 'Reply' and role(n) == 'Text' for n in tree(probe)), (
                'theme switch reset the command result')
        if dark:
            probe.capture('theme-switched-dark' + ('-material' if material else ''))
        if index < 2:
            press(probe, 'Dark theme')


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
            ensure_closed(probe)
            open_menu(probe)
            probe.capture(f'{name}-open')
        finally:
            try:
                if automation is not None:
                    automation.close()
            finally:
                close_app(app, hwnd)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('--out', type=Path, default=ROOT / 'target' / 'windows-drop-down-button')
    arguments = parser.parse_args()
    arguments.out.mkdir(parents=True, exist_ok=True)
    render(['--light'], arguments.out, 'light', exercise)
    render(['--dark'], arguments.out, 'dark', exercise_dark)
    render(['--high-contrast-preview'], arguments.out, 'contrast', exercise_contrast)
    render(['--light', '--reduced-motion'], arguments.out, 'reduced-motion', check_reduced_motion)
    enabled = transparency_enabled()
    for name, flags, dark, contrast in (
        ('light', ['--light'], False, False),
        ('dark', ['--dark'], True, False),
        ('contrast', ['--high-contrast-preview'], False, True),
    ):
        render(flags + ['--reduced-motion', '--material-preview'], arguments.out,
               f'material-{name}',
               lambda probe: check_material_preview(probe, dark=dark,
                                                    contrast=contrast, enabled=enabled))
    render(['--light', '--reduced-motion'], arguments.out, 'theme-switch', check_theme_switch)
    render(['--light', '--reduced-motion', '--material-preview'], arguments.out,
           'theme-switch-material', lambda probe: check_theme_switch(
               probe, material=True, enabled=enabled))
    print('DropDownButton specimen: menu interaction, button states, contrast, motion, material and theme switch passed')


if __name__ == '__main__':
    sys.exit(main())
