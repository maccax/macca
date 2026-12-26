---
name: RemoveCharacterEffectRequestFromAll
kind: native
category: PERSCHAR
status: stable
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

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
RemoveCharacterEffectRequestFromAll(0, 0)
```
