---
name: HasPerscharPositionContext
kind: native
category: PERSCHAR
status: experimental
confidence: strong
---

# HasPerscharPositionContext

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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
