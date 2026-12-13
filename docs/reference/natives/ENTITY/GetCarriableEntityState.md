---
name: GetCarriableEntityState
kind: native
category: ENTITY
status: experimental
confidence: strong
---

# GetCarriableEntityState

Returns the state code of the carriable entity, including code 6 in observed comparisons.

```lua
GetCarriableEntityState(entity: Entity): uint32
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.

## Returns

The state code of the carriable entity, including code 6 in observed comparisons.

## Notes

Client only. State codes include 0, 1, 3 and 6. Their full meanings are unconfirmed.
