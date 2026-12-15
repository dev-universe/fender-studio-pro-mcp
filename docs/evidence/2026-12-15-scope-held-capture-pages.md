# Studio Pro Scope paged Oneshot capture

R653, R654 and R655 used Studio Pro 8.1.1 build 113103 on macOS arm64. Each
trial opened a write-protected scratch song with one MCP owner and bound the
Scope at slot zero to its exact instance and the active document. A stock
Tone Generator fed the Scope through the song's existing Send. The Main
output stayed muted and no track monitored or recorded.

## Window change and Retrigger

R653 read the renderer's three held lanes through a private diagnostic.
The 80,000-sample window at Hold 200% contained 733 rising zero crossings
on lane A at 440 Hz. Changing the window alone yielded the same short
440 Hz fingerprint in two stopped reads, two playing reads, and two more
stopped reads. The 800-sample window had seven rising crossings. With the
short window held, playing and stopping an established 880 Hz source
preserved the 440 Hz fingerprint. Retrigger on the stopped transport
returned a short capture with 14 rising crossings. Two immediate
reads and the later playing and stopped reads agreed. Lanes B and C had
zero crossings in each comparison.

In the preceding R652 sequence, Retrigger before starting the newly
enabled 880 Hz source produced only eight crossings in the short window.
The verified order establishes the new signal before Retrigger. R653
issued 162 requests in 20.035 seconds. The host ran for 58.977 seconds.

## Public MCP

R654 ran the release CLI, bridge and native add-on built from
`bd0fc038b39e4eca9e93d1fbb2eee9ef40e748db`. With transport stopped,
`scope_held_capture_get` returned all three 80,000-sample Float32 lanes
across 40 pages of 2,000 samples per lane. A separate client reconstructed
the lanes, independently recomputed the full-window SHA-256, and read a
previous page by offset to compare every returned value with the assembled
capture. The largest compact result measured 51,328 bytes. Rising crossings
were 733, zero and zero.

After resizing to 800 samples, the original unpaged result and the
single-page result matched exactly for all three lanes. The client
independently checked their short capture digest. A settled 880 Hz input
preserved the held 440 Hz capture until Retrigger, after which the new
800-sample page matched the 14-crossing control and its digest.

Seven read requests were refused without returning samples. They covered
active playback, an unpaged 80,000-sample request, an old document, a
different instance, an unrelated digest, the prior digest after shrinking
the window, and the short 440 Hz digest after Retrigger. A digest identifies
sample content and window width. The observation exposes neither capture
time nor the provenance of the held signal.

R654 issued 176 requests in 17.143 seconds. The host ran for 53.663 seconds.

## Hidden C trace

R655 used the same paged code with a Mixtool phase inversion on the right
channel of the 440 Hz stereo source. A and B were assigned to Side Left
and Side Right, respectively. Their held samples were opposite in phase.
For each phase, two exact 800-sample MCP reads returned identical lanes.
While C was visible, choosing Side Left produced an exact 800-sample
match to A and choosing Side Right produced an exact match to B.

After hiding C and retriggering with the Side Right selection unchanged,
all 800 samples in C matched the preceding visible C. The new A and B
samples continued to be opposite in phase. Changing the C source to Side
Left while it was hidden and retriggering returned an all-zero C lane.
A and B remained active. A held lane can therefore contain residual data
when that trace is hidden. R655 issued 177 requests in 16.473 seconds.
The host ran for 51.495 seconds.

All three trials quit without saving. The protected song hashes, all 31 Scope
DSP rows and the exact Send were checked. The 18 managed installation files
and nine profile files were restored. Raw captures, songs and host logs
stay outside Git.
