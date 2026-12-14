# FabFilter legacy parameter readback during playback

R599 used Studio Pro 8.1.1 build 113103 on macOS arm64 and the same
manufacturer-signed VST3 versions as the
[R304 stopped-transport comparison](2026-11-24-fabfilter-legacy-readback.json).
Each exact instance was inserted on its own empty stereo track in a disposable,
write-protected song. All test tracks were muted, record arm and monitoring were
off, and Main was at zero with no output assigned.

Each trial wrote 0.035 to `vstp1073741828`. It compared the immediate write
receipt, the 150 ms readback and a separate complete DSP enumeration. The
playhead advanced between the two transport observations surrounding each
write and independent read. The transport was stopped temporarily to restore
the Pro-R control and started again before the remaining trials.

| Product | VST3 version | DSP rows | Immediate | 150 ms | Independent |
| --- | --- | ---: | ---: | ---: | ---: |
| Pro-R | 1.20 | 222 | 0.035 | 0.035 | 0.035 |
| Pro-G | 1.42 | 172 | 0.035 | 0 | 0 |
| Pro-C 2 | 2.22 | 183 | 0.035 | 0 | 0 |
| Pro-C 3 | 3.02 | 237 | 0.035 | 0 | 0 |
| Pro-DS | 1.32 | 157 | 0.035 | 0 | 0 |
| Pro-L | 1.37 | 156 | 0.035 | 0 | 0 |
| Pro-L 2 | 2.26 | 169 | 0.035 | 0 | 0 |
| Pro-MB | 1.33 | 288 | 0.035 | 0 | 0 |

The outgoing Float32 word was `3D0F5C29`. All 1,584 DSP rows and the eight
independent digests matched their initial states at the end. The transport
stopped, the MCP owner exited normally and the owned host exited on SIGTERM
without saving. The scratch file and 18 managed files matched their
pretrial digests. Six changed profile files were restored and one new cache
file was moved out of the profile. The successful trial issued 190 requests
and took 32.692 seconds. Earlier attempts stopped before plugin writes. A
startup warning about a disconnected MIDI device was dismissed before the
successful session bound.

The result reproduces the seven transient readbacks while the timeline is
playing. It applies to muted, empty tracks. Actual signal processing and
processor-to-controller queue delivery were outside the observed scope. The
[isolated Pro-G feedback test](2026-11-26-fabfilter-prog-processor-feedback.md)
records a candidate mechanism. The exact host delivery remains open.
