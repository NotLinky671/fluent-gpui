#!/usr/bin/env node
// Snapshots Fluent System Icons (MIT) for this repository.
//
// Usage:
//
//   node scripts/snapshot-icons.mjs                      # vendor/icons.json (embedded SVG bytes)
//   node scripts/snapshot-icons.mjs --catalog <path>     # vendor/icon-catalog.json (every icon name and size)
//   node scripts/snapshot-icons.mjs --all <repo-dir>     # crates/fluent-icons/data/icons-20.bin (20px bytes for every icon)
//   node scripts/snapshot-icons.mjs --checkmark-marks    # the two per-size Checkmark filled SVGs the checkbox draws
//
// The catalog lists names only: it is what the icon browser searches and what
// tells the library which sizes exist for a name. The snapshot embeds the SVG
// bytes of the icons the components actually use (ADR-0005).
//
// Network access happens here and only here: the generated files are committed,
// and `cargo xtask gen-icons --check` / `gen-icon-catalog --check` compare the
// committed output with them without touching the network.

import { writeFileSync, mkdirSync, readFileSync, readdirSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { execFileSync } from 'node:child_process';

const REPO = 'microsoft/fluentui-system-icons';
const REF = 'main';
const SIZE = 20;
const CATALOG_SIZES = [10, 12, 16, 20, 24, 28, 32, 48];
const CATALOG_STYLES = ['regular', 'filled', 'color'];
const CATALOG_FILES = {
  regular: 'icons_regular.md',
  filled: 'icons_filled.md',
  color: 'icons_color.md',
};

// snake name -> repository display name
const ICONS = {
  add: 'Add',
  arrow_left: 'Arrow Left',
  arrow_right: 'Arrow Right',
  checkmark: 'Checkmark',
  checkmark_circle: 'Checkmark Circle',
  chevron_down: 'Chevron Down',
  chevron_left: 'Chevron Left',
  chevron_right: 'Chevron Right',
  chevron_up: 'Chevron Up',
  dismiss: 'Dismiss',
  dismiss_circle: 'Dismiss Circle',
  error_circle: 'Error Circle',
  home: 'Home',
  info: 'Info',
  more_horizontal: 'More Horizontal',
  person: 'Person',
  search: 'Search',
  settings: 'Settings',
  subtract: 'Subtract',
  warning: 'Warning',
};

const STYLES = ['regular', 'filled'];

// Fluent draws the checkbox checkmark from size-specific artwork
// (`Checkmark12Filled` in the 16px box, `Checkmark16Filled` in the 20px one),
// but the embedded icon set above is 20px only. These two files are committed
// as plain assets inside the components crate so the checkbox can include
// them without enlarging the public icon tables.
const CHECKMARK_MARKS = [
  { displayName: 'Checkmark', style: 'filled', size: 12 },
  { displayName: 'Checkmark', style: 'filled', size: 16 },
];
const CHECKMARK_MARKS_DIR = 'crates/fluent-components/src/selection/checkmark';

async function fetchText(url) {
  const response = await fetch(url);
  if (!response.ok) throw new Error(`${response.status} for ${url}`);
  return response.text();
}

async function fetchSvg(displayName, style, size = SIZE) {
  const file = `ic_fluent_${displayName.toLowerCase().replaceAll(' ', '_')}_${size}_${style}.svg`;
  const url = `https://raw.githubusercontent.com/${REPO}/${REF}/assets/${encodeURIComponent(displayName)}/SVG/${file}`;
  const text = (await fetchText(url)).trim();
  if (!text.startsWith('<svg')) throw new Error(`not an svg: ${url}`);
  return text;
}

/// The catalog markdown is a table where the image column carries the file
/// name, so the authoritative snake name and style come from the URL.
function parseCatalog(text, style) {
  const found = new Map();
  const pattern = new RegExp(`ic_fluent_([a-z0-9_]+?)_(\\d+)_${style}`, 'g');
  for (const line of text.split('\n')) {
    if (!line.startsWith('|') || line.startsWith('|---') || line.startsWith('|Name')) continue;
    const cells = line.split('|');
    if (cells.length < 5) continue;
    const display = cells[1].trim();
    if (!display) continue;
    for (const match of line.matchAll(pattern)) {
      const [, snake, size] = match;
      const entry = found.get(snake) ?? { name: display, sizes: new Set() };
      entry.name = display;
      entry.sizes.add(Number(size));
      found.set(snake, entry);
    }
  }
  return found;
}

async function snapshotCatalog(outPath) {
  const merged = new Map();
  for (const style of CATALOG_STYLES) {
    const file = CATALOG_FILES[style];
    const text = await fetchText(`https://raw.githubusercontent.com/${REPO}/${REF}/${file}`);
    const parsed = parseCatalog(text, style);
    for (const [snake, entry] of parsed) {
      const target = merged.get(snake) ?? { name: entry.name, regular: [], filled: [], color: [] };
      target.name = target.name || entry.name;
      target[style] = [...entry.sizes].sort((a, b) => a - b);
      merged.set(snake, target);
    }
    process.stdout.write(style + ' ');
  }
  const lines = [...merged.keys()].sort().map((snake) => {
    const entry = merged.get(snake);
    return `  ${JSON.stringify(snake)}: {"name":${JSON.stringify(entry.name)},"regular":${JSON.stringify(entry.regular)},"filled":${JSON.stringify(entry.filled)},"color":${JSON.stringify(entry.color)}}`;
  });
  const json = `{
  "source": "${REPO}@${REF}",
  "sizes": ${JSON.stringify(CATALOG_SIZES)},
  "icons": {
${lines.join(',\n')}
  }
}
`;
  mkdirSync(dirname(outPath), { recursive: true });
  writeFileSync(outPath, json);
  console.log(`\nwrote ${outPath}: ${merged.size} icons`);
}

async function snapshotEmbedded(outPath) {
  const icons = {};
  for (const [name, displayName] of Object.entries(ICONS)) {
    icons[name] = {};
    for (const style of STYLES) {
      icons[name][style] = await fetchSvg(displayName, style);
    }
    process.stdout.write('.');
  }
  const out = { source: `${REPO}@${REF}`, size: SIZE, icons };
  mkdirSync(dirname(outPath), { recursive: true });
  writeFileSync(outPath, JSON.stringify(out, null, 2) + '\n');
  console.log(`\nwrote ${outPath}: ${Object.keys(icons).length} icons x ${STYLES.length} styles`);
}


// The bulk snapshot reads a local checkout of the upstream repository:
//
//   git clone --depth 1 --filter=blob:none --sparse https://github.com/microsoft/fluentui-system-icons <dir>
//   git -C <dir> sparse-checkout set assets
//
// Six thousand individual requests would be slow and rate limited, and the
// repository is far too large to vendor whole, so this mode takes the
// checkout as input and writes only what the library needs.
async function snapshotAll(repoDir, indexOut, blobOut) {
  const assets = join(repoDir, 'assets');
  const icons = new Map();
  const dirs = readdirSync(assets, { withFileTypes: true }).filter((entry) => entry.isDirectory());
  for (const dir of dirs) {
    const svgDir = join(assets, dir.name, 'SVG');
    for (const file of readdirSync(svgDir)) {
      const match = file.match(/^ic_fluent_(.+)_20_(regular|filled)\.svg$/);
      if (!match) continue;
      const entry = icons.get(match[1]) ?? { regular: null, filled: null };
      // Checkouts on Windows may carry CRLF; the committed blob must not depend
      // on the generating machine, so line endings are normalised here.
      entry[match[2]] = Buffer.from(readFileSync(join(svgDir, file), 'utf8').replaceAll('\r\n', '\n').trim(), 'utf8');
      icons.set(match[1], entry);
    }
  }

  const snakes = [...icons.keys()].sort();
  const chunks = [];
  const entries = [];
  let offset = 0;
  for (const snake of snakes) {
    const entry = icons.get(snake);
    const record = { snake, regular: [0, 0], filled: [0, 0] };
    for (const style of ['regular', 'filled']) {
      const bytes = entry[style];
      if (!bytes) continue;
      record[style] = [offset, bytes.length];
      chunks.push(bytes);
      offset += bytes.length;
    }
    entries.push(record);
  }

  mkdirSync(dirname(blobOut), { recursive: true });
  writeFileSync(blobOut, Buffer.concat(chunks));
  const index = { source: `${REPO}@${headOf(repoDir)}`, size: 20, icons: entries };
  writeFileSync(indexOut, JSON.stringify(index) + '\n');
  console.log(`wrote ${blobOut}: ${offset} bytes`);
  console.log(`wrote ${indexOut}: ${entries.length} icons`);
}

// The checkbox checkmarks are two files rather than a table: `useCheckbox`
// swaps the artwork with the box size, and the components crate includes both
// bytes directly. Writing them through this script keeps the only network
// access in the repository here, and keeps the filenames identical to upstream
// so the provenance is obvious.
async function snapshotCheckmarkMarks(outDir = CHECKMARK_MARKS_DIR) {
  mkdirSync(outDir, { recursive: true });
  for (const mark of CHECKMARK_MARKS) {
    const svg = await fetchSvg(mark.displayName, mark.style, mark.size);
    const file = `ic_fluent_${mark.displayName.toLowerCase()}_${mark.size}_${mark.style}.svg`;
    writeFileSync(join(outDir, file), svg + '\n');
    console.log(`wrote ${join(outDir, file)}`);
  }
}

function headOf(repoDir) {
  try {
    return execFileSync('git', ['-C', repoDir, 'rev-parse', 'HEAD'], { encoding: 'utf8' }).trim();
  } catch {
    return REF;
  }
}

const args = process.argv.slice(2);
if (args[0] === '--catalog') {
  await snapshotCatalog(args[1] ?? 'vendor/icon-catalog.json');
} else if (args[0] === '--all') {
  if (!args[1]) throw new Error('--all needs the path of an upstream checkout');
  await snapshotAll(args[1], 'vendor/icon-svg-20.json', 'crates/fluent-icons/data/icons-20.bin');
} else if (args[0] === '--checkmark-marks') {
  await snapshotCheckmarkMarks(args[1]);
} else {
  await snapshotEmbedded(args[0] ?? 'vendor/icons.json');
}