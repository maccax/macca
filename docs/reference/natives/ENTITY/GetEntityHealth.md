---
name: GetEntityHealth
kind: native
category: ENTITY
status: stable
confidence: verified
---

# GetEntityHealth

Returns the entity's current health in hit points.

```lua
GetEntityHealth(entity: Entity): integer
```

## Parameters

- `entity` (Entity): World entity to inspect or modify.

## Returns

The entity's current health in hit points.

## Notes

Client only.

## Example

```lua
print(GetEntityHealth(PlayerPedId()))
```

See also: SetEntityHealth, RestorePedHealth
