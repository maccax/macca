---
name: SetEntityLightsEnabled
kind: native
category: ENTITY
status: stable
confidence: strong
---

# SetEntityLightsEnabled

Turns the entity's lights on or off.

```lua
SetEntityLightsEnabled(entity: Entity, enabled: boolean): void
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.
- `enabled` (boolean): True enables the behaviour described here. False clears it. Observed values (1, 0).

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetEntityLightsEnabled(PlayerPedId(), true)
```
