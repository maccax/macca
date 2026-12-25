---
name: HasPerscharPositionContext
kind: native
category: PERSCHAR
status: experimental
confidence: strong
---

# HasPerscharPositionContext

Checks whether the persistent character's position context is available.

```lua
HasPerscharPositionContext(perschar: Entity): boolean
```

## Parameters

- `perschar` (Entity): Persistent character handle.

## Returns

Checks whether the persistent character's position context is available.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- perschar: persistent character handle
print(HasPerscharPositionContext(perschar))
```
