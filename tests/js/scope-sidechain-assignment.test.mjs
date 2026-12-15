import assert from 'node:assert/strict';
import test from 'node:test';
import vm from 'node:vm';
import { asset } from './host.mjs';

const expected = '12345678-1234-1234-1234-123456789ABC';
const request = { operation: 'scope_sidechain_assignment_get', expected_instance: expected };
const sendId = '34567812-3456-2345-1234-123456789ABD';
const remove = { ...request, operation: 'scope_sidechain_assignment_remove', expected_send: sendId };
const create = { ...request, operation: 'scope_sidechain_assignment_create' };
const held = { ...request, operation: 'scope_held_capture_get' };
const instance = { object_uid: expected, class_uid: '36322412-AD90-4EE0-B63C-37929566B081', native_class: 'AudioEffect' };

function harness() {
  const calls = [];
  const active = { open: true, document: 'scratch:1', session: 'scratch' };
  let playerStopped = true;
  let capability = 'authored_scope_assignment_v1';
  let removalCapability = 'recorded_scope_send_remove_v1';
  let removalReply;
  let creationCapability = 'recorded_scope_send_create_v1';
  let heldCapability = 'held_800_v1';
  let heldPageCapability;
  let heldPageReply;
  let heldLength = 800;
  let createdSend = sendId;
  let onRequest = () => {};
  let replyInstance = instance;
  const service = {
    capabilities: () => JSON.stringify({ ok: true, api: 'fender-mcp-native-v1',
      scope_sidechain_assignment_api: capability,
      scope_sidechain_assignment_remove_api: removalCapability,
      scope_sidechain_assignment_create_api: creationCapability,
      scope_held_capture_api: heldCapability,
      scope_held_capture_page_api: heldPageCapability }),
    request(...args) {
      onRequest();
      calls.push(args);
      const { operation, page } = JSON.parse(args[1]);
      if (operation === held.operation && page && heldPageReply)
        return JSON.stringify({ ok: true, outcome: 'observed', instance: replyInstance, source: 'held_scope_dsp',
          ...heldPageReply });
      if (operation === held.operation)
        return JSON.stringify({ ok: true, outcome: 'observed', instance: replyInstance, source: 'held_scope_dsp',
          window_samples: 800, lanes: { a: Array(heldLength).fill(0.25), b: Array(800).fill(0), c: Array(800).fill(0) } });
      if (operation === create.operation)
        return JSON.stringify({ ok: true, operation, outcome: 'applied_unverified',
          recorded: true, created_send: createdSend, instance: replyInstance });
      if (operation === remove.operation) {
        return JSON.stringify(removalReply ?? { ok: true, operation: remove.operation,
          outcome: 'applied_unverified', recorded: true, removed_send: sendId, instance: replyInstance });
      }
      return JSON.stringify({ ok: true, operation: request.operation, outcome: 'observed',
        scope: 'authored_native_assignment', state: 'assigned_to_exact_scope', instance: replyInstance });
    },
  };
  const context = vm.createContext({ Host: { Objects: { getObjectByName: () => service } } });
  vm.runInContext(asset('bridge/NativePluginControls.js'), context);
  const Controls = vm.runInContext('NativePluginControls', context);
  const controls = new Controls({ bridge: {
    requestContext: active, context: () => ({ ...active }), insertGraphTransportStopped: () => playerStopped,
  } });
  return { controls, calls,
    setRemovalCapability: next => { removalCapability = next; }, setRemovalReply: next => { removalReply = next; },
    setCreationCapability: next => { creationCapability = next; }, setCreatedSend: next => { createdSend = next; },
    setHeldCapability: next => { heldCapability = next; }, setHeldLength: next => { heldLength = next; },
    setHeldPageCapability: next => { heldPageCapability = next; }, setHeldPageReply: next => { heldPageReply = next; },
    setCapability: next => { capability = next; },
    setInstance: next => { replyInstance = next; }, startPlayback: () => { playerStopped = false; },
    changeDocumentOnRequest: () => { onRequest = () => { controls.component.bridge.context = () => ({
      ...active, document: 'scratch:2',
    }); }; } };
}

test('Scope held capture needs stopped transport and its advertised native capability', () => {
  const h = harness();
  const device = {};
  h.setHeldCapability(undefined);
  assert.equal(h.controls.request(device, held).ok, false);
  h.setHeldCapability('held_800_v1');
  h.startPlayback();
  assert.equal(h.controls.request(device, held).ok, false);
  assert.deepEqual(h.calls, []);
});

