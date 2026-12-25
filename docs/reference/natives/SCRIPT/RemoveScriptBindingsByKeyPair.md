---
name: RemoveScriptBindingsByKeyPair
kind: native
category: SCRIPT
status: experimental
confidence: strong
---

# RemoveScriptBindingsByKeyPair

Removes bindings matching the supplied pair of keys.

```lua
RemoveScriptBindingsByKeyPair(firstKey: integer, secondKey: integer): void
```

## Parameters

- `firstKey` (integer): First association key.
- `secondKey` (integer): Second key of the same association.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- firstKey: first association key
-- secondKey: second key of the same association
RemoveScriptBindingsByKeyPair(firstKey, secondKey)
```
