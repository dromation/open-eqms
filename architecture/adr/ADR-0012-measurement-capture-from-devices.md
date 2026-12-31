# ADR-0012: Measured values from devices enter as ordinary commands

Status: Proposed. The first step (hand gauges) is built in the pre-alpha demo application at the
owner's request (PRS-000 v1.6, Section 44.5: capturing measurement data is the next priority).
The owner has not yet reviewed this record.

Date: 2026-12-14

## Context

PRS-000 Section 44 names several kinds of measuring equipment: hand gauges, CNC machine tools,
the owner's ITRA-DT machine-vision equipment, coordinate measuring machines, 3D scanners, raw
sensors, and the Q-DAS/AQDEF exchange format. Each speaks differently. The product must stay
deterministic, offline-first and auditable (AGENTS.md 13 to 15), keep native integrations
outside the Runtime process (rule 12) and avoid speculative dependencies (rule 17).

## Decision

- **One way in.** Whatever a value comes from, it is recorded by the journaled command
  `record-value`, with the gauge it was read from (`--gauge`) and the day of the measurement
  (`--date`). A replay needs no device and gives the same state. The application clock is not
  the time of a measurement, so the day is part of the command.
- **Hand gauges need no driver.** A USB input tool (Digimatic and the like) types the reading
  as a keyboard does and presses Enter. The application offers a sheet (window and browser)
  whose cursor stays in one field. The only device-specific work is cleaning the text: a
  leading `+` and zeros, a decimal comma, a unit after the number. A unit that is not the
  characteristic's is refused, never converted (PRS-000 42.3).
- **The gauge stays with the value.** What was measured with a gauge can be asked of the gauge,
  so that the values in question are found when it turns out to be wrong (PRS-000 A.15).
- **A questionable gauge does not stop the measurement.** A gauge out of service or past its
  calibration on the day of the measurement is recorded with a caution that stays with the
  value; the person decides.
- **Files** are read into the same command. Built: the Q-DAS ASCII transfer format (`.dfq`,
  AQDEF) by `import-aqdef`, with part, characteristic, unit and limits made when they are not
  there. A value already taken in is not taken twice: it is told by its value and time (without
  a time, by file name and place in the file). A unit that is not the recorded one is never
  converted. The rules of the format follow published open-source readers, not the Q-DAS manual;
  values with an attribute other than 0 and attribute characteristics are left out and counted.
  The `.dfd`/`.dfx` pair, events, operator, machine and gauge numbers of the file are not read.
- **To be done later (owner, 2026-12-22).** The connections to measuring systems, gauges and
  other devices are general ways of connecting equipment and come at the end of the work, not now.
- **Live protocols are not decided here.** MTConnect, OPC UA, GigE Vision, USB3 Vision, DMIS
  and I++ DME each need their own decision: a connector runs outside the Runtime, as its own
  process, and reaches the application only through commands.

## Consequences

- Any gauge that can type works today, without a dependency and without a licence question.
  It was tried with typed text, not yet with a physical gauge.
- The sheet cannot tell a gauge from a person typing; who records a value is not known until
  there are users (no sign-in yet).
- Part serial number and subgroup are not asked, nor who the appraiser is (they are numbered).
- A gage study can be read from the gauge: the application asks turn by turn and records it
  whole, with the gauge, as `add-msa-study`. The readings are held in memory until then, so a
  program that ends loses an unfinished study.
- Each reading is one transaction. A device that sends thousands of values a minute is a
  different problem (a connector with its own storage and sampling) and needs its own decision.

## References

- `architecture/Open-EQMS_Architecture_Baseline_v1.0.md`
- `architecture/product/PRS-000-master-product-vision.md`, Sections 42.3, 44 and A.15
