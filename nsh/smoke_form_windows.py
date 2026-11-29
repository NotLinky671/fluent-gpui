"""Exercise the composed feedback form in the native Windows Gallery."""

import argparse
from pathlib import Path
import subprocess

from smoke_unified_windows import GalleryAutomation, client_point, click_node, find_gallery, save
from smoke_windows import Probe, ROOT, click, close_app, eventually, helpers, named, post

NAME = 'Your name'
NOTES = 'Your feedback'
REFERENCE = 'Reference'
SUBMIT = 'Submit feedback'


def show_form(probe, status):
    hwnd = probe.hwnd
    width, height = helpers['client_size'](hwnd)
    ox, oy = helpers['client_origin'](hwnd)
    x, y = width - 35, height // 2  # Don't scroll inside the textarea.
    post(hwnd, 0x0200, 0, x | (y << 16))
    where = ((ox + x) & 0xffff) | (((oy + y) & 0xffff) << 16)

    def visible():
        if all(client_point(probe, name, role) for name, role in
               [(NAME, 'Edit'), (NOTES, 'Edit'), (SUBMIT, 'Button'), (status, None)]):
            return True
        post(hwnd, 0x020a, (-120 & 0xffff) << 16, where)
        return False

    eventually(visible, 'Feedback form did not scroll into view')


def exercise(probe):
    automation = probe.automation

    def tree():
        return automation.request('tree')

    def field(name):
        editors = named(tree(), name, 'Edit')
        assert len(editors) == 1, f'Expected one accessible editor for {name}, got {len(editors)}'
        return editors[0]

    def focus(name):
        return eventually(lambda: (node if (node := field(name))['focused'] else None),
                          f'{name} did not receive focus')

    def value(name, expected):
        eventually(lambda: (field(name)['value'] or '').replace('\r\n', '\n').replace('\r', '\n') == expected,
                   f'{name} did not expose expected value {expected!r}')

    def see(text):
        eventually(lambda: named(tree(), text), f'Missing status: {text}')

    show_form(probe, 'No feedback submitted yet.')
    assert 'Required.' in field(NAME)['help']
    assert 'Enter starts a new line.' in field(NOTES)['help']
    assert field(REFERENCE)['readonly'] is True and field(REFERENCE)['enabled'] is True
    save(probe, 'initial')

    def click_label(name):
        left, top, _, _ = field(name)['bounds']
        ox, oy = helpers['client_origin'](probe.hwnd)
        scale = helpers['scale_of'](probe.hwnd)
        x, y = round(left - ox + 18 * scale), round(top - oy - 12 * scale)
        click(probe.hwnd, x, y)
        focus(name)

    click_label(NOTES)
    click_label(NAME)
    click_node(probe, SUBMIT, 'Button')
    focus(NAME)
    see('Complete the required fields.')
    see('Error: Enter a display name.')
    see('Error: Enter feedback before sending.')
    assert 'Error: Enter a display name.' in field(NAME)['help']
    assert 'Error: Enter feedback before sending.' in field(NOTES)['help']
    show_form(probe, 'Complete the required fields.')
    save(probe, 'invalid')

    probe.type_text('Morgan')
    value(NAME, 'Morgan')
    eventually(lambda: 'Error:' not in field(NAME)['help'] and not named(tree(), 'Error: Enter a display name.'),
               'Corrected name stayed invalid')
    click_node(probe, SUBMIT, 'Button')
    focus(NOTES)
    probe.type_text('短评')
    value(NOTES, '短评')
    see('Warning: More detail may help us understand the feedback.')
    assert 'Warning:' in field(NOTES)['help'] and 'Error:' not in field(NOTES)['help']
    click_node(probe, SUBMIT, 'Button')
    see('Feedback received for Morgan (1 line).')

    click_node(probe, NOTES, 'Edit')
    focus(NOTES)
    probe.key(0x23)  # End
    probe.key(0x0d)  # Enter should insert a line, not submit.
    probe.type_text('A second line')
    value(NOTES, '短评\nA second line')
    assert not named(tree(), 'Feedback received for Morgan (2 lines).')
    probe.key(0x09)  # Tab navigates, not inserts a tab.
    focus(REFERENCE)
    before = field(REFERENCE)['value']
    probe.type_text('must not edit')
    probe.key(0x09)
    eventually(lambda: any(n['focused'] for n in named(tree(), SUBMIT, 'Button')),
               'Tab after the read-only field did not reach submit')
    value(REFERENCE, before)
    value(NOTES, '短评\nA second line')
    probe.key(0x0d)
    see('Feedback received for Morgan (2 lines).')
    show_form(probe, 'Feedback received for Morgan (2 lines).')
    save(probe, 'submitted')
    print('Form: label focus, error descriptions, warning, multiline editing, Tab, read-only and submission passed', flush=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--exe', type=Path, default=ROOT / 'target/debug/fluent-nsh-gallery.exe')
    parser.add_argument('--out', type=Path, default=ROOT / 'target/windows-form-smoke')
    parser.add_argument('--contrast-preview', action='store_true')
    args = parser.parse_args()
    args.out.mkdir(parents=True, exist_ok=True)
    flags = ['--high-contrast-preview'] if args.contrast_preview else []
    with (args.out / 'native.log').open('wb') as log:
        app = subprocess.Popen([str(args.exe.resolve()), *flags], stdout=log, stderr=log)
        hwnd = automation = None
        try:
            hwnd = eventually(lambda: find_gallery(app.pid), 'Unified Gallery did not open', 15)
            automation = GalleryAutomation(hwnd, log)
            probe = Probe(hwnd, args.out, automation)
            try:
                exercise(probe)
            except AssertionError:
                probe.capture('failure')
                raise
        finally:
            try:
                if automation is not None:
                    automation.close()
            finally:
                close_app(app, hwnd)


if __name__ == '__main__':
    main()
