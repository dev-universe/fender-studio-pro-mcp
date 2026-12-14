# Scope capture data and host lifecycle

R451 inspected the exact macOS arm64 Studio Pro 8.1.1 build 113103 host
and stock Scope binary. The static observations matched 22 Ghidra functions,
39 instruction anchors, nine loader rebases, five strings and 17 independent
Craft Anything byte ranges. This inspection made zero live host requests.

The Scope processing callback forwards this block's size and input/output
lane descriptions. The capture routine receives its retained capture context.
The callback path supplied no absolute frame or device timestamp to that
routine. Acquisition updates its filled count and rewrites the display
projection in place. It clears the dirty marker before rewriting the display
values. The renderer reads the retained display projection directly. The
observed marker indicates a display update and supplies no completion receipt
or immutable observation for another caller.

| Existing path | Observed contract |
| --- | --- |
| Engine graph lifecycle | Changes active state and invokes processor lifecycle callbacks. No Scope-specific payload is returned. |
| Engine publication lock | Protects the published graph during rendering. Some host timing fields are updated before the callback tries the lock. The lock domain for all relevant Scope writers remains unverified. |
| `suspendProcessing` | A locked setter on the device pad-section component. |
| Graph and processing-error notifications | Carry their notification identifiers. No Scope capture fields were observed. |

The [earlier capture and display results](2026-11-26-scope-capture-display.md)
still apply to their tested settings and screenshots. Direct status and raw
waveform qualification require an observation tied to one current Scope
instance and its capture generation, format rate, frame, latch, valid count
and configured window. A producer-owned publication or a capture-preserving
read boundary remains open.

## Lock identity on the published graph

R582 checked the same arm64 host image. The real-time receiver thunk reaches
the known render callback, and its direct graph-render call follows the
engine-context lock acquisition. Publication passes this exact engine lock
to the processors in two graph collections before storing the graph.

The processor lock setter retains the incoming lock and replaces the prior
pointer. The other processor constructors and the conditional stock task
constructors examined here can populate that same field with independently
allocated locks. These locks use the same CCL exclusive-lock class. The
class or an available `ILockProvider` therefore cannot establish that a
particular task is under the currently published engine lock. Binding a
reader still requires the current graph, the exact Scope owner, and the
identity of the lock or producer publication that covers the live state.

This offline check compared nine direct call sites in LLVM and Ghidra,
made 13 decompilation queries, and matched ten independent Craft Anything
byte ranges. It made no DAW requests or graph lock acquisitions.

## Engine context selection

R597 traced the document initialization and the published engine owner's
context-selection path in the same arm64 host. The initialization stores
the engine owner's interface at document offset `0x3c8`. It stores the
owner's view at `+0x30`, rather than a graph or lock pointer.

That engine owner allocates two separate processing contexts. Each context
constructor creates its own lock at `+0x48`. The stock mixer route looks up
its exact render participant in the primary and secondary context lists.
The lookup returns the matching context or null. A separate constructor
can allocate the same context class outside the pair. The owner reference
and context class alone therefore cannot identify the lock that covers a
particular Scope processor.

This inspection checked 23 Ghidra decompilation queries, LLVM call sites,
and 14 Craft Anything byte ranges. It made no DAW requests. A stable
participant-to-context binding and a capture-preserving, synchronized
read of Scope's current data remain open.

R598 reopened the write-protected saved Scope Send fixture in Studio Pro
8.1.1. Two independent reads of the exact Scope and Send identified one
engine owner with two distinct contexts and two distinct non-null locks.
The retained Scope effect did not expose the standard lock-provider
interface in either observation. The effect facade alone cannot establish
a lock for its capture data. A read through an owning processor would
still need publication and lifetime evidence.

The trial made 11 requests in 1.857 seconds with 31 Scope DSP rows and
both native IDs matching the saved fixture. It acquired no lock and read
no waveform samples. The host exited after 27.770 seconds with the
original and saved scratch bytes unchanged. All 18 managed files and
nine changed profile files were restored.

## Stock route edits withdraw the published graph

R600 followed the participant lookup into its stock route-update and
removal callers in the same arm64 image, matched byte for byte with the
current local Studio Pro 8.1.1 build 113103. The route-update path first
matches the exact supplied object in the channel's list. It then forms a
separate participant identity from the channel at `+0x30` and locates
that identity in the engine context. These are separate checks.

The stock helper saves the selected context's published graph and clears the
published pointer under the context lock if present. It releases that lock
before returning to the route caller. The caller resolves the route-specific
processor using the channel's retained owner and performs the update while
publication is withdrawn. Removal uses the same withdrawal helper before
clearing the affected route. Finish may build a graph from the current
participants, connect the context's lock to it, and publish the resulting
graph under the context lock. Reacquiring that lock to publish is separate
from the route update itself.

