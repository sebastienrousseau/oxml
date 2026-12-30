<!-- SPDX-License-Identifier: Apache-2.0 OR MIT -->

# Benchmarks

Method, machine, and how to reproduce. **This file deliberately
publishes no absolute throughput figure**, no MB/s. That is decision
D20 of the [plan](IMPLEMENTATION-PLAN.md) (2026-12-05), and the reason is
below.

It does publish **ratios** against `quick-xml` and `roxmltree`, which
survive the conditions an absolute cannot. See
[Comparing against other parsers](#comparing-against-other-parsers).

## Contents

- [Why there are no numbers here](#why-there-are-no-numbers-here)
- [What is measured](#what-is-measured)
- [Allocation counts](#allocation-counts)
- [Running them](#running-them)
- [Recording a figure](#recording-a-figure)
- [Comparing against other parsers](#comparing-against-other-parsers)

## Why there are no numbers here

The same benchmark binary, on the same machine, on the same day,
measured this crate at **14.7 MB/s** and at **123.1 MB/s**. The
difference was the machine's load average, which was above 30 on six
cores.

A throughput figure without its conditions is not a measurement. An
8× spread means any number in that range can be published truthfully
and none of them tells a reader what to expect.

So the rule for this repository is: **no figure is published from a
loaded machine**, and every figure that is published carries the
machine, the toolchain, the load average and the criterion confidence
interval. Until a measurement is taken under those conditions, this
file describes the method and stops there.

The benchmarks themselves run in CI on every push — the job checks they
*compile and run*, which is a different guarantee and one worth having.
It was added after the benchmark suite was found to have been broken
since the first release: `deep_500` exceeded `MAX_DEPTH` and panicked
every time, and nobody noticed because `cargo test` does not build
benches.

## What is measured

| Benchmark | What it isolates |
|---|---|
| `parse` | Document construction, across document shapes and sizes |
| `xpath` | Expression compilation, and evaluation separately from it |
| `throughput` | Bytes per second, across markup-, text- and attribute-dominated documents |
| `encoding` | Decoding, which runs before parsing on every `parse_bytes` |
| `tree` | Reading a parsed document, which an XPath-free caller still pays |
| `entities` | Expansion, against a control with the same output and no entities |

The two are separate because they have different characteristics and
different consumers. Compilation is a one-off; evaluation is the thing
a server repeats. Reporting one number for "XPath" hides which half
you are paying for.

Document shapes matter more than size. A flat document with 100,000
siblings, a deeply nested one, and one dominated by attributes exercise
different parts of the arena, and a single "throughput" number over one
corpus tells you about that corpus.

## Allocation counts

Allocation behaviour **is** published, because it is deterministic and
does not depend on machine load:

| Measurement | Value |
|---|---|
| Allocations per node | **0.01** (80 for 16,004 nodes) |
| Allocations per event, `stream::Reader` | **2.13** (34,053 for 16,002 events) |
| Allocations for a 1 MB text node | **19** |

Each is held to a ceiling by `crates/oxml/tests/allocations.rs`, which
counts with a wrapping global allocator. The two measurements are
serialised behind a mutex: the counter is global, and when they ran
concurrently they reported each other's allocations and agreed on a
figure that was wrong for both.

It was 4.13, then 1.13 once child lists were flattened and names
interned by borrowed parts. The step to 0.50 is the document owning
its input: text nodes, comments and attribute values are `(start,
len)` ranges into it, so a document that expands no entities allocates
nothing at all for its character data.

The step to 0.01 (WP-PERF1) is the start tag's attribute lists, as
written and as resolved, kept in the parser's state between elements
rather than allocated for every element that has an attribute: two
allocations per such element, 8,000 of the 8,080.

What is left is the arenas themselves — the node, child, attribute and
name vectors — which grow by doubling and so cost a handful of
allocations for the whole document rather than one per node.

An owned `stream::Event` owns its names and text, so the reader cannot
reach zero: on the same corpus the eight events of each item own 17
strings and vectors between them, 2.13 per event, and that is the
measured figure. It was 2.75 while the reader also copied each open
element's name and allocated an attribute list per start tag.

## Running them

```bash
cargo bench -p oxml
cargo bench -p oxml -- parse       # one group
cargo bench -p oxml -- --save-baseline before
cargo bench -p oxml -- --baseline before
```

Criterion writes an HTML report to `target/criterion/report/index.html`.

## Recording a figure

Use `scripts/record-throughput.sh`. It checks the conditions below
before it measures and **exits without a number when they are not
met**, so a figure cannot be recorded from a busy machine by
forgetting to look.

Manually, before publishing anything from a run:

```bash
uptime                          # load average must be near zero
sysctl -n hw.model hw.ncpu      # the machine
rustc --version                 # the toolchain
```

A published figure states all four, plus criterion's confidence
interval. A delta inside the interval is not a result — a benchmark
delta within noise, cited as a win, is one of the ways a performance
claim becomes untrue without anyone lying.

## Comparing against other parsers

Comparing to `quick-xml` or `roxmltree` fairly is harder than it looks,
because they do not do the same work:

- `quick-xml` is a **pull parser**. It does not build a tree. Comparing
  its throughput to `oxml::parse` is comparing tokenisation to
  tokenisation *plus* allocation, interning and namespace resolution.
  Since [`oxml::stream`](../crates/oxml/src/stream.rs) exists there is
  a like-for-like counterpart, and that is what is compared.
- `roxmltree` builds a tree but **borrows from the input**, so it does
  not own its strings. That is the design oxml has not yet adopted, and
  it accounts for much of the difference. It is the substance of the
  comparison, not an unfairness in it.
- `libxml2` does considerably more — validation, XPath, XSLT — and
  carries the cost of it. It is not benchmarked here.

`benches/comparison.rs` measures the two fair pairings. Both crates
are dev-dependencies, so the numbers can be regenerated rather than
believed:

```sh
cargo bench --bench comparison
cargo bench --bench comparison -- --check   # fail on regression
```

Recorded 2026-12-10 after WP-PERF1, on an x86_64 AMD Ryzen AI 9 HX
370 (24 threads; Zen 5 and Zen 5c cores), Linux 7.3, rustc 1.98.0,
855 KB catalogue. Each run pinned to one Zen 5 core
(`taskset -c 2`) so the two arms always shared a core type, the
0.0.22 binary and this one run alternately, seven runs each, at load
averages between 4.1 and 4.9 on 24 threads. The median of the seven
reported ratios:

| Group | oxml | Reference | 0.0.22 | After WP-PERF1 |
|---|---|---|---|---|
| events, no tree | `oxml::stream` | `quick-xml` | 0.118× | **0.294×** |
| tree | `oxml::parse` | `roxmltree` | 0.417× | **0.957×** |

Five unpinned runs on the same machine, as `cargo bench --bench
comparison` runs them, gave medians of 0.117× and 0.429× before and
0.286× and 0.945× after. The ratios sit higher on this machine than on
the Mac below even before the change; the comparison that matters is
the before and after on one machine.

What moved them, each change measured on its own:

| Change | events | tree |
|---|---|---|
| One pass for the line-ending search, the `Char` check and the `<` count, eight bytes at a time (SWAR on `u64`, safe code) | 0.118× → 0.135× | 0.42× → 0.63× |
| The end of a text run and `]]>` found in one scan | 0.133× → 0.15× | 0.62× → 0.66× |
| ASCII names read by table; a `QName` split once | 0.15× → 0.17× | 0.66× → 0.90× |
| No construct probe on a complete document; one buffer for open element names | 0.165× → 0.19× | unchanged |
| The parser's state lent by reference, not moved in and out per event | 0.19× → 0.23× | unchanged |
| Attribute lists kept between elements | unchanged | unchanged |
| The readers prepare once per event, not twice | 0.228× → 0.231× | unchanged |
| A repeated name found by its spelling (64-slot cache) | 0.23× → 0.29× | 0.90× → 0.95× |

Each row compares the build before the change and the build after it,
interleaved, three or four runs each. The same unchanged code measured
up to 4% apart in two builds, which is the layout noise of these
figures: a row inside that is not an effect.

The earlier figures, recorded 2026-08-26 on a 6-core Mac17,5, rustc
1.98.0, the same catalogue, median of six runs at load averages
between 8 and 15:

| Group | oxml | Reference | Ratio |
|---|---|---|---|
| events, no tree | `oxml::stream` | `quick-xml` | **0.089×** |
| tree | `oxml::parse` | `roxmltree` | **0.319×** |

### Why a ratio works where an absolute does not

An absolute figure is a property of the machine as much as of the
code. A ratio is much less so: when two implementations parse the same
document while the same processes compete for the same cores,
contention slows both, and what it does to their quotient is far
smaller than what it does to either term.

That only holds if they are measured *together*. Criterion measures
each benchmark in its own block, seconds apart, so a load spike
between blocks lands on one arm and not the other — precisely the
error the ratio is meant to remove. So this harness pairs them: within
a round every implementation parses the same document back to back,
milliseconds apart.

Pairing alone is not enough either, and the measurement says so.
Preemption is not proportional: a scheduler quantum lands on whichever
arm is running when it falls, so the slower arm absorbs more of them.
With ten CPU hogs on six cores, a median-of-ratios estimate of the
`events` group **halved**, from 0.096 to 0.054, because `quick-xml` is
roughly ten times faster on this document and preemption did not
divide evenly between them.

The reported figure is therefore the ratio of the **fastest** run of
each arm. Contention can only make a run slower, never faster, so the
fastest observed run is the best available estimate of the uncontended
cost and the sample the fewest quanta landed on. Under the same ten
hogs, that estimator moved by 3% and 5%:

| | quiet | 10 CPU hogs | drift |
|---|---|---|---|
| `oxml::stream` (fastest-run) | 0.096× | 0.091× | 5% |
| `oxml::parse` (fastest-run) | 0.322× | 0.313× | 3% |
| median-of-pairs, for contrast | 0.096× | 0.048× | halved |

The median-of-pairs is still printed, as a diagnostic: when it sits
well below the reported ratio, the machine was contended while
measuring.

### The check cried wolf, and what it took to stop it

`--check` once printed `REGRESSED` against a tree that had not
changed. That is worse than a missing check: a gate that fails on a
busy machine gets ignored, and then it misses the real thing. Fixing
it turned up four defects, every one of them silent.

**The bias was systematic, not noise.** Preemption lands on whichever
arm is running when a quantum falls, so an arm that runs ten times
longer absorbs ten times as many. `quick-xml` is about ten times
faster than `oxml::stream` here, and that group read anywhere from
0.065 to 0.093 against a 0.089 baseline, while `tree` — whose arms are
within three times of each other — stayed put. Measuring again never
helped, because a systematic bias repeats.

The fix is to run the faster arm enough times to fill the same span,
so a quantum is equally likely to land on either. Per-iteration time is
what gets recorded, so the ratio still means the same thing. The group
went to **0.084–0.098**, and the minimum and the median now agree.

**The first contention signal only worked in one direction.** It
compared the median-of-pairs against the minimum-based ratio. Under
twelve CPU hogs the `tree` group's median sat *above* its ratio, so
nothing looked wrong while the ratio had collapsed from 0.32 to 0.17.

**The load gate never fired.** `uptime` writes
`load averages: 72.93 60.98 65.40` on macOS and
`load average: 0.5, 0.4, 0.3` on Linux. The parser expected commas,
returned `None`, and the gate did nothing while appearing to be there.
It was found only by forcing the branch to execute.

**The benchmark inflated the load it then read.** A machine sitting at
2.34 per core measured 4.07 during a run, because the run is itself a
load — so the measurement produced the evidence that it could not be
trusted and suppressed its own verdict. The reading is now taken
before anything is measured.

**And the threshold moved for a reason.** At 1.5 per core the gate
refused to judge a *genuine* regression on a machine idling at 2.7,
which is where this one sits. A gate that suppresses often is worse
than no gate: it switches the check off without saying so. Equalising
the segments is what made the measurement robust; the gate at 4.0 per
core is only a backstop for conditions where nothing could be
measured.

Verified as a matrix rather than a single run:

| | Quiet | Twelve CPU hogs |
|---|---|---|
| Healthy tree | passes | passes |
| Real regression | **fails** | reports "not judged" |

with four stress runs producing no false failure, where the original
code failed.

### Why the ratio is published and the absolute is not

This was tested rather than assumed, and the test failed in a useful
way.

The fastest-run estimator that makes the *ratio* robust ought to work
for an absolute figure too: contention can only slow a run, so the
fastest one is the best estimate of uncontended cost, and adding
rounds can only reveal a better one. On a machine at ~4 load per core:

| Rounds | `oxml::parse` |
|---|---|
| 60 | 74, 118, 119, 119, 128, 130, 133, 145, 155 MB/s |
| 600 | 116 MB/s |

Six hundred rounds should beat sixty — more samples cannot make a
minimum worse. It came out *below* the best sixty-round run, which
means the load varied faster than the measurement did. The estimator
never converges because there is no stable quantity underneath it.

Over those same runs the **ratios held**: 0.315 to 0.336 against a
0.319 baseline, and 0.091 against 0.089. A ratio divides the noise
out; an absolute has nothing to divide it by.

So the absolute figure still waits for a quiet machine, and that is
not fastidiousness — it is the one thing measured here that a better
estimator could not rescue.

`OXML_BENCH_ROUNDS` raises the round count when you have a quiet
machine and want the absolute to converge.

### What the check does and does not catch

`--check` fails if a ratio falls more than **15%** below its recorded
baseline. That band comes from measurement, not taste: six runs on a
loaded machine spread the ratios about ±8% around their median, so a
tighter tolerance would fail on noise.

The cost is worth stating plainly — this catches regressions of
roughly a fifth or worse, not of a twentieth. A quiet machine would
support a tighter band.

Baselines are keyed by architecture, because instruction mix, cache
sizes and memory bandwidth move two parsers differently. That is not a
hypothetical: measured on a GitHub `ubuntu-latest` runner against the
6-core Mac,

| Group | aarch64 | x86_64 |
|---|---|---|
| `oxml::parse` vs `roxmltree` | 0.319× | 0.321× |
| `oxml::stream` vs `quick-xml` | 0.089× | **0.113×** |

the tree ratio is near-identical while the events ratio is 27% better
on x86_64. A single shared baseline would have been vacuous on one
machine or spurious on the other.

An architecture with no recorded baseline reports its numbers and does
not gate, so adding a platform cannot produce a red build before
anyone has measured it there.

### Still missing

A task-level comparison: "extract every `@href` from this 40 MB
document" is a question all four can answer, and the answer includes
the cost of getting the data out, not only of scanning past it. The
ratios above measure parsing, which is the cost before any of that.

See [COMPARISON.md](COMPARISON.md) for the feature-level differences,
which do not depend on a quiet machine.
