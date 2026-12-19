---
name: ModifyVolumeLockLocation
kind: native
category: VOLUME
status: stable
confidence: strong
---

# ModifyVolumeLockLocation

Changes the location associated with a volume lock.

```lua
ModifyVolumeLockLocation(lockRequest: integer, position: vector3): void
```

## Parameters

- `lockRequest` (integer): Identifier returned for a request to lock a volume.
- `position` (vector3): World-space location as x, y and z in world distance units.

## Returns

No direct return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ModifyVolumeLockLocation(0, GetEntityCoords(PlayerPedId()))
```
