# FabFilter legacy feedback with an active stereo signal

R602 ran the eight signed FabFilter effects in an isolated SDK host twice.
A 440 Hz, 0.125-peak stereo sine fed 512-frame blocks at 48 kHz. Each
instance processed eight blocks before the write to `0x40000004`, one block
with the write, eight follow-up blocks and one restoration block.
Each produced nonzero audio, and both runs returned identical results.
All eight component dumps matched their initial bytes after restoration.

R603 used the exact same VST3 versions in Studio Pro 8.1.1 build 113103.
A stock 440 Hz Tone Generator fed the eight effects in series. Ampire
after the last insert observed a stereo signal before and after each
write. The scratch Audio track had no input, was unarmed and unmonitored,
and was routed at zero gain to muted Main with no output. Each write
was followed by its 150 ms readback and a separate bound parameter read
while the playhead advanced.

| Product | SDK output point | Studio Pro independent value |
| --- | ---: | ---: |
| Pro-R 1.20 | None | 0.035 |
| Pro-G 1.42 | 0.18370360136032104 | 0.2777777910232544 |
| Pro-C 2 2.22 | 0.007414698600769043 | 0 |
| Pro-C 3 3.02 | 0.008628666400909424 | 0 |
| Pro-DS 1.32 | 0 | 0 |
| Pro-L 1.37 | 0 | 0 |
| Pro-L 2 2.26 | 0 | 0 |
| Pro-MB 1.33 | 0 | 0 |

The SDK and DAW used separate signal paths. The observations bound each
configuration without identifying the vendor callback value inside the
DAW. The [muted-track comparison](2026-12-14-fabfilter-legacy-playback.md)
measured zero for Pro-G, and the
[owned diagnostic](2026-12-14-vst3-output-parameter-feedback.md) verified
the host's ability to deliver output points to an edit controller.

The live Pro-G observation matched in two scratch sessions. In the second,
after stopping playback and disabling the tone, one bound component restore
and a separately guarded write of zero were accepted. The independent value
stayed at Float32 word `3E8E38E4`. The other 1,583 rows matched baseline and
the other seven devices returned their original digests. The second session
made 179 requests in 41.812 seconds, released its component token, and closed
without Save. All 18 managed files and eight changed profile files were
verified after closure.

## Pro-G Save and cold reopen

R604 used a separate scratch with one Pro-G 1.42 instance. One component
restore and a guarded zero write again left a nonzero live parameter.
The value was `3E8E38E4` immediately before one normal Save. A fresh read in
the same session reported zero after Save. A separate write-protected
Studio Pro process reopened the saved track with the same Pro-G instance ID.
It enumerated all 172 DSP rows and independently read the legacy value as
zero twice. The cold test made no changes and did not save.

The warm and cold owners made 60 and nine requests, respectively. Both
host processes exited normally. The successful sequence took 80.020 seconds.
The source and saved fixture hashes and all 18 managed files were verified.
The warm and cold runs restored eight and seven changed profile files.
This verifies the Save and reopen boundary for this preset, version and
signal path. The run did not trace the vendor's parameter queue in the DAW.
