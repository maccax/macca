---
name: SetEntityFullyLooted
kind: native
category: ENTITY
status: experimental
confidence: probable
---

# SetEntityFullyLooted

Sets or clears the entity's fully looted state.

```lua
SetEntityFullyLooted(entity: Entity, looted: boolean): void
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.
- `looted` (boolean): True marks the entity fully looted. False clears the mark.

## Returns

No return value.

## Notes

Experimental client call.
