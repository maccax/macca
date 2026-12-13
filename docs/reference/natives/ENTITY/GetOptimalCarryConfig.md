---
name: GetOptimalCarryConfig
kind: native
category: ENTITY
status: experimental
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

Client only.
