"""Exercise the standalone DropDownButton specimen.

The specimen is the control on its own: a text trigger, an icon trigger and a
switch that disables both. This probe checks what WinUI's DropDownButton page
shows — the flyout's place and size, choosing a command, the keyboard path, the
disabled state — plus the pixels WinUI gives the trigger and its rows.
"""

import argparse
import json
import math
import subprocess
import sys
import time
from pathlib import Path

from PIL import Image, ImageChops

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
ROW_HEIGHT = 27.0
ROW_GAP = 4.0
ROW_EDGE = 5.0  # 1 DIP stroke + 2 DIP presenter padding + 2 DIP row margin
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


def settled_menu_rows(probe, panel, *, border=1):
    _, top, _, height = panel['bounds']
    edge = (ROW_EDGE + border - 1) * probe.scale

    def arrived():
        items = rows(probe)
        if len(items) != len(ROWS):
            return None
        _, y, _, h = items[-1]['bounds']
        return items if abs(top + height - y - h - edge) <= 2 else None

    return eventually(arrived, 'menu rows did not settle inside the panel')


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

    items = settled_menu_rows(probe, panel)
    names = [row['name'] for row in items]
    assert names == ROWS, f'the flyout holds {names}, not {ROWS}'
    bounds = [row['bounds'] for row in items]
    # UIA clips and rounds item rectangles individually at fractional DPI.
    # Check both the top-to-top pitch and the gap between painted rows.
    for name, (_, _, _, row_height) in zip(names, bounds):
        assert abs(row_height - ROW_HEIGHT * probe.scale) <= 2, (
            f'{name!r} height differs from the WinUI desktop row: {row_height}px')
    for (_, y1, _, h1), (_, y2, _, _) in zip(bounds, bounds[1:]):
        assert abs(y2 - y1 - (ROW_HEIGHT + ROW_GAP) * probe.scale) <= 1, bounds
        assert abs(y2 - y1 - h1 - ROW_GAP * probe.scale) <= 2, bounds
    expected_height = len(ROWS) * ROW_HEIGHT + (len(ROWS) - 1) * ROW_GAP + 2 * ROW_EDGE
    assert abs(height - expected_height * probe.scale) <= 2, (
        f'menu height differs from the WinUI desktop panel: {height}px')
    assert abs(bounds[0][1] - top - ROW_EDGE * probe.scale) <= 2, bounds
    expanded = one(probe, TEXT, 'Button')
    assert expanded['expanded'] == 'Expanded', 'the trigger does not report Expanded'
    eventually(lambda: one(probe, ROWS[0], 'MenuItem')['focused'],
               'a pointer open did not focus the first menu item')
    assert any(node['name'] == 'Expanded' for node in tree(probe)), 'the specimen did not see the open request'


def ensure_closed(probe):
    if menu(probe):
        key(probe.hwnd, 0x1B)
        eventually(lambda: closed(probe), 'Escape left the flyout open')


def check_choice(probe):
    ensure_closed(probe)
    panel = open_menu(probe)
    # The command's UIA bounds move with the entry slide.
    settled_menu_rows(probe, panel)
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


def check_light_dismiss(probe):
    ensure_closed(probe)
    open_menu(probe)
    press(probe, DISABLE)
    eventually(lambda: closed(probe), 'clicking outside left the flyout open')
    assert one(probe, TEXT, 'Button')['enabled'], 'the dismiss click toggled the background checkbox'
    assert one(probe, DISABLE)['toggle'] == 'Off', 'the background checkbox received the dismiss click'
    eventually(lambda: one(probe, TEXT, 'Button')['focused'],
               'the dismiss click did not restore focus to the trigger')


