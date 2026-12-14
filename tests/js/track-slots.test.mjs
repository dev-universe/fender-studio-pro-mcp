import test from 'node:test';
import assert from 'node:assert/strict';
import { editTaskHarness } from './host.mjs';

function slotFolder(prefix, labels) {
  const slots = new Map();
  labels.forEach((name, i) => {
    const key = `${prefix}0${i + 1}`;
    const remove = { value: 0, setValue(value) { if (value === 1) slots.delete(key); } };
    slots.set(key, { find: (child) => child === 'Device' ? { name } : null, findParameter: (param) => param === 'remove' ? remove : null });
  });
  return { slots, find: (name) => slots.get(name) || null };
}

function mixerContext() {
  const channels = [
    { label: 'Kik In', inserts: ['Pro EQ'], sends: ['Compressor', 'Room Reverb'] },
    { label: 'Kik In 2', inserts: ['Pro EQ', 'Compressor'], sends: ['Compressor'] },
  ].map(({ label, inserts, sends }) => {
    const folders = { Inserts: slotFolder('FX', inserts), Sends: slotFolder('Send', sends) };
    return { label, mediaType: 'Audio', folders, find: (key) => folders[key] || null };
  });
  const mixer = { getChannelList: () => ({ numChannels: channels.length, getChannel: (i) => channels[i] }) };
  const context = { functions: { root: { environment: { find: (key) => key === 'MixerConsole' ? mixer : null } } } };
  const labels = (name, kind) => [...channels.find(c => c.label === name).folders[kind].slots.values()];
  return { context, labels };
}

function trackContext() {
  const tracks = [];
  const add = (name, folder, parent) => {
    const track = { name, parentFolderID: parent ? parent.id : '' };
    if (folder) Object.assign(track, { id: `id-${name}`, isFolder: true, children: [], getTrackIndex: (t) => track.children.indexOf(t) });
    if (parent) parent.children.push(track);
    tracks.push(track);
    return track;
  };
  const newMix = add('New Mix', true);
  const drums = add('Drums', true, newMix);
  const bass = add('Bass', true, newMix);
  const kick = add('Kick In', false, drums);
  const loose = add('Loose', false);
  const keys = add('Keys', true);
  const moves = [];
  const functions = {
    executeImmediately: false,
    root: {
      createIterator: () => { let i = 0; return { done: () => i >= tracks.length, next: () => tracks[i++] }; },
      findFolderTrack: (id) => tracks.find(t => t.id === id) || null,
    },
    moveToFolder(folder, track, index) {
      moves.push({ folder: folder.name, track: track.name, index, immediate: this.executeImmediately });
      const from = tracks.find(t => t.id === track.parentFolderID);
      if (from) from.children.splice(from.children.indexOf(track), 1);
      folder.children.splice(index, 0, track);
      track.parentFolderID = folder.id;
    },
  };
  return { context: { functions }, moves, newMix, drums, bass, kick, loose, keys };
}

test('removeInsert deletes only the named slot when its plug-in matches', () => {
  const { context, labels } = mixerContext();
  const task = editTaskHarness();
  const result = task.run([{ op: 'removeInsert', channel: 'Kik In 2', slot: 1, plugin: 'Compressor' }], context).results[0];
  assert.deepEqual(result, { op: 'removeInsert', channel: 'Kik In 2', removed: 'Compressor', remaining: ['Pro EQ'], slot: 1 });
  assert.equal(labels('Kik In 2', 'Inserts').length, 1);
  assert.equal(labels('Kik In', 'Inserts').length, 1);
});

