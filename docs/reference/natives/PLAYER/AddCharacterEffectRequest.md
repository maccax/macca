---
name: AddCharacterEffectRequest
kind: native
category: PLAYER
status: experimental
confidence: verified
---

# AddCharacterEffectRequest

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Adds an effect request for a persistent character. Each distinct request can keep the effect active.

```lua
AddCharacterEffectRequest(characterHash: Hash, effectType: integer, requestKey: integer): void
```

## Parameters

- `characterHash` (Hash): Registered persistent character hash.
- `effectType` (integer): Use 0 through 8. Use 0 to freeze position, 1 for invincibility, 2 to disable collisions and 3 for invisibility. Values 4 and 5 disable the respective abilities and 7 makes others ignore the player. Avoid 6 and 8.
- `requestKey` (integer): Keep this ID in the same execution context until removal.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
AddCharacterEffectRequest(characterHash, effectType, requestKey)
```
