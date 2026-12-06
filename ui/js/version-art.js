// Version pictures from Mojang's update announcements, turned into pixel art
// by the launcher (see src-tauri/src/version_art.rs). Falls back to the
// generated artwork when switched off, offline or for versions before 1.13.

import { call } from './api.js';

const cache = new Map(); // group → { promise, value }
const queue = [];
let running = 0;
const MAX_PARALLEL = 3;

function pump() {
  while (running < MAX_PARALLEL && queue.length) {
    const job = queue.shift();
    running += 1;
    call('version_art', { group: job.group })
      .catch(() => null)
      .then((v) => { job.resolve(v || null); running -= 1; pump(); });
  }
}

function load(group) {
  let entry = cache.get(group);
  if (!entry) {
    entry = { value: undefined };
    entry.promise = new Promise((resolve) => { queue.push({ group, resolve }); pump(); })
      .then((v) => { entry.value = v; return v; });
    cache.set(group, entry);
  }
  return entry;
}

/** Official names of the big updates and game drops, shown on the posters. */
const UPDATE_NAMES = {
  '26.4': 'Deep Freeze',
  '26.3': 'Wilderness Bound',
  '26.2': 'Chaos Cubed',
  '26.1': 'Tiny Takeover',
  '1.21': 'Tricky Trials',
  '1.20': 'Trails & Tales',
  '1.19': 'The Wild Update',
  '1.18': 'Caves & Cliffs II',
  '1.17': 'Caves & Cliffs I',
  '1.16': 'Nether Update',
  '1.15': 'Buzzy Bees',
  '1.14': 'Village & Pillage',
  '1.13': 'Update Aquatic',
  '1.12': 'World of Color',
  '1.11': 'Exploration',
  '1.10': 'Frostburn Update',
  '1.9': 'Combat Update',
  '1.8': 'Bountiful Update',
  '1.7': 'Changed the World',
  '1.6': 'Horse Update',
  '1.5': 'Redstone Update',
  '1.4': 'Pretty Scary Update',
};

export function updateName(group) {
  return UPDATE_NAMES[group] || '';
}

/** Forget everything (after the setting changes). */
export function resetVersionArt() {
  cache.clear();
}

function img(src, cls) {
  const i = document.createElement('img');
  i.className = cls;
  i.alt = '';
  i.draggable = false;
  i.setAttribute('aria-hidden', 'true');
  i.src = src;
  return i;
}

/**
 * The picture for a version group: an <img> when it is already known,
 * otherwise `fallback` (generated art), replaced in place once it arrives.
 * `kind` is 'tile' (3:4) or 'banner' (7:3).
 */
export function versionArt(group, kind, cls, fallback, onArt) {
  const entry = load(group);
  if (entry.value) {
    onArt?.(entry.value);
    return img(entry.value[kind], cls);
  }
  if (entry.value === undefined) {
    entry.promise.then((v) => {
      if (!v || !fallback.isConnected) return;
      fallback.replaceWith(img(v[kind], cls));
      onArt?.(v);
    });
  }
  return fallback;
}
