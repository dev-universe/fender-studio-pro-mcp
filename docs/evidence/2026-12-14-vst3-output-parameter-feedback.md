# Studio Pro VST3 processor output parameter feedback

R601 used an owned diagnostic VST3 instrument and effect in Studio Pro 8.1.1
build 113103 on macOS arm64. Main had no output and was at zero. The track
was unarmed and unmonitored. The diagnostic effect exposed one parameter using
the same VST3 ID, `0x40000004`, as the FabFilter readback comparison.
The effect reported the result of `addPoint` and its edit controller counted
the values actually received by `setParamNormalized`. No parameter setter
was called by MCP during this trial.

| Playback window | Processor output | Controller received | Independent DSP read |
| --- | ---: | ---: | ---: |
| 120 BPM control | No point | No change | 0 |
| 90 BPM | 0.625, accepted | 0.625 | 0.625 |
| 147 BPM | -0.44444441795349121, accepted | 0 | 0 |

All 102 process calls in the positive window and all 100 in the negative
window received a non-null output queue. Each emitted a single accepted
point. The exact FX controller recorded one positive callback and one zero
callback, with no negative callback. The separate instrument's controller
received none. Studio Pro therefore relayed the positive value and the
controller received zero for the negative-point window. The exact downstream
conversion step inside the host was not observed.

Static inspection of the same arm64 `vstservice` build identified the
adapter's output `IParameterChanges` at `ProcessData + 0x30`. The wrapper
sets the queue's backing host sink before calling `IAudioProcessor::process`.
The relocated `addParameterData` and `addPoint` slots reach the host sink's
parameter-index lookup and point creation path. The point adapter packages
the sample offset and value before submitting the point to that sink.

The negative diagnostic value matches the prior
[isolated signed Pro-G result](2026-11-26-fabfilter-prog-processor-feedback.md).
This trial measured delivery for an owned probe. The corresponding
[actual FabFilter playback results](2026-12-14-fabfilter-legacy-playback.md)
show the observable values for each vendor instance. Their individual
processor-output callbacks were outside this trial.

The host and MCP owner closed normally. The trial made 35 requests in
35.432 seconds. The test song and all 18 managed files matched their initial
digests, ten profile files were restored, and the diagnostic bundle was
removed from the scan path. The first attempt stopped at catalog lookup
before inserting anything. The successful attempt allowed the scanner to
enumerate the directory while keeping other VST3 bundles out of the fixture.
