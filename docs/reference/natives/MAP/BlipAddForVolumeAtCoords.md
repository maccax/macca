---
name: BlipAddForVolumeAtCoords
kind: native
category: MAP
status: stable
confidence: verified
---

# BlipAddForVolumeAtCoords

Creates a volume blip at the requested position and returns its ID.

```lua
BlipAddForVolumeAtCoords(styleHash: Hash, volumeId: integer, position: vector3, firstOption: boolean = false, secondOption: boolean = false): integer
```

## Parameters

- `styleHash` (Hash): Blip style hash.
- `volumeId` (integer): Existing volume ID.
- `position` (vector3): World point to check.
- `firstOption` (boolean): First option, effect not confirmed yet.
- `secondOption` (boolean): Second option, effect not confirmed yet.

## Returns

Creates a volume blip at the requested position and returns its ID.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- zone: the number CreateVolumeByHash gave.
print(BlipAddForVolumeAtCoords(styleHash, zone, GetEntityCoords(PlayerPedId()), true, true))
```
