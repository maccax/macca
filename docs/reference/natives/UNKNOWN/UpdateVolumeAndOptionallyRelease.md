---
name: UpdateVolumeAndOptionallyRelease
kind: native
category: UNKNOWN
status: stable
confidence: strong
---

# UpdateVolumeAndOptionallyRelease

Processes an existing volume and can then release it. Returns whether the volume was found.

```lua
UpdateVolumeAndOptionallyRelease(volumeId: integer, release: boolean): boolean
```

## Parameters

- `volumeId` (integer): Identifier of the volume to process.
- `release` (boolean): True also requests release.

## Returns

The outcome of the test described here.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- zone: the number CreateVolumeByHash gave.
print(UpdateVolumeAndOptionallyRelease(zone, true))
```
