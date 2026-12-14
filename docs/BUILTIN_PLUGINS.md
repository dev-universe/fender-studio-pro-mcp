# Built-in plugin validation

Validated on Fender Studio Pro **8.1.1 Build 113103, macOS arm64**. The native provider baseline covered **60 built-in classes**: **59 classes with a changed parameter or graph control and one bypass-only class**. It enumerated **8,668 indexed parameter records across 59 current providers**, with every reported index accounted for and no unresolved DSP parameter names. The existing Splitter graph adds 16 fixed controls at five branches.

The same server/native build passed 56 representative parameter roundtrips, Phase Meter slot bypass, six gain/mix roundtrips across the two External Effects, six additional External Effect control roundtrips, and 36 Splitter/5.1 Surround Panner cases. Every tested original was restored with readback. This establishes current-provider enumeration and the listed controls; it does not establish every GUI action, model, preset, nested device or physical signal path. See [sanitized evidence](evidence/2026-11-09-native-provider.json) and [validation details](VALIDATION.md).

## Reading the results

- **Native records** is the provider-reported count, verified against unique indices `0..count-1` across pages with a stable document, instance UID, class UID and source. Counts include meters, bypass/header fields and UI state. They are not writable-control counts.
- **Parameter pass** changes a finite value, reads it independently, restores the original and checks readback. Ordinary DSP restoration uses the documented numeric tolerance; the six External Effect gain/mix restores additionally matched the original finite, nonzero raw f64 value exactly.
- **Graph pass** covers one existing top-level Splitter. **Bypass pass** covers the native insert-slot switch. Neither establishes arbitrary graph construction or meter accuracy.
- Native controller descriptions report enabled/read-only/support flags. Opaque images/objects are described without exporting their contents or offering generic writes.

| Plugin | Kind | Native records | Verified control |
| --- | --- | ---: | --- |
| Splitter | Graph | 16 fixed | Count, mode, five gains/mutes, four crossovers |
| External Effect Mono | Effect | 24 | Input/output gain, mix, manual latency, phase, Unicode notes |
| External Effect Stereo | Effect | 24 | Input/output gain, mix, manual latency, phase, Unicode notes |
| Channel Strip | Effect | 19 | `autogain` |
| Mixtool | Effect | 72 | `gain` |
| Binaural Pan | Effect | 5 | `stereowidth` |
| Dual Pan | Effect | 8 | `linkedwidth` |
| Limiter | Effect | 13 | `ingain` |
| Expander | Effect | 14 | `attack` |
| Gate | Effect | 19 | `attack` |
| Tricomp | Effect | 17 | `ingain` |
| Multiband Dynamics | Effect | 71 | `attackband1` |
| RedlightDist | Effect | 10 | `drive` |
| Bitcrusher | Effect | 12 | `autoGain` |
| Phaser | Effect | 16 | `lfoWidth` |
| Flanger | Effect | 12 | `lfowidth` |
| Chorus | Effect | 14 | `hifreq` |
| X-Trem | Effect | 27 | `depth` |
| Autofilter | Effect | 44 | `cutoff` |
| Beat Delay | Effect | 14 | `mix` |
| Groove Delay | Effect | 55 | `cutoff1` |
| Surround Delay | Effect | 79 | `drive` |
| Analog Delay | Effect | 24 | `lfotime` |
| Room Reverb | Effect | 19 | `mix` |
| Mixverb | Effect | 9 | `mix` |
| Open AIR | Effect | 94 | `gain` |
| IR Maker | Effect | 5 | `irlen` |
| Spectrum Meter | Effect | 9 | `maxfreq` |
| Phase Meter | Effect | 2 | Insert-slot bypass |
| Level Meter | Effect | 7 | `togglesize` |
| Scope | Effect | 31 | `crossLevel` |
| Tone Generator | Effect | 10 | `freq` |
| Ampire | Effect | 94 | `cab.micmixA` |
| Pedalboard | Effect | 28 | `input.level`, [guarded slot exchanges](evidence/2026-11-25-pedalboard-guarded-exchange.md) |
| Mustang Native | Effect | 39 | `input.level` |
| Rumble Native | Effect | 39 | `input.level` |
| Studio Verb | Effect | 151 | `algoreverb.centerlevel` |
| Fat Channel | Effect | 56 | `comp.attack` |
| Pro EQ | Effect | 199 | `highcut.hcfreq` |
| Compressor | Effect | 154 | `studiocomp.attack` |
| Tuner | Effect | 13 | `calibration` |
| Voice FX | Effect | 5 | `voicefxopt.fxmodel` |
| Rotor | Effect | 29 | `drive` |
| De-Esser | Effect | 10 | `freq` |
| Vocoder | Effect | 117 | `carrierfreq` |
| VU Meter | Effect | 11 | `scale` |
| Vocal Tune | Effect | 26 | `a` |
| Multi Instrument | Instrument | 150 | `bool-1` |
| Mai Tai | Instrument | 283 | `adsr2.attack` |
| SampleOne | Instrument | 235 | `adsrMain.attack` |
| Impact | Instrument | 4262 | `midi-cc.bendRange` |
| Presence | Instrument | 241 | `adsr2.attack` |
| CV Instrument | Instrument | 110 | `cvGate.time` |
| Mojito | Instrument | 37 | `ampEnvAttack` |
| Input Filter | Note FX | 388 | `hiKey` |
| Arpeggiator | Note FX | 108 | `gateTime` |
| Chorder | Note FX | 908 | `chorder.autofill` |
| Repeater | Note FX | 141 | `timeFreq` |
| Console Shaper | Mix FX | 8 | `drive` |
| Surround Panner | Panner | 47 | 15 controls, 5.1 fixture |

