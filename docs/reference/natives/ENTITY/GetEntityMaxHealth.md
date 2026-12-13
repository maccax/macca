---
name: GetEntityMaxHealth
kind: native
category: ENTITY
status: stable
confidence: verified
---

# GetEntityMaxHealth

Returns the maximum health of the entity in hit points.

```lua
GetEntityMaxHealth(entity: Entity): integer
```

## Parameters

- `entity` (Entity): World entity to inspect or modify.

## Returns

The maximum health of the entity in hit points.

## Notes

Client only.

## Example

```lua
print(GetEntityMaxHealth(PlayerPedId()))
```

See also: RestorePedHealth, SetEntityHealth
