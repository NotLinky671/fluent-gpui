"""Check cross-component focus and input paths in the unified Windows Gallery."""

import argparse
import ctypes as c
from pathlib import Path
import subprocess

from smoke_windows import (Automation, Probe, ROOT, capture, click, close_app,
                           eventually, has_focus, helpers, named, post, u)

TITLE = 'Fluent NSH Gallery'
TRIGGER = 'Open dialog'
INPUT = 'Display name'
SLIDE_1 = 'Carousel, slide 1 of 3. Design. Build a clear visual hierarchy.'
SLIDE_3 = 'Carousel, slide 3 of 3. Validate. Check interaction and accessibility.'


class GalleryAutomation(Automation):
    def request(self, command):
        if command != 'tree':
            return super().request(command)

        def snapshot():
            try:
                return (super(GalleryAutomation, self).request(command),)
            except AssertionError as error:
                message = str(error)
                stale_tree = 'FindAll' in message and 'Unrecognized error' in message
                stale_element = message.startswith((
                    'Exception calling "FindAll"',
                    'Exception calling "GetCurrentPropertyValue"',
                )) and message.endswith(': ""')
                if not (stale_tree or stale_element):
                    raise
                # Navigation and native editor changes can invalidate a UIA
                # element between the tree walk and an individual property read.
                return None

        return eventually(snapshot, 'UIA tree never stabilized')[0]


def find_gallery(pid):
    try:
        hwnd = helpers.find_window(pid)
    except RuntimeError:
        return None
    title = c.create_unicode_buffer(256)
    u.GetWindowTextW(hwnd, title, len(title))
    return hwnd if title.value == TITLE else None


def client_point(probe, name, role=None):
    matches = named(probe.automation.request('tree'), name, role)
    if not matches:
        return None
    assert len(matches) == 1, f'Duplicate accessible element: {name}'
    left, top, width, height = matches[0]['bounds']
    ox, oy = helpers.client_origin(probe.hwnd)
    w, h = helpers.client_size(probe.hwnd)
    x, y = round(left + width / 2 - ox), round(top + height / 2 - oy)
    return (x, y) if width > 0 and height > 0 and 0 <= x < w and 0 <= y < h else None


def show_samples(probe):
    w, h = helpers.client_size(probe.hwnd)
    ox, oy = helpers.client_origin(probe.hwnd)
    # Wheel in the scrollbar column: cards and the carousel sit under most of
    # the page body and consume the wheel for themselves.
    x, y = int(w * 0.985), h // 2
    post(probe.hwnd, 0x0200, 0, x | (y << 16))  # Establish the wheel target.
    where = ((ox + x) & 0xffff) | (((oy + y) & 0xffff) << 16)
    def visible():
        return (client_point(probe, TRIGGER, 'Button')
                and client_point(probe, INPUT, 'Edit')
                and client_point(probe, SLIDE_1, 'Group'))

    def scroll_until_visible():
        if visible():
            return True
        # Each poll costs a UIA tree walk, so scroll a few lines per check.
        for _ in range(3):
            post(probe.hwnd, 0x020a, (-120 & 0xffff) << 16, where)
        return False

    try:
        eventually(scroll_until_visible, 'Scrolled samples did not become visible', 20)
    except AssertionError:
        save(probe, 'scroll-failure')
        raise


def click_node(probe, name, role=None):
    point = eventually(lambda: client_point(probe, name, role), f'{name} not in client area')
    click(probe.hwnd, *point)


def save(probe, stage):
    probe.snapshot(stage)
    capture(probe.hwnd, output_size=None).save(probe.out / (stage + '.png'))


def exercise(probe):
    a = probe.automation
    def tree():
        return a.request('tree')

    def focus(name):
        eventually(lambda: has_focus(tree(), name), f'{name} did not receive focus')

    eventually(lambda: named(tree(), 'Primary', 'Button'), 'Foundations missing')
    save(probe, 'foundations')
    show_samples(probe)
    save(probe, 'component-samples')

    a.request('focus ' + TRIGGER)
    focus(TRIGGER)
    probe.key(0x0d)
    focus('Cancel')
    modal = probe.snapshot('modal-open')
    assert any(n['dialog'] for n in named(modal, 'Publish changes?'))
    assert not any(named(modal, name) for name in ('Primary', TRIGGER, INPUT, SLIDE_1))
    probe.key(0x09)
    focus('Publish')
    probe.key(0x09)
    focus('Cancel')
    probe.key(0x1b)
    focus(TRIGGER)
    save(probe, 'modal-closed')

    click_node(probe, INPUT, 'Edit')
    focus(INPUT)
    probe.type_text('Fluent 文字')
    eventually(lambda: named(tree(), 'Selection 9–9'), 'Text did not reach the native editor')
    probe.key(0x25)  # Arrow Left must reach the editor, not the carousel.
    eventually(lambda: named(tree(), 'Selection 8–8'), 'The left arrow did not move the caret')
    assert named(tree(), SLIDE_1, 'Group'), 'The carousel moved while typing'
    probe.key(0x71)

    def editor(masked):
        matches = named(tree(), INPUT, 'Edit')
        return matches[0] if len(matches) == 1 and matches[0]['focused'] and matches[0]['password'] == masked else None

    field = eventually(lambda: editor(True), 'F2 did not focus the masked editor')
    assert field['protected']['value_empty'] and field['protected']['text_empty']
    assert named(tree(), 'Selection 8–8'), 'Masking changed the selection'
    save(probe, 'masked-input')
    probe.key(0x71)
    field = eventually(lambda: editor(False), 'F2 did not restore the plain editor')
    assert field['value'] == 'Fluent 文字'
    assert named(tree(), 'Selection 8–8'), 'Unmasking changed the selection'
    probe.key(0x0d)
    eventually(lambda: named(tree(), 'Submitted: Fluent 文字'), 'Enter did not submit the value')

    click_node(probe, SLIDE_1, 'Group')
    focus(SLIDE_1)
    a.request('watch')
    probe.key(0x25)
    focus(SLIDE_3)
    probe.expect_carousel_name(SLIDE_3)
    probe.key(0x27)
    focus(SLIDE_1)
    probe.expect_carousel_name(SLIDE_1)
    probe.key(0x71)  # F2 outside the input has no effect.
    click_node(probe, INPUT, 'Edit')
    assert eventually(lambda: editor(False), 'F2 in the carousel changed masking')['value'] == 'Fluent 文字'
    save(probe, 'composed-controls')
    print('Unified Gallery: modal isolation and focus return, scoped input and carousel keys passed', flush=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--exe', type=Path, default=ROOT / 'target/debug/fluent-nsh-gallery.exe')
    parser.add_argument('--out', type=Path, default=ROOT / 'target/windows-unified-smoke')
    args = parser.parse_args()
    args.out.mkdir(parents=True, exist_ok=True)
    with (args.out / 'native.log').open('wb') as log:
        app = subprocess.Popen([str(args.exe.resolve())], stdout=log, stderr=log)
        hwnd = automation = None
        try:
            hwnd = eventually(lambda: find_gallery(app.pid), 'Unified Gallery did not open', 15)
            automation = GalleryAutomation(hwnd, log)
            exercise(Probe(hwnd, args.out, automation))
        finally:
            try:
                if automation is not None:
                    automation.close()
            finally:
                close_app(app, hwnd)


if __name__ == '__main__':
    main()
