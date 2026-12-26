---
name: TryGetVolumePedEntryByIndex
kind: native
category: PED
status: stable
confidence: strong
---

# TryGetVolumePedEntryByIndex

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

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local result, entry = TryGetVolumePedEntryByIndex(0, 0, PlayerPedId())
print(result, entry)
```
