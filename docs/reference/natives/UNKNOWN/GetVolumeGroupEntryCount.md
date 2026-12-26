---
name: GetVolumeGroupEntryCount
kind: native
category: UNKNOWN
status: stable
confidence: strong
---

# GetVolumeGroupEntryCount

Counts entries in a volume group. Returns zero if the volume or group is missing.

```lua
GetVolumeGroupEntryCount(volumeId: integer, group: integer): integer
```

## Parameters

- `volumeId` (integer): Identifier of an existing volume.
- `group` (integer): Group from 0 to 2, groups 0 and 2 observed.

## Returns

The volume group's entry count, or 0 if the volume or group is missing.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetVolumeGroupEntryCount(0, 0))
```
