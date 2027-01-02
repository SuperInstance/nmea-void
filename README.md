# nmea-void

[Source](https://github.com/SuperInstance/nmea-void) · [API docs](https://docs.rs/nmea-void) · [crates.io](https://crates.io/crates/nmea-void)

`nmea-void` names VOID when a lifted NMEA measurement is marked invalid. Status `V` or `no_fix` true is VOID. Status `A` with `no_fix` not true is LIVE. Disagreeing inputs are a refusal. Missing status and missing `no_fix` is a refusal, not VOID.

This crate does not parse NMEA. The caller lifts first and passes status facts. A rejected lift is out of scope: the caller must not pass a reject as VOID.

VOID stays distinct from quiet, not-reporting, reject, and a missing sentence. `honest-silence` names UNCHANGED-CERTIFIED and NOT-REPORTING. It has no VOID. A missing frame is not status `V`.

This is an independent crate. It has no dependencies.

## Install

```sh
cargo add nmea-void
```

The library name is `nmea_void`. The crate is independent.

```rust
use nmea_void::{classify, Verdict, VoidError};

match classify(Some("V"), None) {
    Ok(Verdict::Void) => println!("VOID"),
    Ok(Verdict::Live) => println!("LIVE"),
    Err(VoidError::MissingFacts) => println!("refused: missing status and missing no_fix"),
    Err(VoidError::MissingStatus) => println!("refused: missing status"),
    Err(VoidError::Disagree) => println!("refused: status and no_fix disagree"),
    Err(VoidError::UnknownStatus(letter)) => println!("refused: unknown status {letter}"),
}
```

`classify(status, no_fix)` takes the lifted status letter when that fact was emitted, and `no_fix` as `Some(true)` when a `no_fix` fact was emitted. Pass `None` for a fact that was absent.

## Level 1 — name VOID or LIVE

| Call | Result |
|---|---|
| `classify(Some("V"), None)` | `Ok(Verdict::Void)` |
| `classify(Some("A"), None)` | `Ok(Verdict::Live)` |
| `classify(Some("A"), Some(false))` | `Ok(Verdict::Live)` |
| `classify(None, Some(true))` | `Ok(Verdict::Void)` |
| `classify(Some("V"), Some(true))` | `Ok(Verdict::Void)` |

Published `nmea-lift` 0.1.3 on RMC status `V` emits `rmc_status` `V` and omits position, speed, and course. Published `nmea-course` 0.1.0 emits `gll_status`. Published `nmea-mwv` 0.1.0 emits `mwv_status`. Status `V` omits the measurement facts. Published `nmea-lift` 0.1.3 on GGA quality 0 emits `no_fix`. This crate consumes those facts. It does not lift the sentences.

### GGA: use the quality number

GGA has no status letter. Since 0.1.2, pass its `fix_quality` to `classify_quality`:

| `classify_quality(q)` | Result |
|---|---|
| 1 to 5: GPS, differential, PPS, RTK, float RTK | `Ok(Verdict::Live)` |
| 0: no fix | `Ok(Verdict::Void)` |
| 6, 7, 8: estimated, typed in by hand, simulator | `Ok(Verdict::Void)` |
| anything else | `Err(UnknownQuality(q))` |

Qualities 6 to 8 come with a position that no satellite measured. NMEA gives RMC status `V` in those modes, so this crate treats GGA the same way.

If a boat sends both RMC and GGA, classify each and decide what you do when they differ.

## Level 2 — refusals

| Call | Result |
|---|---|
| `classify(None, None)` | `Err(VoidError::MissingFacts)` |
| `classify(None, Some(false))` | `Err(VoidError::MissingStatus)` |
| `classify(Some("V"), Some(false))` | `Err(VoidError::Disagree)` |
| `classify(Some("A"), Some(true))` | `Err(VoidError::Disagree)` |
| `classify(Some("X"), None)` | `Err(VoidError::UnknownStatus)` |

`classify(None, Some(false))` is what a good GGA sentence looks like to this call: use `classify_quality` for it.

Missing status and missing `no_fix` is a refusal, not VOID. A missing sentence is not VOID. A bad checksum is a reject, not VOID.

## Level 3 — lift first, then classify

1. Lift the sentence with the caller's lifter.
2. If the lift is rejected, record reject. Do not call `classify` with that reject.
3. If no sentence arrived, that is a missing frame. Ask the silence watch. Do not name VOID.
4. Pass `rmc_status`, `gll_status`, or `mwv_status` when that fact was emitted.
5. Pass `Some(true)` for `no_fix` when that fact was emitted.
6. Use VOID or LIVE only on `Ok`. Keep a refusal as a refusal.

This crate does not call a lifter. It does not call `honest-silence`.

## Level 4 — what a successful VOID does not prove

`Ok(Verdict::Void)` shows that a lifted status letter was `V`, or that `no_fix` was true, and that those inputs did not disagree. It does not show that the talker is dead. It does not show that a sentence was missing. It does not show that a checksum failed. Published `nmea-lift` 0.1.3 lifts RMC. A VOID result does not show which lifter produced the status fact. It is not a safety certificate.

VOID is not NOT-REPORTING. VOID is not UNCHANGED-CERTIFIED. A missing frame is not status `V`.

The tests name RMC `V`, GLL `V`, and MWV `V` as VOID, name `no_fix` as VOID, name status `A` as LIVE, refuse missing status, refuse `V` plus `no_fix` false, and keep VOID distinct from NOT-REPORTING.

## For agents

1. Call `classify` with lifted status facts. Do not parse NMEA in this crate.
2. On VOID, do not read omitted measurement facts as live values.
3. On a refusal, emit neither VOID nor LIVE.
4. Do not treat VOID as quiet, not-reporting, reject, or a missing sentence.
5. Read [docs/guide.md](docs/guide.md) for the four arrivals and [docs/agents.md](docs/agents.md) for the call contract.

## Related crates

- [`nmea-lift`](https://crates.io/crates/nmea-lift): emits `rmc_status` and `no_fix`
- [`nmea-course`](https://crates.io/crates/nmea-course): emits `gll_status`
- [`nmea-mwv`](https://crates.io/crates/nmea-mwv): emits `mwv_status`
- [`honest-silence`](https://crates.io/crates/honest-silence): names a source that stopped reporting

## License

MIT OR Apache-2.0.
