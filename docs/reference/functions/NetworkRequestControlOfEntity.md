---
name: NetworkRequestControlOfEntity
kind: function
category: NETWORK
status: stable
confidence: verified
---

# NetworkRequestControlOfEntity

Tells whether your game simulates an entity; it does not take it from another player.

```lua
NetworkRequestControlOfEntity(entity: Entity): boolean
```

## Parameters

- `entity` (Entity): The entity.

## Returns

The same as NetworkHasControlOfEntity.

## Notes

Client only. Who simulates an entity follows its driver and the nearest player. Never wait for it in a loop without a limit. The function of the previous game, done with the natives of the game. Seen in game on 20/12/2026.

## Example

```lua
if NetworkRequestControlOfEntity(vehicle) then DeleteEntity(vehicle) end
```

See also: NetworkHasControlOfEntity, DeleteEntity
