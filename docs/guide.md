# nmea-void guide

## Why VOID is a separate name

A lifted NMEA sentence can arrive and still mark the measurement invalid. RMC, GLL, and MWV use status `V`. GGA quality 0 emits `no_fix`. The lifter then omits the measurement facts. That arrival is VOID. Published `nmea-lift` 0.1.3 lifts RMC.

VOID is not the same as a quiet stream, a dead stream, a rejected sentence, or a missing sentence. `nmea-void` names VOID and LIVE from lifted status facts. It does not parse NMEA. The caller lifts first.

## Four arrivals

| Arrival | What happened | Name | Who names it |
|---|---|---|---|
| quiet | a live reading stayed inside its deadband | UNCHANGED-CERTIFIED | `honest-silence` |
| dead | no frame arrived inside the staleness bound | NOT-REPORTING | `honest-silence` |
| void | a sentence arrived and marked the measurement invalid | VOID | `nmea-void` |
| reject | the lift refused the sentence | reject | the lifter |

Quiet means the stream is reporting and the certified change is small. Dead means the stream is not reporting. Void means a measurement arrived and was marked invalid. Reject means the sentence never became facts.

`honest-silence` names UNCHANGED-CERTIFIED and NOT-REPORTING. It has no VOID. A missing frame is not status `V`.

Do not merge these four:

- VOID is not NOT-REPORTING. The talker sent a sentence. The measurement was marked invalid.
- VOID is not UNCHANGED-CERTIFIED. An invalid measurement is not a certified calm reading.
- VOID is not a reject. A bad checksum emits no status fact. The caller must not pass a reject as VOID.
- VOID is not a missing sentence. Missing status and missing `no_fix` is a refusal.

## Lifted facts this crate consumes

Published `nmea-lift` 0.1.3 on RMC status `V` emits `rmc_status` `V` and omits position, speed, and course. Published `nmea-course` 0.1.0 emits `gll_status`. Published `nmea-mwv` 0.1.0 emits `mwv_status`. Status `V` omits the measurement facts.

Published `nmea-lift` 0.1.3 on GGA quality 0 emits `no_fix` and omits position.

This crate consumes those facts:

```rust
use nmea_void::{classify, Verdict};

assert_eq!(classify(Some("V"), None), Ok(Verdict::Void));
assert_eq!(classify(None, Some(true)), Ok(Verdict::Void));
assert_eq!(classify(Some("A"), Some(false)), Ok(Verdict::Live));
```

Published `nmea-lift` 0.1.3 lifts RMC. A lift of RMC status `V` still has to match the lifter the caller actually linked.

## Classification rules

Status `V` or `no_fix` true is VOID. Status `A` with `no_fix` false is LIVE. Status `A` with `no_fix` absent is LIVE. Disagreeing inputs are a refusal: `V` with `no_fix` false, or `A` with `no_fix` true. Missing status and missing `no_fix` is a refusal, not VOID. Missing status with `no_fix` false is a refusal.

| status | no_fix | Result |
|---|---|---|
| `V` | absent | VOID |
| `V` | true | VOID |
| `V` | false | refusal: disagree |
| `A` | absent | LIVE |
| `A` | false | LIVE |
| `A` | true | refusal: disagree |
| absent | true | VOID |
| absent | false | refusal: missing status |
| absent | absent | refusal: missing facts |

## GGA

GGA sends a quality number in place of a status letter. `classify` can name its void, through `no_fix`, but has no way to name its fix. Use `classify_quality`:

```rust
use nmea_void::{classify_quality, Verdict};

assert_eq!(classify_quality(1), Ok(Verdict::Live)); // GPS fix
assert_eq!(classify_quality(6), Ok(Verdict::Void)); // dead reckoning
```

## Worked RMC void

Published `nmea-lift` 0.1.3 lift of an RMC sentence with status `V` yields `rmc_status` `V` and no `lat_e4min`, `lon_e4min`, `sog_milliknots`, or `cog_e1deg`.

```rust
use nmea_void::{classify, Verdict};

assert_eq!(classify(Some("V"), None), Ok(Verdict::Void));
```

A later query must not read coordinates, speed, or course from that VOID arrival. The lifter already omitted those facts.

## Worked missing facts

No status fact and no `no_fix` fact:

```rust
use nmea_void::{classify, VoidError};

assert_eq!(classify(None, None), Err(VoidError::MissingFacts));
```

That refusal is not VOID. A missing sentence never produced those facts. A reject never produced those facts.

## Composing with a lifter and a silence watch

1. If no sentence arrived inside the staleness bound, ask `honest-silence`. That arrival is NOT-REPORTING, not VOID.
2. If a sentence arrived and the lift rejected it, record reject. Do not call `classify`.
3. If the lift succeeded, pass the status letter and `no_fix`.
4. On VOID, keep the status fact and do not invent measurement values.
5. On LIVE, the measurement facts may be read.
6. Quiet stays a silence-watch name. This crate does not name quiet.

The lifter stays a lifter. The silence watch stays a silence watch. This crate names VOID after a successful lift.
