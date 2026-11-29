"""Run real Windows input and UI Automation against the dedicated NSH Gallery."""

import argparse
import ctypes as c
from pathlib import Path
import subprocess

from smoke_windows import (Automation, ROOT, capture, click, close_app,
                           eventually, helpers, key, named, post, u)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--exe', type=Path, default=ROOT / 'target/debug/fluent-nsh-gallery.exe')
    parser.add_argument('--out', type=Path, default=ROOT / 'target/windows-controls-smoke')
    parser.add_argument('--contrast-preview', action='store_true')
    args = parser.parse_args()
    args.out.mkdir(parents=True, exist_ok=True)

    def find_window(pid):
        try:
            hwnd = helpers['find_window'](pid)
        except RuntimeError:
            return None
        title = c.create_unicode_buffer(256)
        u.GetWindowTextW(hwnd, title, len(title))
        return hwnd if title.value == 'Fluent NSH Gallery' else None

    with (args.out / 'native.log').open('wb') as log:
        command = [str(args.exe.resolve())]
        if args.contrast_preview:
            command.append('--high-contrast-preview')
        app = subprocess.Popen(command, stdout=log, stderr=log)
        hwnd = automation = None
        try:
            hwnd = eventually(lambda: find_window(app.pid), 'Gallery did not open', 15)
            automation = Automation(hwnd, log)

            def node(name):
                matches = named(automation.request('tree'), name)
                assert len(matches) <= 1, f'Duplicate accessible name: {name}'
                return matches[0] if matches else {}

            def expect(name, **fields):
                def present():
                    value = node(name)
                    return value and all(value[k] == expected for k, expected in fields.items())
                eventually(present, f'{name!r} did not report {fields}')

            def origin_point(name, dx=0, dy=0):
                left, top, width, height = node(name)['bounds']
                assert width > 0 and height > 0, name
                x0, y0 = helpers['client_origin'](hwnd)
                return round(left + width / 2 - x0 + dx), round(top + height / 2 - y0 + dy)

            def mouse(name):
                click(hwnd, *origin_point(name))

            def shot(name):
                frame = capture(hwnd, output_size=None)
                frame.save(args.out / (name + '.png'))
                return frame

            expect('Primary', role='ControlType.Button', enabled=True)
            expect('Disabled button', role='ControlType.Button', enabled=False)
            expect('Activations: 0 · None yet')
            expect('Select all channels', role='ControlType.CheckBox', toggle='Indeterminate')
            expect('SMS updates (unavailable)', enabled=False, toggle='Off')
            expect('Delivery method', role='ControlType.Group')
            expect('Standard', role='ControlType.RadioButton', selected=True)
            expect('Express', role='ControlType.RadioButton', selected=False)
            expect('Same day (unavailable)', enabled=False, selected=False)
            expect('Automatic updates', toggle='Off')
            expect('Reminders', toggle='On')
            expect('Managed setting', enabled=False, toggle='On')
            automation.snapshot(args.out, 'initial')
            shot('initial')

            mouse('Primary')
            expect('Activations: 1 · Primary')
            expect('Primary', focused=True)
            key(hwnd, 0x20)
            expect('Activations: 2 · Primary')
            key(hwnd, 0x0D)
            expect('Activations: 3 · Primary')
            mouse('Disabled button')
            expect('Activations: 3 · Primary')
            # Start a press inside the button, then leave before releasing it.
            x, y = origin_point('Primary')
            moved = x | ((y - 44) << 16)
            post(hwnd, 0x0200, 0, x | (y << 16))
            post(hwnd, 0x0201, 1, x | (y << 16))
            post(hwnd, 0x0200, 1, moved)
            post(hwnd, 0x0202, 0, moved)
            expect('Activations: 3 · Primary')
            mouse('Primary')
            expect('Activations: 4 · Primary')

            mouse('Select all channels')
            expect('Select all channels', toggle='On')
            expect('Email updates', toggle='On')
            expect('Desktop updates', toggle='On')
            expect('Channels selected: 2 of 2')
            key(hwnd, 0x20)
            expect('Select all channels', toggle='Off')
            expect('Email updates', toggle='Off')
            expect('Desktop updates', toggle='Off')
            mouse('Desktop updates')
            expect('Select all channels', toggle='Indeterminate')
            expect('Channels selected: 1 of 2')
            mouse('SMS updates (unavailable)')
            expect('SMS updates (unavailable)', toggle='Off')
            expect('Channels selected: 1 of 2')

            expect('Desktop updates', focused=True)
            key(hwnd, 0x09)
            expect('Standard', focused=True, selected=True)
            key(hwnd, 0x28)  # Down: skip the disabled middle choice.
            expect('Express', focused=True, selected=True)
            expect('Standard', selected=False)
            expect('Delivery: Express')
            key(hwnd, 0x28)  # Down: wrap back to the first radio.
            expect('Standard', focused=True, selected=True)
            expect('Express', selected=False)
            key(hwnd, 0x09)  # The group is one Tab stop.
            expect('Automatic updates', focused=True, toggle='Off')
            key(hwnd, 0x20)
            expect('Automatic updates', toggle='On')
            mouse('Reminders')
            expect('Reminders', toggle='Off')
            mouse('Managed setting')
            expect('Managed setting', enabled=False, toggle='On')
            expect('Updates: On · Reminders: Off')
            automation.snapshot(args.out, 'after')
            frame = shot('after')
            scale = helpers['scale_of'](hwnd)
            print(f'Native controls passed: {frame.width}x{frame.height}, DPI {scale:.0%}', flush=True)

            # Narrow the owned window without relying on desktop focus or the mouse.
            from ctypes import wintypes as w
            resize = u.SetWindowPos
            resize.argtypes = [w.HWND, w.HWND, c.c_int, c.c_int, c.c_int, c.c_int, w.UINT]
            resize.restype = w.BOOL
            flags = 0x0002 | 0x0004 | 0x0010  # NOMOVE | NOZORDER | NOACTIVATE
            assert resize(hwnd, None, 0, 0, round(560 * scale), frame.height, flags)

            def wrapped():
                tree = automation.request('tree')
                button, checkbox = (named(tree, name)[0]['bounds'] for name in ('Button', 'Checkbox'))
                return abs(button[0] - checkbox[0]) <= 2 and checkbox[1] > button[1]

            eventually(wrapped, 'The first two cards did not stack in the narrow client area')
            shot('narrow')
        finally:
            try:
                if automation is not None:
                    automation.close()
            finally:
                close_app(app, hwnd)


if __name__ == '__main__':
    main()
