"""Exercise the composed feedback form in the native Windows Gallery."""

import argparse
from pathlib import Path
import subprocess

from smoke_unified_windows import GalleryAutomation, client_point, click_node, find_gallery, save
from smoke_windows import Probe, ROOT, click, close_app, eventually, helpers, named, post

NAME = 'Your name'
NOTES = 'Your feedback'
REFERENCE = 'Reference'
CATEGORY = 'Feedback category'
SUBMIT = 'Submit feedback'


def show_form(probe, status):
    hwnd = probe.hwnd
    width, height = helpers['client_size'](hwnd)
    ox, oy = helpers['client_origin'](hwnd)
    inset = round(16 * probe.scale)
    x, y = width - inset, height // 2  # Wheel over the content margin, clear of the navigation pane.
    post(hwnd, 0x0200, 0, x | (y << 16))
    where = ((ox + x) & 0xffff) | (((oy + y) & 0xffff) << 16)

    def visible():
        if all(client_point(probe, name, role) for name, role in
               [(NAME, 'Edit'), (CATEGORY, 'ComboBox'), (NOTES, 'Edit'),
                (SUBMIT, 'Button'), (status, None)]):
            return True
        post(hwnd, 0x020a, (-600 & 0xffff) << 16, where)
        return False

    try:
        eventually(visible, 'Feedback form did not scroll into view')
    except AssertionError:
        probe.snapshot('scroll-failure')
        raise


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

    if not client_point(probe, 'Show Feedback form samples', 'Button'):
        click_node(probe, 'Toggle navigation', 'Button')
    click_node(probe, 'Show Feedback form samples', 'Button')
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
    exercise_category(probe)
    print('Form: fields, validation, native editing, searchable category and submission passed', flush=True)


def category_node(probe):
    nodes = named(probe.automation.request('tree'), CATEGORY, 'ComboBox')
    assert len(nodes) == 1, f'Expected one accessible category ComboBox, got {nodes}'
    return nodes[0]


def exercise_category(probe):
    def nodes(name):
        return named(probe.automation.request('tree'), name)

    def state(expanded, value=None):
        def matches():
            node = category_node(probe)
            return (node['focused'] and node['expanded'] == expanded
                    and (value is None or node['value'] == value))
        eventually(matches, f'Category did not keep focus with {expanded=} and {value=}')

    click_node(probe, CATEGORY, 'ComboBox')
    probe.key(0x28)  # Down opens the list.
    state('Expanded')
    unavailable = eventually(lambda: nodes('Billing (unavailable)'), 'Disabled category did not render')
    assert not unavailable[0]['enabled']
    save(probe, 'category-expanded')
    probe.key(0x1b)
    state('Collapsed', '')
    probe.key(0x28)
    state('Expanded')
    probe.key(0x28)  # Skip the disabled Billing option after Bug report.
    probe.key(0x0d)
    state('Collapsed', 'Feature request')
    probe.type_text('zzzzz')
    state('Expanded', 'zzzzz')
    eventually(lambda: nodes('No matching options'), 'Missing empty search state')
    probe.key(0x1b)
    state('Collapsed', 'Feature request')
    probe.type_text('Bug')
    state('Expanded', 'Bug')
    eventually(lambda: nodes('Bug report'), 'Matching category did not render')
    assert not nodes('Feature request'), 'Unmatched category remains visible in filtered list'
    save(probe, 'category-filtered')
    probe.key(0x28)
    probe.key(0x0d)
    state('Collapsed', 'Bug report')
    eventually(lambda: nodes('Selected: Bug report'), 'Missing accepted selection announcement')
    probe.key(0x09)
    eventually(lambda: any(n['focused'] for n in named(probe.automation.request('tree'), NOTES, 'Edit')),
               'Tab from selected category did not reach feedback editor')
    click_node(probe, SUBMIT, 'Button')
    summary = 'Feedback received for Morgan (2 lines, Bug report).'
    eventually(lambda: nodes(summary), 'Selected category was not used in submission')
    show_form(probe, summary)
    save(probe, 'category-submitted')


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
