---
name: IsFireInVolume
kind: native
category: FIRE
status: stable
confidence: verified
---

# IsFireInVolume

Checks whether the volume contains an active fire. The option applies an extra filter.

```lua
IsFireInVolume(volumeId: integer, strict: boolean): boolean
```

## Parameters

- `volumeId` (integer): Existing volume ID.
- `strict` (boolean): True to exclude an extra category of active fires, false to include them all.

## Returns

Checks whether the volume contains an active fire. The option applies an extra filter.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- zone: the number CreateVolumeByHash gave.
print(IsFireInVolume(zone, true))
```
