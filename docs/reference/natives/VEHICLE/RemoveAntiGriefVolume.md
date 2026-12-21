---
name: RemoveAntiGriefVolume
kind: native
category: VEHICLE
status: experimental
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

Client only. Read in the game, not tried yet.

## Example

```lua
RemoveAntiGriefVolume(volumeId)
```
