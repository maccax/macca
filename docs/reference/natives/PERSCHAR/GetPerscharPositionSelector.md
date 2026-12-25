---
name: GetPerscharPositionSelector
kind: native
category: PERSCHAR
status: experimental
confidence: strong
---

# GetPerscharPositionSelector

Reads the persistent character's current position selector. Zero if the context is unavailable.

```lua
GetPerscharPositionSelector(perschar: Entity): integer
```

## Parameters

- `perschar` (Entity): Persistent character handle.

## Returns

Reads the persistent character's current position selector. Zero if the context is unavailable.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- perschar: persistent character handle
print(GetPerscharPositionSelector(perschar))
```
