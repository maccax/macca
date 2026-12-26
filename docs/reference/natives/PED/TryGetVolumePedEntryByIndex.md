---
name: TryGetVolumePedEntryByIndex
kind: native
category: PED
status: experimental
confidence: strong
---

# TryGetVolumePedEntryByIndex

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Tries to read a volume entry for a ped at the given index. Use the output only on success.

```lua
TryGetVolumePedEntryByIndex(volumeId: integer, index: integer, ped: Ped): (boolean, bytes[256])
```

## Parameters

- `volumeId` (integer): Identifier of an existing volume.
- `index` (integer): Zero-based index below the entry count.
- `ped` (Ped): Live ped in the world.

## Returns

- `result` (boolean): Tries to read a volume entry for a ped at the given index. Use the output only on success.
- `entry` (bytes[256]): Writable storage for the 256-byte record.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- volumeId: identifier of an existing volume
-- index: zero-based index below the entry count
print(TryGetVolumePedEntryByIndex(volumeId, index, PlayerPedId()))
```
