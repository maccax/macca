---
name: GetVolumeGroupEntryCount
kind: native
category: UNKNOWN
status: experimental
confidence: strong
---

# GetVolumeGroupEntryCount

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Counts entries in a volume group. Returns zero if the volume or group is missing.

```lua
GetVolumeGroupEntryCount(volumeId: integer, group: integer): integer
```

## Parameters

- `volumeId` (integer): Identifier of an existing volume.
- `group` (integer): Group from 0 to 2, groups 0 and 2 observed.

## Returns

Counts entries in a volume group. Returns zero if the volume or group is missing.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- volumeId: identifier of an existing volume
-- group: group from 0 to 2, groups 0 and 2 observed
print(GetVolumeGroupEntryCount(volumeId, group))
```
