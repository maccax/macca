---
name: GetVolumePedEntryCount
kind: native
category: ENTITY
status: stable
confidence: strong
---

# GetVolumePedEntryCount

Counts entries that can be checked for a ped in this volume. Returns zero if the component is missing.

```lua
GetVolumePedEntryCount(volumeId: integer): uint32
```

## Parameters

- `volumeId` (integer): Identifier of an existing volume.

## Returns

The count of entries testable for a ped in this volume, or 0 if the component is missing.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetVolumePedEntryCount(0))
```
