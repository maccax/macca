---
name: AddEntityToPedConfig
kind: native
category: PED
status: stable
confidence: strong
---

# AddEntityToPedConfig

Adds an entity to the ped configuration. Its effect on reactions is not confirmed yet.

```lua
AddEntityToPedConfig(ped: Ped, entity: Entity): void
```

## Parameters

- `ped` (Ped): Ped in the world.
- `entity` (Entity): Entity in the world.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- guard: a ped of your script
AddEntityToPedConfig(guard, PlayerPedId())
```
