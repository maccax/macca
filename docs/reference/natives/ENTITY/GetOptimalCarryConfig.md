---
name: GetOptimalCarryConfig
kind: native
category: ENTITY
status: stable
confidence: strong
---

# GetOptimalCarryConfig

Returns the carry configuration identifier for the selected slot, or zero if unavailable.

```lua
GetOptimalCarryConfig(entity: Entity, carrySlot: integer): integer
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.
- `carrySlot` (integer): Carry configuration slot from 0 through 2.

## Returns

The carry configuration identifier for the selected slot, or zero if unavailable.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetOptimalCarryConfig(PlayerPedId(), 0))
```
