---
name: SelectStatReference
kind: native
category: SHAPETEST
status: stable
confidence: strong
---

# SelectStatReference

Selects the stat reference matching the supplied key.

```lua
SelectStatReference(key: Hash): void
```

## Parameters

- `key` (Hash): 32-bit lookup key.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SelectStatReference(key)
```