test('Scope held capture binds the reply to the exact instance and three full lanes', () => {
  const h = harness();
  const device = {};
  assert.equal(h.controls.request(device, held).lanes.a.length, 800);
  assert.deepEqual(h.calls, [[device, JSON.stringify(held)]]);
  h.setHeldLength(799);
  assert.equal(h.controls.request(device, held).ok, false);
  h.setHeldLength(800);
  h.changeDocumentOnRequest();
  assert.equal(h.controls.request(device, held).ok, false);
});

test('Scope pages require a matching extension and bind continuation to capture content', () => {
  const h = harness(), device = {};
  const expectedHash = 'a'.repeat(64);
  const page = { offset: 78000, expected_capture_sha256: expectedHash };
  const reply = { window_samples: 80000,
    page: { offset: 78000, sample_count: 2000, next_offset: null, capture_sha256: expectedHash },
    lanes: Object.fromEntries(['a', 'b', 'c'].map(lane => [lane, Array(2000).fill(0.25)])) };
  h.setHeldPageReply(reply);
  assert.equal(h.controls.request(device, { ...held, page }).ok, false);
  h.setHeldPageCapability('held_pages_v1');
  assert.equal(h.controls.request(device, { ...held, page: { offset: 78000 } }).ok, false);
  assert.deepEqual(h.calls, []);
  assert.equal(h.controls.request(device, { ...held, page }).page.capture_sha256, expectedHash);
  h.setHeldPageReply({ ...reply, page: { ...reply.page, capture_sha256: 'b'.repeat(64) } });
  assert.equal(h.controls.request(device, { ...held, page }).ok, false);
  h.setHeldPageReply({ ...reply, page: { ...reply.page, next_offset: 80000 } });
  assert.equal(h.controls.request(device, { ...held, page }).ok, false);
});

test('Scope assignment sends the exact source as the only auxiliary native object', () => {
  const h = harness();
  const device = {};
  const source = {};
  assert.equal(h.controls.request(device, request, source).state, 'assigned_to_exact_scope');
  assert.deepEqual(h.calls, [[device, JSON.stringify(request), source]]);
});

test('Scope assignment refuses a missing source or unavailable operation without dispatch', () => {
  const h = harness();
  assert.equal(h.controls.request({}, request).outcome, 'not_applied');
  h.setCapability(undefined);
  assert.equal(h.controls.request({}, request, {}).outcome, 'not_applied');
  h.setCapability('authored_scope_assignment_v1');
  h.startPlayback();
  assert.equal(h.controls.request({}, request, {}).outcome, 'not_applied');
  assert.equal(h.calls.length, 0);
});

test('Scope assignment suppresses results from a different instance or document', () => {
  const h = harness();
  h.setInstance({ ...instance, object_uid: '12345678-1234-1234-1234-123456789ACC' });
  assert.equal(h.controls.request({}, request, {}).outcome, 'not_applied');
  h.setInstance(instance);
  h.changeDocumentOnRequest();
  assert.equal(h.controls.request({}, request, {}).outcome, 'not_applied');
  assert.equal(h.calls.length, 2);
});

test('Scope removal needs its own capability and a canonical Send identity', () => {
  const h = harness();
  const target = {};
  const source = {};
  h.setRemovalCapability(undefined);
  assert.equal(h.controls.request(target, remove, source).outcome, 'not_applied');
  h.setRemovalCapability('recorded_scope_send_remove_v1');
  assert.equal(h.controls.request(target, { ...remove, expected_send: sendId.toLowerCase() }, source).outcome, 'not_applied');
  assert.equal(h.calls.length, 0);
  const result = h.controls.request(target, remove, source);
  assert.equal(result.outcome, 'applied_unverified');
  assert.equal(result.removed_send, sendId);
  assert.deepEqual(h.calls, [[target, JSON.stringify(remove), source]]);
});

test('Scope removal preserves firm refusal and treats a lost lease as unknown', () => {
  const h = harness();
  h.setRemovalReply({ ok: false, outcome: 'not_applied', error: { code: 'wrong_send', message: 'wrong Send' } });
  assert.equal(h.controls.request({}, remove, {}).outcome, 'not_applied');
  h.setRemovalReply(undefined);
  h.changeDocumentOnRequest();
  assert.equal(h.controls.request({}, remove, {}).outcome, 'unknown');
  assert.equal(h.calls.length, 2);
});

test('Scope creation requires its native capability and a recorded exact Send receipt', () => {
  const h = harness();
  const target = {}, source = {};
  h.setCreationCapability(undefined);
  assert.equal(h.controls.request(target, create, source).outcome, 'not_applied');
  assert.equal(h.calls.length, 0);
  h.setCreationCapability('recorded_scope_send_create_v1');
  assert.equal(h.controls.request(target, create, source).created_send, sendId);
  assert.deepEqual(h.calls, [[target, JSON.stringify(create), source]]);
  h.setCreatedSend('unverified');
  assert.equal(h.controls.request(target, create, source).outcome, 'unknown');
});