test('removeInsert refuses a mismatch or an inexact request and changes nothing', () => {
  for (const op of [
    { op: 'removeInsert', channel: 'Kik In 2', slot: 0, plugin: 'Compressor' },
    { op: 'removeInsert', channel: 'Kik In 2', slot: 2, plugin: 'Compressor' },
    { op: 'removeInsert', channel: 'Kik In 3', slot: 0, plugin: 'Pro EQ' },
    { op: 'removeInsert', channel: 'Kik In 2', slot: 0.5, plugin: 'Pro EQ' },
    { op: 'removeInsert', channel: 'Kik In 2', slot: 0, plugin: 'Pro EQ', classId: '{X}' },
    { op: 'removeInsert', channel: 'Kik In 2', plugin: 'Pro EQ' },
  ]) {
    const { context, labels } = mixerContext();
    const result = editTaskHarness().run([op], context).results[0];
    assert.equal(typeof result.error, 'string', JSON.stringify(op));
    assert.equal(labels('Kik In 2', 'Inserts').length, 2);
  }
});

test('removal without a slot remove parameter is refused', () => {
  const { context, labels } = mixerContext();
  for (const slot of labels('Kik In 2', 'Inserts')) slot.findParameter = () => null;
  const result = editTaskHarness().run([{ op: 'removeInsert', channel: 'Kik In 2', slot: 0, plugin: 'Pro EQ' }], context).results[0];
  assert.match(result.error, /not available/);
  assert.equal(labels('Kik In 2', 'Inserts').length, 2);
});

test('removeSend deletes a send whose destination matches, a sidechain by its keyed plug-in', () => {
  const { context, labels } = mixerContext();
  const sidechain = 'SC - Bass DI 2 · Inserts · Compressor';
  for (const op of [
    { op: 'removeSend', channel: 'Kik In', index: 1, to: sidechain },
    { op: 'removeSend', channel: 'Kik In', index: 0, to: 'Room Reverb' },
    { op: 'removeSend', channel: 'Kik In', index: 0, to: 'SC - Compressor' },
  ]) {
    assert.match(editTaskHarness().run([op], context).results[0].error, /does not match/, JSON.stringify(op));
  }
  assert.equal(labels('Kik In', 'Sends').length, 2);
  const result = editTaskHarness().run([{ op: 'removeSend', channel: 'Kik In', index: 0, to: sidechain }], context).results[0];
  assert.deepEqual(result, { op: 'removeSend', channel: 'Kik In', removed: 'Compressor', remaining: ['Room Reverb'], index: 0 });
  const reverb = editTaskHarness().run([{ op: 'removeSend', channel: 'Kik In', index: 0, to: 'Room Reverb' }], context).results[0];
  assert.deepEqual(reverb.remaining, []);
  assert.equal(labels('Kik In 2', 'Sends').length, 1);
});

test('moveToFolder places a folder at a position inside another folder', () => {
  const h = trackContext();
  const result = editTaskHarness().run([{ op: 'moveToFolder', track: 'Keys', folder: 'New Mix', index: 1 }], h.context).results[0];
  assert.deepEqual(result, { op: 'moveToFolder', track: 'Keys', folder: 'New Mix', index: 1, order: ['Drums', 'Keys', 'Bass'] });
  assert.deepEqual(h.moves, [{ folder: 'New Mix', track: 'Keys', index: 1, immediate: true }]);
  assert.equal(h.context.functions.executeImmediately, false);
});

test('moveToFolder refuses a folder into itself, a non-folder, a position past the end or an inexact request', () => {
  for (const op of [
    { op: 'moveToFolder', track: 'New Mix', folder: 'Drums', index: 0 },
    { op: 'moveToFolder', track: 'Drums', folder: 'Drums', index: 0 },
    { op: 'moveToFolder', track: 'Keys', folder: 'Loose', index: 0 },
    { op: 'moveToFolder', track: 'Keys', folder: 'New Mix', index: 3 },
    { op: 'moveToFolder', track: 'Bass', folder: 'New Mix', index: 2 },
    { op: 'moveToFolder', track: 'Keys', folder: 'New Mix', index: -1 },
    { op: 'moveToFolder', track: 'Keys', folder: 'Nowhere', index: 0 },
    { op: 'moveToFolder', track: 'Keys', folder: 'New Mix', index: 0, before: 'Drums' },
  ]) {
    const h = trackContext();
    const result = editTaskHarness().run([op], h.context).results[0];
    assert.equal(typeof result.error, 'string', JSON.stringify(op));
    assert.deepEqual(h.moves, []);
  }
});
