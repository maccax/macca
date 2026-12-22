---
name: GetEntityOrphanMode
kind: function
category: ENTITY
status: stable
confidence: verified
---

# GetEntityOrphanMode

Gives what becomes of an entity when no one is left to simulate it.

```lua
GetEntityOrphanMode(entity: Entity): integer
```

## Parameters

- `entity` (Entity): A ped, a vehicle or an object.

## Returns

The mode, 0 to 2.

## Notes

Server only.

## Example

```lua
print(GetEntityOrphanMode(entity))
```

See also: SetEntityOrphanMode
