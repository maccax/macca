---
name: RemoveCharacterEffectRequest
kind: native
category: PLAYER
status: stable
confidence: verified
---

# RemoveCharacterEffectRequest

Removes one request from the current context. Other requests for the same effect stay active.

```lua
RemoveCharacterEffectRequest(characterHash: Hash, effectType: integer, requestKey: integer): void
```

## Parameters

- `characterHash` (Hash): Registered persistent character hash.
- `effectType` (integer): Use 0 through 8. Use 0 to freeze position, 1 for invincibility, 2 to disable collisions and 3 for invisibility. Values 4 and 5 disable the respective abilities and 7 makes others ignore the player. Avoid 6 and 8.
- `requestKey` (integer): Keep this ID in the same execution context until removal.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
RemoveCharacterEffectRequest(characterHash, 0, 0)
```
