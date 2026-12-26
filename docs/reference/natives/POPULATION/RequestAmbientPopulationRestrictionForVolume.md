---
name: RequestAmbientPopulationRestrictionForVolume
kind: native
category: POPULATION
status: stable
confidence: strong
---

# RequestAmbientPopulationRestrictionForVolume

Builds an ambient-population request using the same subsystem as avoidance restrictions. The low 13 bits of the last input supply flags.

```lua
RequestAmbientPopulationRestrictionForVolume(volumeId: integer, firstMask: integer, secondMask: integer, recordId: integer, firstFilter: integer, secondFilter: integer, flags: uint32): void
```

## Parameters

- `volumeId` (integer): Identifier of the volume the population request will affect.
- `firstMask` (integer): Mask narrowed to the low 29 bits. The individual bit meanings are not known yet.
- `secondMask` (integer): Mask narrowed to the low 29 bits. The individual bit meanings are not known yet.
- `recordId` (integer): Identifier used to select the record. Signed 32-bit input. Which values are valid is not known yet.
- `firstFilter` (integer): First population filter, observed as zero.
- `secondFilter` (integer): Second population filter, observed as zero.
- `flags` (uint32): Request flags in the low 13 bits. The operation also sets its own internal flag.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- zone: the number CreateVolumeByHash gave.
RequestAmbientPopulationRestrictionForVolume(zone, 0, 0, 0, 0, 0, 0)
```
