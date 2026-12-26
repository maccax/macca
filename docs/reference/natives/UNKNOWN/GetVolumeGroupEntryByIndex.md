---
name: GetVolumeGroupEntryByIndex
kind: native
category: UNKNOWN
status: experimental
confidence: probable
---

# GetVolumeGroupEntryByIndex

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Reads sixteen bytes from a volume group entry. An invalid selection returns an all-zero block.

```lua
GetVolumeGroupEntryByIndex(volumeId: integer, group: integer, index: integer): bytes[16]
```

## Parameters

- `volumeId` (integer): Identifier of an existing volume.
- `group` (integer): Group from 0 to 2, groups 0 and 2 observed.
- `index` (integer): Zero-based index below the entry count.

## Returns

Reads sixteen bytes from a volume group entry. An invalid selection returns an all-zero block.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- volumeId: identifier of an existing volume
-- group: group from 0 to 2, groups 0 and 2 observed
-- index: zero-based index below the entry count
print(GetVolumeGroupEntryByIndex(volumeId, group, index))
```
