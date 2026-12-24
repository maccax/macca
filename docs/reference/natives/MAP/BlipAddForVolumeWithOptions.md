---
name: BlipAddForVolumeWithOptions
kind: native
category: MAP
status: stable
confidence: strong
---

# BlipAddForVolumeWithOptions

Creates a blip for a volume with two options. Returns zero if the volume is missing.

```lua
BlipAddForVolumeWithOptions(styleHash: Hash, volumeId: integer, firstOption: boolean = false, secondOption: boolean = false): integer
```

## Parameters

- `styleHash` (Hash): Blip style key.
- `volumeId` (integer): Volume supplying the shape.
- `firstOption` (boolean): First creation option, both states observed.
- `secondOption` (boolean): Second option, false in observed uses.

## Returns

Signed 32-bit integer. Processes two map selectors and two flags and returns a signed value used around blips.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- zone: the number CreateVolumeByHash gave.
print(BlipAddForVolumeWithOptions(styleHash, zone, true, true))
```
