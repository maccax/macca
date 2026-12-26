---
name: ApplyVolumePopulationRestriction
kind: native
category: VOLUME
status: experimental
confidence: strong
---

# ApplyVolumePopulationRestriction

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Submits a population restriction for a volume and reports whether the request was prepared.

```lua
ApplyVolumePopulationRestriction(volume: integer, flags: uint32): boolean
```

## Parameters

- `volume` (integer): Existing volume handle.
- `flags` (uint32): Restriction flags applied to the volume.

## Returns

Submits a population restriction for a volume and reports whether the request was prepared.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- volume: existing volume handle
-- flags: restriction flags applied to the volume
print(ApplyVolumePopulationRestriction(volume, flags))
```
