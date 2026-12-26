---
name: RemoveAntiGriefVolume
kind: native
category: VEHICLE
status: stable
confidence: verified
---

# RemoveAntiGriefVolume

Removes the volume from the local player's protection list. Does nothing if the ID is absent.

```lua
RemoveAntiGriefVolume(volumeId: integer): void
```

## Parameters

- `volumeId` (integer): ID returned by CreateAntiGriefVolume.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
RemoveAntiGriefVolume(0)
```
