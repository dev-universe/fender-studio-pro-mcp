# Slot removal, positioned folder moves and more saved-song fields

Studio Pro 8.1.1 build 113103, macOS arm64, without the native add-on. Each run used one MCP owner, stopped transport and a fresh copy of a disposable Song at 120 BPM with 24 audio tracks, one instrument track, one edit group, two FX returns, a pre-fader send and a sidechain send.

## Track edits

`removeInsert`, `removeSend` and `moveToFolder` were sent one at a time as `trackTask` operations. Tracks, channel outputs, inserts and sends were read live before and after each one.

| Edit | Live change | One Undo |
| --- | --- | --- |
| `removeInsert`, Pro EQ in slot 0 of a channel in the nine-track edit group | That slot only. No other group member changed | Restored |
| `removeSend`, the first of two sends to FX returns | That send only. The other moved to index 0 with its level and mute | Restored |
| `removeSend`, a sidechain send to a Compressor | That send only | Restored |
| `moveToFolder`, a top-level track to index 2 of a folder with nine tracks | The track became the folder's third, and its output changed from Main to the folder's bus | Restored |

The same four edits were then repeated without Undo and saved. The saved file had the track in the folder at the same position, and it lacked exactly the removed insert and the two removed sends. Every other channel's inserts and sends matched the starting file.

Seven requests were refused, with all four reads and the availability of Revert unchanged afterwards: a wrong plug-in name, an empty slot, a wrong send destination, a wrong sidechain plug-in, an index past the folder's end, a folder moved into itself, and a target that is not a folder. As with other `trackTask` items, a refusal has the outcome `outcome_unknown`, with the reason in `results[].error`.

Studio Pro applies a removal after the task returns. Read `inserts` or `sends` to confirm it.

These runs used a build whose removal results also listed the channel's slots. That list was read too early and still included the removed slot, so it was dropped afterwards. The offline tests cover the final result. The removal calls themselves did not change.

## Saved-song fields

- **Event start unit.** One event is saved with `start="4"`, `length="8"` and the event's own `timeFormat="0"`, in a track whose format is beats. Studio Pro shows it from 2 to 10 seconds, so the start is in beats and the length in seconds. `start_time_unit` now reports `quarter_note_beats` beside the existing `time_unit` of `seconds`.
- **Media.** All 26 events with a clip ID matched an entry in `media`. The 24 audio clips had their sample rate and bit depth, and the instrument clip had neither.
- **Edit groups.** The nine group members and no other tracks listed the group's ID. Its linked properties read `EDIT`, `volu`, `pano`, `mute`, `reco`, `insr`, `send` and `selc`. Studio Pro separates the IDs of a track in two groups with a semicolon, and the reader returns both.
- **Sends.** Index and level matched the live `sends` read for all four sends, and `bypass` matched its `muted`. The saved file adds the pre-fader switch, the destination's ID and its input. A sidechain's destination is the keyed plug-in instance, with the input `AudioInput01`.
- **Tempo mode.** Tracks set in Studio Pro to Don't Follow and Follow read `0` and `1`. The others, left at the default Timestretch, read `2`.
- **Mute.** A track muted on its own read `mute: true`. A muted folder read `mute: true`, with the channel IDs in its saved `muteID` list as `mute_ids`.

## Limits

- In earlier runs on the same build, a track or folder moved into a folder that already held tracks could return in a different position after reopening. Studio Pro lists a folder's tracks in stored order, and tracks stored before the folder stayed ahead. Order held when every track was moved into a newly created folder.
- In one earlier run, unmuting a folder after reopening also unmuted a channel that had been muted on its own. Do not treat `mute_ids` as a complete list of such channels.
- Songs saved by earlier Studio One versions were not checked.

## Maintainer verification after the destination fix

The final EditTask checks the full destination displayed by the same Send
slot it will remove. In Studio Pro 8.1.1 build 113103 with a Korean interface,
the revised code refused a different channel with the same Scope name and a
bare Scope name. Both requests left the source's Send untouched. The exact
localized destination removed that Send. One Undo restored its destination,
position, level and mute state. The test took 18 requests in 2.341 seconds.

A second scratch session removed a newly created ordinary FX send in index 1
and left the original sidechain in index 0. In that sequence the host reported
zero Undo steps; the plain send remained removed in memory. Another scratch
session placed two tracks in a new folder and verified their order separately
from the move receipt in 13 requests and 2.067 seconds.

The scratch songs were never saved. The normal installation and profile
files were restored. A synthetic optional media pool over the existing 16 MiB
member limit left the original track readable and returned a warning. The
offline suite also covers malformed optional media, same-named send targets,
and a host refusal or unconfirmed position during a folder move.
