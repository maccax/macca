---
name: ResetEntityAlpha
kind: native
category: ENTITY
status: stable
confidence: strong
---

# ResetEntityAlpha

Restores the entity's default opacity.

```lua
ResetEntityAlpha(entity: Entity): void
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.

## Returns

No return value.

## Notes

Client only. A ped made by CreatePed can start fully transparent (alpha 0): reset it after creation. It does not make a new vehicle appear any sooner: that takes about one second whatever you call (twelve cars filmed in game on 25/12/2026).

## Example

```lua
local ped = CreatePed(4, GetEntityModel(PlayerPedId()), -6723.4, 2208.4, 18.6, 140.0, false, false)
ResetEntityAlpha(ped)
```

See also: SetEntityAlpha
