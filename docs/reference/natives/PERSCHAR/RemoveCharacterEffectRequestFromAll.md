---
name: RemoveCharacterEffectRequestFromAll
kind: native
category: PERSCHAR
status: experimental
confidence: strong
---

# RemoveCharacterEffectRequestFromAll

Removes a matching effect request across registered characters.

```lua
RemoveCharacterEffectRequestFromAll(effectType: integer, requestKey: integer): void
```

## Parameters

- `effectType` (integer): Effect type used on addition.
- `requestKey` (integer): Shared request key to remove.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- effectType: effect type used on addition
-- requestKey: shared request key to remove
RemoveCharacterEffectRequestFromAll(effectType, requestKey)
```
