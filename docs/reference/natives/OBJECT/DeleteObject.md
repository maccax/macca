---
name: DeleteObject
kind: native
category: OBJECT
status: stable
confidence: verified
---

# DeleteObject

Removes an object from the world.

```lua
DeleteObject(object: Object): void
```

## Parameters

- `object` (Object): The object to remove.

## Returns

No return value.

## Notes

Client and server. Seen in game on 24/12/2026. DeleteEntity does the same for a ped, a vehicle or an object. The number no longer works afterwards. On the server: the same as DeleteEntity.

## Example

```lua
local cone = CreateObject('prop_am_roadcone_01a', GetEntityCoords(PlayerPedId()) + vector3(0.0, 2.0, 0.0))
Wait(5000)
DeleteObject(cone)
```

See also: DeleteEntity, DoesEntityExist
