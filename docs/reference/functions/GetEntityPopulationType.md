---
name: GetEntityPopulationType
kind: function
category: ENTITY
status: stable
confidence: verified
---

# GetEntityPopulationType

Tells where an entity comes from.

```lua
GetEntityPopulationType(entity: Entity): integer
```

## Parameters

- `entity` (Entity): A ped, a vehicle or an object.

## Returns

7: created by a script. 5: the traffic and the passers-by. 0: a player, or no entity.

## Notes

Server only: on the client, this name is a native of the game, with its own codes.

## Example

```lua
for _, ped in ipairs(GetAllPeds()) do
    if GetEntityPopulationType(ped) == 7 then print(ped, GetEntityScript(ped)) end
end
```

See also: GetEntityScript, GetEntityPopulationType (native)
