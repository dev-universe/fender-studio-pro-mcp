# Serum 2 Ableton Live preset portability and demo persistence

[Ableton MCP #8](https://github.com/dev-universe/ableton-mcp/pull/8) verified
that Live 12.4.15 could load saved Serum 2 and Serum 2 FX presets into new
VST3 and AU instances. Presets saved back from Live retained the embedded
assets or ordered effect parameters, and their processor states rendered
identical audio when replayed. The documented Live trial covers preset
files and new instances. It has no full `.als` cold reopen result.

R607 took one instrument and one FX `.vstpreset` saved by Live during that
trial. After checking the variant class and chunk table, the probe copied
each `Comp` payload unchanged into the Ableton MCP VST3 SDK host. It loaded
the Xfer-signed Serum 2 2.1.5 demo on macOS arm64. Each step used a fresh
process and the same instrument note or FX input signal at 48 kHz.

| Variant | Original `Comp` | Demo readback | Reopen with demo readback | Reapply original `Comp` |
| --- | ---: | ---: | --- | --- |
| Serum 2 | 1,299 bytes | 352 bytes | Different audio | Byte-identical audio |
| Serum 2 FX | 1,314 bytes | 356 bytes | Different audio | Byte-identical audio |

Each playback produced 96,000 stereo frames. A second six-process run
reproduced the saved state and rendered bytes in 0.77 seconds. The old
presets, rendered audio and raw state remain outside the repository.

Studio Pro tests [R551](2026-11-26-serum2-demo-delay-reopen.md) and
[R552](2026-11-26-serum2-fx-demo-delay-recovery.md) independently showed
that the same signed demo serialized abbreviated state on song save. R552
also restored both expected FX delay onsets after explicitly reapplying
its retained processor-only preset. Keep the original preset as the source
for reapplication. The public `serum2_preset_apply` operation takes a
[processor-only VST3 preset](2026-11-25-serum2-mcp-vst3-preset.md). The two
unmodified Live preset containers from R607 also carry controller and info
chunks, so the SDK probe passed the extracted payload to the processor.
Applying those full containers in Studio Pro and cold song persistence of
the activated instrument and FX remain unverified.

## Processor preset application in Studio Pro

R638 wrapped each of the two original Live `Comp` byte sequences in its own
processor-only VST3 container. The original preset files were preserved. The
test used the existing `serum2_load` and `serum2_preset_apply` tools in Studio
Pro 8.1.1 build 113103 on macOS arm64 with the Xfer-signed 2.1.5 demo mapped in
the process. The test build was `e81cde0316b1`. Main was muted at volume zero
and the timeline was empty.

| Variant | Original `Comp` | Typed DSP rows | Changed rows |
| --- | ---: | ---: | ---: |
| Serum 2 | 1,299 bytes | 2,623 | 14 |
| Serum 2 FX | 1,314 bytes | 2,623 | 12 |

Each apply receipt matched the exact instance and input digest. Two separate
full DSP reads agreed after each apply. All reported values in the other
instance remained unchanged. The test used 202 requests over 24.613 seconds
and closed the empty-timeline scratch song without saving. The scratch file
hash, normal 18-file managed installation, and eight changed profile files
were verified after closure. The temporary official demo was retired from the
scan directory. The R607 SDK results above are the audio comparison for these
inputs. R638 measured the in-host application and parameter readback.
