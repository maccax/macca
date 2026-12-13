---
name: GetEntityProofs
kind: native
category: ENTITY
status: experimental
confidence: strong
---

# GetEntityProofs

Returns the current damage protection bitmask.

```lua
GetEntityProofs(entity: Entity): uint32
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.

## Returns

The current damage protection bitmask.

## Notes

Client only.

See also: SetEntityProofs
