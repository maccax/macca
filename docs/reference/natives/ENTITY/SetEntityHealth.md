---
name: SetEntityHealth
kind: native
category: ENTITY
status: stable
confidence: verified
---

# SetEntityHealth

Sets an entity’s health in hit points.

```lua
SetEntityHealth(entity: Entity, health: integer, sourceEntity: Entity, optionA: boolean, optionB: boolean): void
```

## Parameters

- `entity` (Entity): World entity to inspect or modify.
- `health` (integer): Nonnegative hit points. The ped’s maximum health can limit the value applied.
- `sourceEntity` (Entity): Presumed source of the health change. The attribution rules are unknown.
- `optionA` (boolean): Additional option. Its gameplay effect remains unknown.
- `optionB` (boolean): Additional option. Its gameplay effect remains unknown.

## Returns

No return value.

## Notes

Client only. A ped’s maximum health can cap the assigned value. The source and two final flags require further testing.

## Example

```lua
local function setHealth(ped, points)
    SetEntityHealth(ped, points, 0, false, false)
end
```

See also: GetEntityMaxHealth, GetEntityHealth
