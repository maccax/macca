---
name: SetEntityTargetingOptions
kind: native
category: ENTITY
status: stable
confidence: strong
---

# SetEntityTargetingOptions

Applies a switch and a mask to an entity. Bits 2 through 5 select additional processing paths.

```lua
SetEntityTargetingOptions(entity: Entity, enabled: boolean, flags: uint32): void
```

## Parameters

- `entity` (Entity): Entity to resolve.
- `enabled` (boolean): Switch passed to the operation, exact effect not confirmed yet.
- `flags` (uint32): Targeting mask, bits two through five select additional processing.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetEntityTargetingOptions(PlayerPedId(), true, 0)
```
