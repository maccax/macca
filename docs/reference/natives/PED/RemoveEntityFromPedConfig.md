---
name: RemoveEntityFromPedConfig
kind: native
category: PED
status: stable
confidence: strong
---

# RemoveEntityFromPedConfig

Removes an entity from the ped configuration.

```lua
RemoveEntityFromPedConfig(ped: Ped, entity: Entity): void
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
RemoveEntityFromPedConfig(guard, PlayerPedId())
```
