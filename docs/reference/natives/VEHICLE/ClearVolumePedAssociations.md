---
name: ClearVolumePedAssociations
kind: native
category: VEHICLE
status: stable
confidence: verified
---

# ClearVolumePedAssociations

Clears ped associations from a volume without deleting its geometry.

```lua
ClearVolumePedAssociations(volumeId: integer): void
```

## Parameters

- `volumeId` (integer): Existing volume ID.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ClearVolumePedAssociations(0)
```
