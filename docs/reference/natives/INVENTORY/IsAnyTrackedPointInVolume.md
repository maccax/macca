---
name: IsAnyTrackedPointInVolume
kind: native
category: INVENTORY
status: stable
confidence: verified
---

# IsAnyTrackedPointInVolume

Checks for a tracked point inside the volume. The search can be limited to the local player and can skip the second list. The source of the points is unknown.

```lua
IsAnyTrackedPointInVolume(volumeId: integer, restrictToPlayer: boolean, skipSecondList: boolean): boolean
```

## Parameters

- `volumeId` (integer): Existing volume ID.
- `restrictToPlayer` (boolean): True restricts points to the local player ped. False allows all tracked points.
- `skipSecondList` (boolean): True skips the second list of points.

## Returns

True if at least one tracked point in the selected search scope lies inside the volume.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- zone: the number CreateVolumeByHash gave.
print(IsAnyTrackedPointInVolume(zone, true, true))
```