This identifies a stock route mutation boundary. The helper changes
publication and may rebuild the graph, so invoking it for a waveform read
would disturb the state under observation. The exact Scope processor's
membership in the currently published graph, coverage of every capture
writer, and preservation of the capture generation still require live
evidence. This check did not launch Studio Pro, acquire a lock, or read
capture samples.

REA/Ghidra resolved 15 procedure queries. Six Craft Anything byte ranges
matched the image and 83 independently decoded LLVM instruction words.

## Owner on the saved Scope Send route

R606 reopened the write-protected Scope Send fixture in a fresh Studio Pro
8.1.1 build 113103 process. The diagnostic matched the exact Scope insert
and Send, then checked the route's class, canonical object, source and
destination. Two independent reads found the stock route flag set and the
same owner vtable at image offset `0x1b91480`. The reads made no route
changes and acquired no lock.

On the same arm64 image, the stock rebuild path uses this owner field when
the flag is set. It reads a borrowed pointer at owner offset `+0x358`, checks
the AudioTaskProcessor type and uses its lock provider. The provider can
return an explicit task lock or resolve a parent lock. The live trial stopped
at the owner field. The task pointer, the lock compared with the active
graph's lock, and the generation of any capture samples are still unverified.

The fresh MCP session made 11 requests in 3.026 seconds. The Scope and Send
identities and all 31 DSP rows matched the saved fixture. Studio Pro exited
normally after 29.740 seconds. The source and scratch song bytes were
unchanged, and the normal installation and eight changed profile files
were restored.

## The task inherits a distinct lock

R608 and R609 reopened the same protected fixture in separate Studio Pro
8.1.1 build 113103 processes. On two independent reads in each process, the
owner's borrowed object matched the AudioTaskProcessor layout. Its explicit
lock was empty and its parent was present. The parent's accessor matched
the stock method that returns an explicit lock if present and otherwise
follows its own parent. REA/Ghidra, LLVM and four independent Craft Anything
byte ranges supported the field and accessor identification.

R610 followed that verified path through the immediate parent. Two reads
found a non-null inherited lock that differed from both locks in the
observed engine owner's context pair. This rules out treating either of
those two locks as the task's lock for this fixture. The render context
that actually contains the participant and the capture writers' lock
coverage remain unverified. The diagnostic acquired no lock, changed no
route, and copied no waveform samples.

The three cold MCP sessions issued 11 requests each in 6.288, 2.352 and
1.850 seconds. Each retained the exact Scope and Send and all 31 DSP rows.
Studio Pro exited normally after 31.055, 25.964 and 23.824 seconds. Both
original and saved scratch bytes matched, and each run restored the 18
managed files and eight changed profile settings.

## Scope on the live mixer thread

R615 reopened the protected fixture in Studio Pro 8.1.1 build 113103 on
macOS arm64. It used the same Scope insert and Send, a stock Tone Generator
on the source, and a muted Main at zero. The Scope trace was flat with the
generator off. It showed about seven cycles at 440 Hz and about fourteen
at 880 Hz in the same displayed window. The Main Right comparison trace
stayed flat. The DSP read returned Side Left for the primary trace while
the editor continued to label that selector Main Left.

Thirteen observations, including pairs during the three playback windows,
matched the exact effect's AudioFXMusicUnit. Both inspected contexts had
non-null lock pointers, empty participant lists, and null published graph
pointers. The stock Scope still drew the test signal while those slots
were empty. Locating its live waveform producer requires the active mixer
path.

R616 repeated the off and 440 Hz comparisons in a fresh process and sampled
the verified Studio Pro PID while transport was advancing. The two samples
contained 2,345 and 4,500 mixer-thread samples respectively. Both stack
trees include `AudioMixThread` invoking `AudioParallelProcessor` through its
interface at object offset `+0x30`. That path dispatches a CCL worker task,
then reaches the host audio effect wrapper and the Scope processing routine
in `studioeffects`. The active-tone sample also reached the Scope capture
code. The samples establish the rendering path and thread. Binding the
renderer to an exact receiver pointer remains open.

The installed host and effect image UUIDs matched the sampled arm64 images.
REA/Ghidra, LLVM and ten independent Craft Anything byte ranges supported
the call-site mapping. The parallel-processor type also matched the parent
layout checked in R609–R610. Matching it to the saved route task's parent
object and identifying the lock that protects the capture bytes require
further observation.

R615 issued 102 requests in 55.176 seconds and R616 issued 79 in 50.427
seconds. Both kept the original Scope and Send, restored all 31 DSP rows,
and exited normally without saving. The source and scratch songs kept
their hashes. Both runs restored the 18 managed files and nine changed
profile files. Raw stack reports remain local.

