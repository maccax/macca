---
name: RemoveNavmeshBlockingObject
kind: native
category: PATH
status: stable
confidence: verified
---

# RemoveNavmeshBlockingObject

Removes an obstacle that characters walk around: they can cross the place again.

```lua
RemoveNavmeshBlockingObject(obstacle: integer): void
```

## Parameters

- `obstacle` (integer): The number AddNavmeshBlockingObject gave.

## Returns

No return value.

## Notes

Client only. Seen in game on 22/12/2026. The obstacle blocks the paths of the characters, not the player, and only shows in the way they walk; put a real object there too. Remove it yourself when your resource stops: the game keeps it otherwise.

## Example

```lua
local at = GetEntityCoords(PlayerPedId()) + vector3(0.0, 8.0, 0.0)
local barrier = AddNavmeshBlockingObject(at, vector3(4.0, 0.6, 2.0), 0.0, 7)
Wait(10000)
RemoveNavmeshBlockingObject(barrier)
```

See also: AddNavmeshBlockingObject, DoesNavmeshBlockingObjectExist, UpdateNavmeshBlockingObject
