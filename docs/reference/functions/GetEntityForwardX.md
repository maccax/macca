---
name: GetEntityForwardX
kind: function
category: ENTITY
status: stable
confidence: verified
---

# GetEntityForwardX

Gives the x of the direction an entity faces, flat.

```lua
GetEntityForwardX(entity: Entity): number
```

## Parameters

- `entity` (Entity): The entity.

## Returns

From -1 to 1.

## Notes

Client only. The function of the previous game, done with the natives of the game. Seen in game on 20/12/2026.

## Example

```lua
print(GetEntityForwardX(PlayerPedId()))
```

See also: GetEntityForwardVector