R617 followed the authored graph's exact retained task to its live parent.
The parent's secondary interface pointed to the AudioParallelProcessor
method sampled in R616. During the flat and 440 Hz playback comparisons,
eleven reads found a scheduler, an inherited lock, and three participant
collections with two, three and one entries. Direct equality checks
against the task, effect and AudioFXMusicUnit were false in all three
collections. The task's processing target also differed from the effect
and music unit. The next comparison requires the scheduler's nested
processing targets and their instance bindings.

R617 made 79 requests in 40.174 seconds and the application exited
normally after 71.762 seconds. The test kept the same Scope and Send,
restored all 31 DSP rows and the source mixer, and closed without saving.
Both songs retained their hashes and all 18 managed files and nine
changed profile files were restored.

## Exact receiver on the sampled path

R618 through R622 followed the authored task's renderer through successive
child calls. R620 through R622 repeated the flat and 440 Hz comparisons
in fresh Studio Pro 8.1.1 build 113103 processes. The authored path and
the R616 audio-thread stack shared two wrappers. The first child's
dispatch continued past the second shared wrapper into two other
processors, so following the first child alone did not identify the Scope
receiver. R619 reached its static child dispatch observation before its
screen confirmation timed out. The protected song and the installation
were verified after that run.

R623 used the saved return address from R616 to check an earlier call
within the shared wrapper. The return address immediately follows the
virtual call at slot `+0x1e0`. The first-child call happens later. LLVM
and three Craft Anything byte ranges checked the wrapper, the matched
processor's call into the host audio effect, and the effect's dispatch.
All eleven stable observations in R623 found the expected virtual target
and matched its effect pointer to the exact Scope instance resolved by
the MCP. Those observations included the flat and 440 Hz playback windows
with the same Scope insert and Send. The probe found no non-null optional
guard at the host effect call. The inherited parallel-processor lock was
still present. Its coverage of the capture writer and the lifetime of a
published capture need independent verification.

R623 made 79 requests in 30.651 seconds and the application exited
normally after 57.151 seconds. The test restored all 31 DSP rows and the
source mixer, closed without saving, and verified both song hashes. It
restored all 18 managed files and nine changed profile files. The probe
acquired no lock and copied no waveform samples. The raw observations
and diagnostic builds remain local.

## One-shot state under the mixer lock

In the matching Studio Pro 8.1.1 build 113103 arm64 host, both stock
mixer paths attempt a lock around the parallel processor call. The mixer
obtains this lock through the renderer's `ILockProvider`. R624 queried
that same interface in the protected song and matched its returned lock to
the exact Scope renderer's inherited lock eleven times. The separate
optional lock field at the individual effect callback was readable and
null in those observations. R625 verified the CCL `ExclusiveLock` table
and made eleven successful non-blocking acquisitions. The two identity
checks and release took 1–4 microseconds after acquisition in that trial.

R626 rejected a direct DSP binding check. R627 confirmed that the host
effect points to the stock Scope component wrapper. R628 followed its
algorithm pointer and matched both the process and capture methods in the
installed effect image. The diagnostic then read three scalar fields
under the identified mixer lock. The 800-sample window, clear trigger
latch, and zero collected count remained the same in all eleven reads
in ordinary sweep mode, including reads while a waveform was visible.

R629 enabled Oneshot on the same Scope insert and Send. Two independent
reads per stage showed the following results during playback. The final
stage used the generator's independently verified Off setting.

| Stage | Window | Latch | Collected | Scope display |
| --- | ---: | ---: | ---: | --- |
| Armed, generator off | 800 | 0 | 0 | Flat |
| Generator at 440 Hz | 800 | 1 | 800 | Periodic trace |
| Generator off again | 800 | 1 | 800 | The held trace |

R630 repeated the test and applied the existing native `retrigger_scope`
action once with the generator off. Two reads showed the latch and count
return to zero while the editor still showed the previous trace. After the
new input, set to 880 Hz, two reads returned latch 1 and count 800 again.
The second trace was periodic. Its exact frequency was not established
from the first one-shot window. The identical full-count states on both
sides of the rearm show why the three scalars cannot identify a capture
generation. The retained editor trace can also outlast its capture state.

R629 issued 98 requests in 44.673 seconds. R630 issued 130 in 48.808
seconds. Both apps exited normally without saving. The Scope insert,
Send, all 31 DSP rows and both song hashes matched. The normal 18 managed
files and nine changed profile files were restored in each trial. No
waveform samples were copied. A public reader still needs the scope of
all writers and the lifetime of the data it returns.