## Current workflow verification

The indexed counts above describe the original representative run. The
subsequent evidence below records the verified workflow and the remaining
tests on Studio Pro 8.1.1 build 113103. Each row has its own success criteria
for state readback, saved state, events or a signal measurement.

| Workflow | Actual verification | Open verification |
| --- | --- | --- |
| Pedalboard | Guarded exchanges for empty positions, identical models and nonadjacent positions. The exchange check uses all eight payload fingerprints. Adjacent, empty and identical-model restart evidence is recorded separately. [Exchanges](evidence/2026-11-25-pedalboard-guarded-exchange.md) · [Adjacent](evidence/2026-11-24-pedalboard-swap-persistence.json) · [Empty](evidence/2026-11-25-pedalboard-empty-slot-persistence.md) · [Identical](evidence/2026-11-25-pedalboard-same-model-persistence.md) | Each additional persistence shape needs its own archived observation. |
| Nested Inserts | Supported Splitter insertion, removal, and an exact branch move have independent native routing and restart checks. Empty inner Splitter removal was also verified with one Undo. [Add](evidence/2026-11-24-insert-splitter-add-persistence.json) · [Remove](evidence/2026-11-24-insert-splitter-remove-persistence.json) · [Move](evidence/2026-11-26-splitter-first-lane-persistence.md) · [Empty removal](evidence/2026-11-26-empty-nested-splitter-public.md) | General connection and deletion require independently verified endpoints, ownership and transaction scope. |
| Multi Instrument | One stock Mai Tai can be added to the tested one-child graph. The test verified live graph and child state, followed by Undo. A separate trial verifies the saved child graph. [Add and Undo](evidence/2026-11-26-multi-add-mai-tai-live.md) · [Saved graph](evidence/2026-11-25-multi-saved-graph-persistence.md) | Other child types and graph shapes require separate qualification. |
| Scope | Actual trigger and held display observations. The typed settings and the renderer's waveform hold have separate records. [Trigger states](evidence/2026-11-25-scope-trigger-state.md) · [Display and state](evidence/2026-11-26-scope-capture-display.md) | Direct producer timing, coherent waveform readback and hidden waveform restore. |
| Ampire | Independent readbacks for documented stomp aliases, amplifier bypass and linked microphone state. [Stomp aliases](evidence/2026-11-25-ampire-filled-stomp-aliases.md) · [Bypass](evidence/2026-11-25-ampire-dsp-bypass.md) · [Linked microphones](evidence/2026-11-25-ampire-linked-mic-restore.md) | Global Volume and Pitch still require a verified control owner and processing result. [Volume and Pitch observations](evidence/2026-11-25-ampire-volume-pitch.md) |
| Mustang Native and Rumble Native | Current provider, tested saved-state and factory recall paths. The installed model selector was investigated in each case. [Mustang selector](evidence/2026-11-25-mustang-model-selector.md) · [Rumble recall](evidence/2026-11-25-rumble-factory-recall.md) | Populated live model choice domains, selection and per-model restoration. |
| CV Instrument | A factory preset applied 97 settings to an instance with unassigned outputs. Independent reads verified the settings and seven unchanged unassigned outputs. [Preset application](evidence/2026-11-20-cv-settings-apply-r106.json) | Preservation of assigned routes and physical CV output behavior. |
| External Effect and hardware MIDI | External Effect Stereo Send state, the native port-list observation in the hardware guide, and bounded OS MIDI observation. [Stereo Send](evidence/2026-11-20-external-stereo-send-observation.json) · [Audio and MIDI hardware](HARDWARE.md) | Positive physical Mono/Stereo send-return and latency measurement, CV output, and physical key press, release and disconnect. |
| Serum 2 and Serum 2 FX | Official 2.1.5 VST3 loading and processor-only preset application with independent DSP reads of all 2,623 rows per target. Internal stereo checks qualify one editor audition and one FX tone cycle in the vendor demo. [Load and edit](evidence/2026-11-25-serum2-studio-pro.md) · [Direct application](evidence/2026-11-25-serum2-mcp-vst3-preset.md) · [Editor audition](evidence/2026-11-26-serum2-instrument-audition.md) · [FX tone](evidence/2026-11-26-serum2-fx-signal.md) | Editable vendor preset save and reload, physical input and output. |
| FabFilter | Representative factory presets and guarded application for 23 listed VST3 products. [Supported versions and formats](PLUGIN_WORKFLOWS.md#fabfilter-preset-library) | One legacy parameter returns to zero in seven products on the tested muted empty tracks. With the tested stereo signal, Pro-G reported a nonzero value and the other six returned zero. One Save and cold reopen returned Pro-G to zero. [Stopped](evidence/2026-11-24-fabfilter-legacy-readback.json) · [Playing](evidence/2026-12-14-fabfilter-legacy-playback.md) · [Active signal and reopen](evidence/2026-12-14-fabfilter-active-signal-feedback.md) |

## Native access

`plugin_parameters` without `names` returns one native page when the optional extension is installed. Follow `next_offset` until it is null. Carry the receipt document token as `expected_document`, the first page's `instance.object_uid` as `expected_instance`, and the returned source on later requests. Verify index coverage and an unchanged count/class UID. `page_complete` describes one page; `complete` is true only when a single page covers the whole current provider. `value_read_complete` separately identifies unresolved scripting values.

`source:"dsp"` enumerates the exact Device provider. `source:"controller"` reads the currently exposed native controller. DSP devices can report zero controller entries while still resolving a known parameter name dynamically; use DSP enumeration for their full list. Named controller reads expose native types, formatter/support flags and read-only state. Native raw values can use scales such as 0..10000; consult descriptors or use normalized/display-text writes.

The native extension is pinned to the tested arm64 app and CCL 5.1.2 image identities. A different native ABI is refused. Without it, the ordinary bridge remains available and installed-metadata candidate discovery remains explicitly partial. The older [candidate-based evidence](evidence/2026-11-09.json) and [spatial follow-up](evidence/2026-11-09-native-controls.json) remain historical records.

## External Effect

Open the expected editor with `plugin_editor_open` before querying its controller. The resolver matches the actual Device identity, window, slot and controller; matching a window title alone is insufficient. Mono and Stereo each exposed all 24 controller records.

Both modes passed actual MCP change/readback/restore for `inputGain`, `outputGain`, `wetdry`, integer `latencyOffset`, toggle `phase` and Unicode `deviceNotes`. The generic controller path supports the descriptor's enabled numeric/string operations; that does not certify the audio meaning of every UI field.

`plugin_parameter_choices` reads labels for integer-indexed native lists without changing their selection. The tested `sendPort` and `receivePort` lists each contained **zero configured ports**. Empty-list reads passed; positive hardware-port selection, automatic latency/ping and audible roundtrip flow remain unverified. Disabled controls remain non-writable. Floating-scale DSP list facades are rejected by this index-list query; their ordinary raw/normalized/display-text parameter path remains available.

## Graph, spatial and musical scope

The original Splitter runner verified 21 controls on an existing top-level graph: branch counts 2..5, modes 0..2, five gains, five mutes and four crossovers. Later trials used current graph and instance IDs to add a Splitter on one bound link, move a slot into the first empty lane, and remove the exact third Splitter with two empty lanes. The workflow table identifies the separately verified saved shapes. [Saved insertion](evidence/2026-11-24-insert-splitter-add-persistence.json) · [First-lane slot move](evidence/2026-11-26-splitter-nested-first-lane.md) · [Empty-nested removal](evidence/2026-11-26-empty-nested-splitter-public.md)

Surround Panner uses `kind:"panner"`, `slot:0` and the expected plugin identity. Its current 5.1 provider reported 47 indexed records. Fifteen controls passed change/readback/restore: `editMode`, `azimuth`, `altitude`, `spread`, `size`, `balanceAzimuth`, `balanceAmount`, `lfeLevel`, `centerLevel`, `disableCenter`, `muteLfe`, `sendLfe`, `snap`, `sizeLock`, `soloLfe`. Other speaker formats and audible spatial behavior require separate checks. The standard Simple panner is a separate path through `panner_get`/`panner_set`.

The nested insert tools cover the specific two-branch Splitter shapes exercised on Studio Pro 8.1.1. `insert_splitter_add` inserts a Splitter and merger, `insert_slot_move` reconnects an existing effect after a slot or into an empty branch, and `insert_splitter_remove` removes an eligible inner Splitter and retains its two effects in series. The trials compared exact graph links and identities and all 144 Mixtool values after one host Undo. The matching Routing tab is required to move and add. The tested removal also worked with the editor closed. [Move](evidence/2026-11-20-insert-slot-move.json) · [Empty branch](evidence/2026-11-20-insert-slot-empty-branch.json) · [Add](evidence/2026-11-20-insert-splitter-add.json) · [Remove](evidence/2026-11-20-insert-splitter-remove.json)

Current graph reads use a routing capture bound to the document and channel. The caller can also pin the insert folder. Saved graph reads describe the last save. In the tested fixtures, ordered links and effect values survived closing and reopening the song. Old document and graph bindings were refused after reopen. Supported topology is limited to the documented shapes. [Save and reopen](evidence/2026-11-20-insert-routing-reopen.json) · [Current routing](evidence/2026-11-20-live-insert-routing.json) · [Saved routing](evidence/2026-11-20-saved-insert-routing.json)

Instrument and Note FX targets require their unique selected Music track. The acceptance runner uses only existing empty validation tracks and explicitly prepares their MIDI mute/arm/monitor state; selection can auto-arm and enable monitoring. Those scratch changes were discarded on normal quit. The scoped instrument and Note FX tests below extend those parameter roundtrips. Enumerate again after a selection or model change.

## Additional verified behavior on 8.1.1

| Built-in | Verified behavior | Remaining boundary |
| --- | --- | --- |
| Ampire | The exact FAT capsule and 89 stable rows survived Save and reopen. One Link-off operation then matched the three factory microphone values. [FAT Save and reopen](evidence/2026-11-26-ampire-fat-reopened-basis.md) | The test covers the observed FAT state. |
| Rumble Native | Numbered factory recall changed the observed processor models. The retained model IDs and stable rows were checked after a cold reopen. An isolated return-to-preset signal trial measured the output level. [Saved state](evidence/2026-11-26-rumble-reopened-models.md) · [Signal trial](evidence/2026-11-26-rumble-residual-signal.md) | The populated-preset tests found no selectable named model controls in the queried providers. [Controller coverage](evidence/2026-11-26-rumble-populated-control-domain.md) |
| Scope | The editor showed a triggered trace and a later replacement on retrigger. Configured trigger settings have their own independent reads. [Visible trigger](evidence/2026-11-15-scope-primary-functional-effect-native55.json) · [Trigger state](evidence/2026-11-25-scope-trigger-state.md) | Direct acquisition timing and a coherent sample-buffer reader remain unverified. [Display capture boundary](evidence/2026-11-26-scope-capture-display.md) |
| SampleOne | A per-sample start-frame edit changed the selected sample and its component state. The edited region was read after Save and reopen. [Region recovery](evidence/2026-11-25-sampleone-region.md) · [Saved region](evidence/2026-11-25-sampleone-saved-region.md) | The generated WAV was still at its original path during reopening. |
| Impact | The saved pad's sample and scoped settings returned in a new Studio Pro process. The other pad's expected value and binding were checked separately. [Pad Save and reopen](evidence/2026-11-25-impact-sample-reopen.md) | The verified settings apply to the specific pads and source in the fixture. |
| Multi Instrument | Scoped native DSP reads bind the parent, child slot and child instance. Wrong identities and a stale document were refused. [Child DSP readback](evidence/2026-11-25-multi-child-dsp.md) | These reads cover the observed child slots and providers. |
| Input Filter | All 128 monitored GUI key lanes were checked with separate press and release evidence. [Pitch range and release](evidence/2026-11-25-input-filter-full-note-range.md) | This uses the owned virtual MIDI fixture. |
| CV Instrument | Settings were applied to the exact logical output in the unassigned-port fixture. [CV preset settings](evidence/2026-11-20-cv-preset-settings-r97.json) | Physical voltage output and assigned hardware port retention require the device. |

Writes require an expected plugin class or instance name and a current document token. Carry `expected_instance` for native instance consistency. This binds the resolved device within that document; it does not freeze every mutable pad/model/focus context.

Raw receipts, values, user audio, session identifiers and proprietary resources remain under ignored `.local` paths. Only names, counts, tested fields, artifact digests and outcomes are published. [The acceptance script](../scripts/verify_native_parameters.py) reproduces the checks with existing named scratch fixtures.
