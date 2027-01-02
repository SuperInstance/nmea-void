# nmea-void agent contract

## Call

- `classify(status: Option<&str>, no_fix: Option<bool>) -> Result<Verdict, VoidError>`
- `status` is `Some("A")` or `Some("V")` when `rmc_status`, `gll_status`, or `mwv_status` was emitted
- `no_fix` is `Some(true)` when a `no_fix` fact was emitted
- Pass `None` for a fact that was absent
- `classify_quality(quality: i64) -> Result<Verdict, UnknownQuality>` for GGA, from the `fix_quality` fact
- `Verdict::Void` and `Verdict::Live`
- `Verdict::code()` returns `VOID` or `LIVE`

The caller lifts first. Pass lifted status facts. Do not parse NMEA here. Do not call a lifter from this crate.

A rejected lift is out of scope. Do not pass a reject as VOID.

## Success

`Ok(Verdict::Void)` means the measurement arrived and was marked invalid. Status was `V`, or `no_fix` was true, and the inputs did not disagree.

`Ok(Verdict::Live)` means status was `A` and `no_fix` was not true.

| Inputs | Verdict |
|---|---|
| status `V` | VOID |
| `no_fix` true | VOID |
| status `A`, `no_fix` false or absent | LIVE |
| GGA `fix_quality` 1 to 5 | LIVE |
| GGA `fix_quality` 0, 6, 7, 8 | VOID |

On VOID, do not read omitted measurement facts as live values.

## Failure

| Error | Meaning |
|---|---|
| `VoidError::MissingFacts` | status and `no_fix` were both absent. Not VOID. |
| `VoidError::MissingStatus` | status was absent and `no_fix` was false. Not LIVE. Not VOID. |
| `VoidError::Disagree` | status `V` with `no_fix` false, or status `A` with `no_fix` true |
| `VoidError::UnknownStatus` | status letter was not `A` or `V` |
| `UnknownQuality` | GGA quality was not 0 through 8 |

On any error, emit neither VOID nor LIVE. Do not retry missing facts as VOID. Do not treat a refusal as NOT-REPORTING.

## Invariants

- VOID means a lifted measurement was marked invalid.
- VOID is not quiet. Quiet is UNCHANGED-CERTIFIED.
- VOID is not dead. Dead is NOT-REPORTING.
- VOID is not a reject. A bad checksum is a reject.
- VOID is not a missing sentence. A missing frame is not status `V`.
- Missing status and missing `no_fix` is a refusal, not VOID.
- Status `V` and `no_fix` false disagree. Status `A` and `no_fix` true disagree.
- `honest-silence` has no VOID. This crate does not add VOID to that watch.
- This crate does not parse NMEA.

## Out of scope

NMEA parsing, checksums, serial I/O, calling a lifter, calling `honest-silence`, naming quiet, naming NOT-REPORTING, naming reject, inventing measurement facts after VOID, treating a missing sentence as VOID, treating a reject as VOID, and any change to `nmea-lift`, `nmea-course`, `nmea-mwv`, `nmea-hdg`, or `honest-silence`.

## does-not-prove

`Ok(Verdict::Void)` does not prove that the talker is dead.

A successful VOID does not prove that a sentence was missing.

A successful VOID does not prove that a checksum was bad. A bad checksum is a reject. The caller must not pass a reject as VOID.

Published `nmea-lift` 0.1.3 lifts RMC. A lift of RMC status `V` from a different build does not prove that the published facts were produced.

VOID is not a safety certificate. LIVE is not a safety certificate.

VOID is not NOT-REPORTING. VOID is not UNCHANGED-CERTIFIED.
