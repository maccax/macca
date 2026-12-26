---
name: ApplyVolumePopulationRestriction
kind: native
category: VOLUME
status: stable
confidence: strong
---

# ApplyVolumePopulationRestriction

Submits a population restriction for a volume and reports whether the request was prepared.

```lua
ApplyVolumePopulationRestriction(volume: integer, flags: uint32): boolean
```

## Parameters

- `volume` (integer): Existing volume handle.
- `flags` (uint32): Restriction flags applied to the volume.

## Returns

True if the volume's population restriction request was prepared.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(ApplyVolumePopulationRestriction(0, 0))
```
