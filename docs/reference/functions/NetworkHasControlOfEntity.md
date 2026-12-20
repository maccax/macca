---
name: NetworkHasControlOfEntity
kind: function
category: NETWORK
status: stable
confidence: verified
---

# NetworkHasControlOfEntity

Tells whether your game simulates an entity.

```lua
NetworkHasControlOfEntity(entity: Entity): boolean
```

## Parameters

- `entity` (Entity): The entity.

## Returns

true when it is simulated here.

## Notes

Client only. true for yourself, the vehicle you drive, the traffic your game makes, and what only exists in your game. Changes to the copy of an entity another player simulates do not last: call the native from the server instead. The function of the previous game, done with the natives of the game. Seen in game on 20/12/2026.

## Example

```lua
if NetworkHasControlOfEntity(vehicle) then SetVehicleFixed(vehicle) end
```

See also: NetworkRequestControlOfEntity, NetworkGetEntityOwner
