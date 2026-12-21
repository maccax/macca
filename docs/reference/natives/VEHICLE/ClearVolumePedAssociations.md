---
name: ClearVolumePedAssociations
kind: native
category: VEHICLE
status: experimental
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

Client only. Read in the game, not tried yet.

## Example

```lua
ClearVolumePedAssociations(volumeId)
```
