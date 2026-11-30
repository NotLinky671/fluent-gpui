"""Rebuild or check the NSH icon assets from the pinned upstream tar.gz."""

import argparse
from pathlib import Path
import re
import tarfile
import zlib

REVISION = 'a3de63245b4fa49c30e20d9838593a105affe774'
ROOT = f'fluentui-system-icons-{REVISION}'
ASSETS = Path(__file__).resolve().parents[1] / 'assets'
FILENAME = re.compile(r'ic_fluent_([a-z0-9_]+)_(\d+)_(regular|filled|color|light)(?:_(ltr|rtl))?\.svg')
MONOCHROME = re.compile(rb'((?:fill|stroke)=")#(?:212121|242424)(")', re.IGNORECASE)
STANDALONE = {
    16: ('apps', 'arrow_left', 'navigation', 'chevron_down'),
    20: ('home', 'button', 'checkbox_checked', 'radio_button', 'toggle_right',
         'textbox', 'clipboard_task', 'window_apps', 'slide_multiple', 'apps',
         'settings', 'color'),
}


def generate(source):
    variants = {}
    license_text = None
    with tarfile.open(source, 'r|gz') as archive:
        for entry in archive:
            if not entry.isfile():
                continue
            folder, *path = entry.name.split('/')
            if folder != ROOT:
                raise ValueError(f'Unexpected archive prefix: {folder!r}; expected {ROOT!r}')
            if path == ['LICENSE']:
                license_text = archive.extractfile(entry).read()
                continue
            if len(path) != 4 or path[0] != 'assets' or path[2] != 'SVG' or not path[3].endswith('.svg'):
                continue
            match = FILENAME.fullmatch(path[3])
            if not match:
                raise ValueError(f'Unexpected SVG filename: {entry.name}')
            name, size, style, direction = match.groups()
            key = name, int(size), style, direction or ''
            if key in variants:
                raise ValueError(f'Duplicate icon: {key}')
            markup = archive.extractfile(entry).read().strip()
            if not markup.startswith(b'<svg') or not markup.endswith(b'</svg>'):
                raise ValueError(f'Invalid SVG document: {entry.name}')
            if style != 'color':
                # Replace the authored neutral foreground while preserving
                # gradients, secondary fills, mask inks, and color variants.
                markup = MONOCHROME.sub(rb'\1currentColor\2', markup)
            variants[key] = markup

    if license_text is None or len(variants) != 20957:
        raise ValueError('Pinned icon archive is incomplete')
    index = []
    packed = bytearray()
    for (name, size, style, direction), markup in sorted(variants.items()):
        compressed = zlib.compress(markup, level=9)
        index.append(f'{name}\t{size}\t{style}\t{direction}\t{len(packed)}\t{len(compressed)}\n')
        packed.extend(compressed)
    return {
        'fluent-icons.tsv': ''.join(index).encode('ascii'),
        'fluent-icons.zlib': packed,
        'fluent-icons.LICENSE': license_text,
        **{
            f'{name.replace("_", "-")}-{size}-regular.svg': variants[name, size, 'regular', ''] + b'\n'
            for size, names in STANDALONE.items()
            for name in names
        },
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('archive', type=Path, help=f'GitHub codeload tar.gz for {REVISION}')
    parser.add_argument('--check', action='store_true', help='fail if the committed assets differ')
    args = parser.parse_args()
    outputs = generate(args.archive)
    if not args.check:
        ASSETS.mkdir(exist_ok=True)
    for name, data in outputs.items():
        path = ASSETS / name
        if args.check:
            if path.read_bytes() != data:
                raise SystemExit(f'Mismatch: {path}')
        else:
            path.write_bytes(data)
    print(f'{len(outputs)} icon assets {"verified" if args.check else "generated"}')


if __name__ == '__main__':
    main()
