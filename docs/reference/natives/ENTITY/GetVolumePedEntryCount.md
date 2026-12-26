---
name: GetVolumePedEntryCount
kind: native
category: ENTITY
status: experimental
confidence: strong
---

# GetVolumePedEntryCount

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Counts entries that can be checked for a ped in this volume. Returns zero if the component is missing.

```lua
GetVolumePedEntryCount(volumeId: integer): uint32
```

## Parameters

- `volumeId` (integer): Identifier of an existing volume.

## Returns

Counts entries that can be checked for a ped in this volume. Returns zero if the component is missing.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- volumeId: identifier of an existing volume
print(GetVolumePedEntryCount(volumeId))
```