def check_keyboard(probe):
    ensure_closed(probe)
    trigger = one(probe, TEXT, 'Button')
    if not trigger['focused']:
        press(probe, TEXT)
        ensure_closed(probe)
    key(probe.hwnd, 0x20)
    eventually(lambda: menu(probe), 'Space on the trigger did not open the flyout')
    eventually(lambda: one(probe, ROWS[0], 'MenuItem')['focused'],
               'Space did not focus the first menu item')
    key(probe.hwnd, 0x28)
    eventually(lambda: one(probe, ROWS[1], 'MenuItem')['focused'],
               'Down did not move to the second menu item')
    key(probe.hwnd, 0x1B)
    eventually(lambda: closed(probe), 'Escape left the flyout open after the keyboard opened it')

    for name, code in (('Enter', 0x0D), ('Down', 0x28), ('Up', 0x26)):
        eventually(lambda: one(probe, TEXT, 'Button')['focused'],
                   f'the trigger did not regain focus before {name}')
        key(probe.hwnd, code)
        eventually(lambda: named(rows(probe), ROWS[0], 'MenuItem')
                   and one(probe, ROWS[0], 'MenuItem')['focused'],
                   f'{name} did not open the flyout at the first item')
        ensure_closed(probe)


def check_automation(probe):
    ensure_closed(probe)
    probe.automation.request(f'expand {TEXT}')
    eventually(lambda: named(rows(probe), ROWS[0], 'MenuItem')
               and one(probe, ROWS[0], 'MenuItem')['focused'],
               'UI Automation Expand did not focus the first menu item')
    probe.automation.request(f'expand {TEXT}')
    assert one(probe, TEXT, 'Button')['expanded'] == 'Expanded'
    probe.automation.request(f'collapse {TEXT}')
    eventually(lambda: closed(probe), 'UI Automation Collapse left the flyout open')
    probe.automation.request(f'collapse {TEXT}')
    assert one(probe, TEXT, 'Button')['expanded'] == 'Collapsed'


def check_controlled_disabled(probe):
    trigger = 'Controlled disabled'
    assert not one(probe, trigger, 'Button')['enabled']
    assert one(probe, trigger, 'Button')['expanded'] == 'Expanded'

    def check_refused_close(count):
        eventually(lambda: named(tree(probe), f'Close requests: {count}', 'Text'),
                   'the controlled caller did not receive exactly one close request')
        assert one(probe, trigger, 'Button')['expanded'] == 'Expanded'
        assert menu(probe), 'the menu ignored the controlled caller’s refusal'

    key(probe.hwnd, 0x1B)
    check_refused_close(1)
    press(probe, 'Command')
    check_refused_close(2)
    assert named(tree(probe), 'Command performed', 'Text')
    press(probe, 'Accept closing')
    check_refused_close(3)

    probe.automation.request('invoke Accept closing')
    press(probe, 'Command')
    eventually(lambda: closed(probe), 'the caller accepted the close, but the menu stayed open')
    assert one(probe, trigger, 'Button')['expanded'] == 'Collapsed'
    assert named(tree(probe), 'Close requests: 4', 'Text')


