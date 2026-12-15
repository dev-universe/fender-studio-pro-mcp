# Scope held capture in Studio Pro 8.1.1

R636 installed the release core and native extension from `247ea4933913` and
opened a protected scratch song in Studio Pro 8.1.1 build 113103 on macOS arm64.
The Main output was muted at volume zero. The test used the same stock Scope
instance and Send throughout and stopped transport before reading each hold.

| Signal and trigger state | Lane A rising zero crossings | Lanes B and C |
| --- | --- | --- |
| Completed 440 Hz Oneshot | 7 | 0 and 0 |
| 880 Hz input before Retrigger | 7 | 0 and 0 |
| 880 Hz input after Retrigger | 14 | 0 and 0 |

Two public MCP reads per stage matched exactly. Each response had three lanes
of 800 finite samples. After the input changed to 880 Hz, all returned samples
still matched the prior capture until Retrigger. The editor displayed the old
trace and the denser new trace in the corresponding phases. Normal sweep,
playing transport, and an incorrect Scope instance each returned `not_applied`
without sample data.

R635 used a private diagnostic to test route lifetime separately. It observed
the same held 440 Hz trace with the original Send, after removing it, and
after the host Undo restored the same Send UUID. The public response therefore
identifies the held DSP snapshot without attributing it to the current route.

R637 repeated this check through the public tool at `e81cde0316b1`. The mixer
and the independent assignment read confirmed the Send was absent before
one host Undo restored the same Send UUID. All 2,400 sample values matched
before removal, after removal, and after Undo. Two independent reads agreed
at each stage. The previous document token returned `document_changed`.
The run used 114 requests in 30.838 seconds and made no saves.

R639 set the Scope editor to the maximum 80,000-sample window and confirmed
the displayed trace. Once stopped, the public tool refused access without
sample data. It also refused an 800-sample window waiting for input after
Retrigger. The next complete 800-sample capture produced two identical reads
and seven rising zero crossings on lane A. The run used 114 requests in
38.962 seconds and made no saves.

The public run took 142 MCP requests over 41.495 seconds. Studio Pro exited
normally after 72.070 seconds. The test made no saves. Both song hashes and
all 31 Scope DSP rows matched their baselines. The normal 18 managed files and
nine changed profile files were restored and checked.

## Cleared arrays after a settings restore

R648 observed that loading the same Scope settings capsule cleared all sample
values while the internal completion flag remained set. Before the fix, the
public operation returned those zero-filled lanes as an observed snapshot.

R649 verified the corrected release inputs. The 440 Hz and 880 Hz holds
had different samples and the same 761-byte settings capsule fingerprint.
Restoring that capsule kept all 31 settings unchanged. Two independent
held-capture reads then returned `not_applied` without sample data. Three
capsule tokens were released. The run used 156 requests in 16.633 seconds,
made no saves, and verified both original song hashes and the restored
installation.