def check_icon_trigger(probe, *, dark=False, contrast=False):
    ensure_closed(probe)
    theme = 'contrast' if contrast else 'dark' if dark else 'light'
    origin_x, origin_y = helpers.client_origin(probe.hwnd)
    border = 2 if contrast else 1

    def px(value):
        return round(value * probe.scale)

    def sample(panel, suffix):
        items = settled_menu_rows(probe, panel, border=border)
        frame = capture(probe.hwnd, output_size=None)
        x, y, w, h = panel['bounds']
        frame.crop((x - origin_x, y - origin_y, x + w - origin_x,
                    y + h - origin_y)).save(probe.out / f'{theme}-{suffix}-flyout.png')
        return items, frame

    def ink(frame, row, start, end):
        x, y, w, h = row['bounds']
        left, top = x - origin_x, y - origin_y
        def foreground(dx, dy):
            gray = sum(frame.getpixel((left + dx, top + dy))[:3]) / 3
            return gray > 150 if dark or contrast else gray < 110

        return frozenset((dx, dy) for dy in range(px(4), h - px(4))
                         for dx in range(px(start), min(px(end), w - px(4)))
                         if foreground(dx, dy))

    plain_panel = open_menu(probe)
    plain_rows, plain = sample(plain_panel, 'text-trigger')
    assert not ink(plain, plain_rows[0], 46, 88), 'Send in the text-only flyout moved to an icon column'
    plain_starts = [min(x for x, _ in ink(plain, row, 8, 88)) for row in plain_rows]
    ensure_closed(probe)
    press(probe, ICON)
    panel = eventually(lambda: menu(probe), 'the icon trigger never opened its flyout')[0]
    items, frame = sample(panel, 'icon-trigger')
    names = [row['name'] for row in items]
    assert names == ROWS, f'the icon flyout holds {names}, not {ROWS}'
    assert not any(role(node) == 'Image' for node in tree(probe)), 'a decorative icon appears in UIA'
    assert one(probe, ICON, 'Button')['expanded'] == 'Expanded'
    assert abs(panel['bounds'][3] - plain_panel['bounds'][3]) <= 2, 'icons changed the flyout height'
    masks = set()
    for row, plain_start in zip(items, plain_starts):
        name = row['name']
        label = ink(frame, row, 37, 110)
        assert label and abs(min(x for x, _ in label) - plain_start - px(28)) <= 2, (
            f'{name!r}: the leading icon did not reserve the WinUI 28 DIP label offset')
        mask = ink(frame, row, 11, 27)
        assert len(mask) >= 6, f'{name!r}: the leading icon is missing'
        masks.add(mask)
        assert not ink(frame, row, 28, 37), f'{name!r}: icon and text are not separated'
    assert len(masks) == len(ROWS), 'the commands do not have distinct icons'
    key(probe.hwnd, 0x1B)
    eventually(lambda: closed(probe), 'Escape left the icon flyout open')
    eventually(lambda: one(probe, ICON, 'Button')['focused'], 'Escape did not restore trigger focus')

    press(probe, ICON)
    panel = eventually(lambda: menu(probe), 'could not reopen the icon flyout')[0]
    reply = settled_menu_rows(probe, panel, border=border)[1]
    x, y, _, h = reply['bounds']
    click(probe.hwnd, x - origin_x + px(19), y - origin_y + h // 2)
    eventually(lambda: closed(probe), 'clicking the decorative icon did not select its row')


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


def check_chevron_motion(probe, trigger, *, reduced=False):
    """Track the native chevron independently of fill and menu animation."""
    ensure_closed(probe)
    x, y, width, height = one(probe, trigger, 'Button')['bounds']
    ox, oy = helpers.client_origin(probe.hwnd)
    right = x - ox + width - round(11 * probe.scale)
    left = right - round(12 * probe.scale)
    center = y - oy + height // 2
    half = round(8 * probe.scale)
    box = (left, center - half, right, center + half)

    def read():
        crop = capture(probe.hwnd, output_size=None).crop(box)
        # Both outside columns sample the current fill, excluding the glyph.
        weights = [sum(abs(a - b) for col in range(2, crop.width - 2)
                       for a, b in zip(crop.getpixel((col, row)), crop.getpixel((0, row))))
                   for row in range(crop.height)]
        assert sum(weights), 'could not see the chevron in its 12 DIP slot'
        centroid = sum(row * weight for row, weight in enumerate(weights)) / sum(weights)
        return centroid, crop

    rest, _ = read()
    samples = {}

    def record(name, duration):
        start = time.perf_counter()
        samples[name] = frames = []
        while True:
            position, crop = read()
            elapsed = time.perf_counter() - start
            frames.append((round(elapsed * 1000, 2), round((position - rest) / probe.scale, 3)))
            if elapsed >= duration:
                return crop

    topmost(probe.hwnd, True)
    mouse_down = False
    try:
        u.SetCursorPos(x + width // 2, y + height // 2)
        hover = record('hover', 0.12)
        u.mouse_event(0x0002, 0, 0, 0, None)
        mouse_down = True
        pressed = record('press', 0.21)
        u.mouse_event(0x0004, 0, 0, 0, None)
        mouse_down = False
        released = record('release', 0.36)
        stem = ('reduced-' if reduced else '') + trigger.lower().replace(' ', '-')
        for suffix, crop in [('hover', hover), ('pressed', pressed), ('settled', released)]:
            crop.resize((crop.width * 6, crop.height * 6), Image.Resampling.NEAREST).save(
                probe.out / f'{stem}-chevron-{suffix}.png')
        evidence = probe.out / f'{stem}-chevron-motion.json'
        evidence.write_text(json.dumps(samples, indent=2))
        assert all(abs(dy) <= 0.30 for _, dy in samples['hover']), samples
        assert 1.45 <= samples['press'][-1][1] <= 2.30, (
            'held press did not lower the chevron by approximately 1.875 DIP', samples)
        assert abs(samples['release'][-1][1]) <= 0.30, samples
        if reduced:
            assert all(abs(dy) <= 0.30 or 1.45 <= dy <= 2.30
                       for name in ('press', 'release') for _, dy in samples[name]), samples
        else:
            assert any(0.35 < dy < 1.45 for _, dy in samples['press']), samples
            assert any(dy < -0.35 for _, dy in samples['release']), (
                'release did not rebound above the resting chevron', samples)
        eventually(lambda: menu(probe), 'chevron press did not leave the menu open')
        ensure_closed(probe)
        if not reduced and trigger == TEXT:
            u.SetCursorPos(x + width // 2, y + height // 2)
            u.mouse_event(0x0002, 0, 0, 0, None)
            mouse_down = True
            record('quick-press', 0.035)
            u.mouse_event(0x0004, 0, 0, 0, None)
            mouse_down = False
            record('quick-release', 0.52)
            evidence.write_text(json.dumps(samples, indent=2))
            frames = [dy for _, dy in samples['quick-release']]
            assert samples['quick-press'][-1][1] < 1.45, samples
            peak = max(range(len(frames)), key=frames.__getitem__)
            assert frames[peak] > 1.45 and min(frames[peak:]) < -0.35, (
                'quick tap cut the press instead of queueing the release', samples)
            ensure_closed(probe)
            u.SetCursorPos(2, 2)
            for name, code in [('space', 0x20), ('enter', 0x0D), ('down', 0x28)]:
                eventually(lambda: one(probe, TEXT, 'Button')['focused'], 'trigger did not regain focus')
                key(probe.hwnd, code)
                record(name, 0.53)
                evidence.write_text(json.dumps(samples, indent=2))
                positions = [dy for _, dy in samples[name]]
                if name == 'down':
                    assert all(abs(dy) <= 0.30 for dy in positions), samples
                else:
                    assert max(positions) > 1.45 and min(positions) < -0.35, (
                        f'{name} opened the flyout but did not play the chevron feedback', samples)
                eventually(lambda: menu(probe), f'{name} did not open the flyout')
                ensure_closed(probe)
    finally:
        if mouse_down:
            u.mouse_event(0x0004, 0, 0, 0, None)
        u.SetCursorPos(2, 2)
        topmost(probe.hwnd, False)
        ensure_closed(probe)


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
    bottom = top + height
    center = left + width // 2
    box = (left, top, left + width, bottom)
    distances = [max(1, round(d * probe.scale / 1.5)) for d in (1, 5, 12, 20, 25)]

    def shadow_at(frame, edge, distances):
        return [closed_frame.getpixel((center, edge + d))[0] - frame.getpixel((center, edge + d))[0]
                for d in distances]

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
    closed_frame = capture(probe.hwnd, output_size=None)

    snapshots = []
    opening_shadow = []
    closing_shadow = []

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
            settled_loss = shadow_at(frame, bottom, distances)
            if record:
                snapshots.append(frame.crop(box))
                opening_shadow.append((shadow_at(frame, bottom, range(-(height // 2), 5)),
                                       settled_loss))
            else:
                closing_shadow.append(settled_loss)
        return frames

    opening = sample(lambda: click(probe.hwnd, tx, ty), 0.55, record=True)
    eventually(lambda: menu(probe), 'menu did not open after motion sample')
    closing = sample(lambda: key(probe.hwnd, 0x1B), 0.3)
    eventually(lambda: closed(probe), 'menu did not close after motion sample')
    offsets = [glyph_offset(image) for image in snapshots]
    # The matched glyph gives the panel's translation independently of its
    # fill and shadow. Sample immediately outside that same moving edge.
    moving_shadow = [stripe_loss[dy + height // 2 + 2] if score >= 0.95 else None
                     for (score, dy), (stripe_loss, _) in zip(offsets, opening_shadow)]
    fixed_shadow = [loss for _, loss in opening_shadow]
    evidence = {'open': opening, 'close': closing, 'stripe_height': len(stripe),
                'glyph_offsets': offsets, 'moving_shadow': moving_shadow,
                'opening_shadow': fixed_shadow,
                'closing_shadow': closing_shadow}
    name = 'reduced-motion' if reduced else 'light'
    (probe.out / f'{name}-menu-motion.json').write_text(json.dumps(evidence, indent=2))
    assert opening[-1][3] == len(stripe) and closing[-1][4:] == (243, 243), evidence
    contact, near_edge, middle, tail, far = fixed_shadow[-1]
    assert 24 <= contact <= 34 and contact >= near_edge >= middle, evidence
    assert 8 <= middle <= 18 and tail <= 7 and far <= 2, (
        'settled menu shadow extends farther than the WinUI profile: ' + str(evidence))
    assert closing_shadow[-1] == [0] * len(distances), evidence
    if reduced:
        assert all(loss in ([0] * len(distances), fixed_shadow[-1]) for loss in closing_shadow), evidence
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
        assert any(dy <= -round(24 * probe.scale) and moving is not None and moving >= 18
                   and fixed[0] <= 2 for (_, dy), moving, fixed in
                   zip(offsets, moving_shadow, fixed_shadow)), (
            'shadow did not follow the panel before it reached its final edge: ' + str(evidence))
        assert any(0 < loss[0] < contact for loss in closing_shadow), (
            'shadow disappeared without fading: ' + str(evidence))
        # Compare to this run's fully open stripe: acrylic noise changes
        # its extrema, so a fading stripe can still have a pixel at 247.
        open_min, open_max = opening[-1][4:]
        assert any(243 < low <= high <= open_max and low < open_min and high < open_max
                   for _, _, _, _, low, high in closing), (
            'menu disappeared without an intermediate opacity: ' + str(evidence))


def check_reduced_motion(probe):
    check_chevron_motion(probe, TEXT, reduced=True)
    check_menu_motion(probe, reduced=True)
    clear_hover(probe.hwnd)
    samples = fill_samples(probe, TEXT, samples=12)
    values = [pixel[0] for _, pixel in samples]
    assert values[-1] == 246 and all(value in (251, 246) for value in values), (
        f'the trigger faded with reduced motion enabled: {values}')


def check_menu_border(probe, *, dark=False, contrast=False):
    ensure_closed(probe)
    closed_frame = capture(probe.hwnd, output_size=None)
    panel = open_menu(probe)
    x, y, width, height = panel['bounds']
    ox, oy = helpers.client_origin(probe.hwnd)
    left, top = x - ox, y - oy
    border = 2 if contrast else 1
    assert abs(dip(probe, width) - (96 + 2 * border)) < 0.7

    settled_menu_rows(probe, panel, border=border)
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
    # Include any partially covered stroke pixel at fractional DPI. The
    # specimen's left edge crosses page text with colored ClearType fringes.
    stroke_pixels = border * probe.scale
    covered = math.ceil(stroke_pixels)
    straight = range(round(MENU_RADIUS * probe.scale), height - round(MENU_RADIUS * probe.scale))
    left_stroke = [frame.getpixel((left + dx, top + dy))[:3]
                   for dy in straight for dx in range(covered)]
    worst = max(left_stroke, key=lambda pixel: max(pixel) - min(pixel))
    assert max(worst) - min(worst) <= 5, f'page text bleeds through the menu stroke: {worst}'

    # Read all four straight edges. The stroke composites over the material
    # there, so derive its expected RGB from the nearby fill.
    alpha = 51 if dark else 15
    fill_range = (0, 0) if contrast else ((38, 53) if dark else (244, 252))
    interior = round(5 * probe.scale)
    for dx, dy, step_x, step_y in ((0, height // 4, 1, 0),
                                  (width - 1, height // 4, -1, 0),
                                  (width // 2, 0, 0, 1),
                                  (width // 2, height - 1, 0, -1)):
        pixels = [frame.getpixel((left + dx + i * step_x,
                                  top + dy + i * step_y))[:3]
                  for i in range(interior + 1)]
        fill = pixels[covered + 1]
        edge = (255, 255, 255) if contrast else tuple(
            round(channel * (255 - alpha) / 255) for channel in fill)
        assert all(near(pixel, edge, tolerance=3) for pixel in pixels[:int(stroke_pixels)]), (
            f'menu border does not match the flyout stroke over its material: {pixels}')
        assert all(fill_range[0] <= channel <= fill_range[1] for channel in pixels[interior]), pixels
        if contrast and stroke_pixels == covered:
            assert near(pixels[covered], (0, 0, 0), tolerance=2), pixels
    tag = 'contrast' if contrast else ('dark' if dark else 'light')
    frame.crop((left, top, left + width, top + height)).save(probe.out / f'{tag}-menu-border.png')

    def losses(x, y, dx, dy, distances):
        points = [(x + dx * d, y + dy * d) for d in distances]
        return [closed_frame.getpixel(point)[0] - frame.getpixel(point)[0] for point in points]

    distances = [max(1, round(d * probe.scale / 1.5)) for d in (1, 5, 12, 20, 25)]
    bottom = losses(left + width // 2, top + height, 0, 1, distances)
    right = losses(left + width, top + height // 2, 1, 0, distances[:3])
    profile = {'bottom': bottom, 'right': right}
    (probe.out / f'{tag}-menu-shadow.json').write_text(json.dumps(profile))
    if contrast:
        assert all(loss == 0 for loss in bottom + right), profile
    elif dark:
        assert bottom[0] > bottom[2] > bottom[-1] and bottom[-1] <= 2, profile
    ensure_closed(probe)


def check_dark(probe):
    check_pixels(probe, 45, 50)
    check_menu_border(probe, dark=True)


def exercise(probe):
    check_closed_state(probe)
    check_chevron_motion(probe, TEXT)
    check_chevron_motion(probe, ICON)
    check_menu_motion(probe)
    check_menu_border(probe)
    check_flyout_place(probe)
    check_choice(probe)
    check_escape(probe)
    check_light_dismiss(probe)
    check_keyboard(probe)
    check_automation(probe)
    check_pixels(probe, 251, 246)
    trigger_pixels(probe, ((26, 26, 26), (102, 102, 102)),
                   ((26, 26, 26), (141, 141, 141)), ((93, 93, 93), (140, 140, 140)))
    check_icon_trigger(probe)
    check_disabled(probe)


def exercise_dark(probe):
    check_closed_state(probe)
    check_flyout_place(probe)
    check_choice(probe)
    check_icon_trigger(probe, dark=True)
    check_dark(probe)
    trigger_pixels(probe, ((255, 255, 255), (200, 200, 200)),
                   ((255, 255, 255), (154, 154, 154)),
                   ((206, 206, 206), (148, 148, 148)), dark=True)


def exercise_contrast(probe):
    assert not one(probe, 'Dark theme')['enabled'], 'contrast must take precedence over preview theme'
    check_menu_border(probe, contrast=True)
    check_icon_trigger(probe, contrast=True)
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
    first, second, _ = settled_menu_rows(probe, panel, border=2 if contrast else 1)
    after = capture(probe.hwnd, output_size=None)
    # Sample the strip between menu rows. It spans blue and purple backing,
    # well away from the labels, borders and rounded corners.
    _, first_top, _, first_height = first['bounds']
    strip = (first_top + first_height + second['bounds'][1]) // 2 - oy
    points = [(left + round(offset * probe.scale), strip)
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


def render(flags, out, name, exercise_case, *, capture_open=True):
    log = out / f'{name}-stderr.txt'
    with log.open('wb') as errors:
        app, hwnd = launch(flags, errors)
        automation = None
        try:
            automation = Automation(hwnd, errors)
            probe = Probe(hwnd, out, automation)
            exercise_case(probe)
            probe.capture(name)
            if capture_open:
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
    render(['--light', '--reduced-motion', '--controlled-preview'], arguments.out,
           'controlled-disabled', check_controlled_disabled, capture_open=False)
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
