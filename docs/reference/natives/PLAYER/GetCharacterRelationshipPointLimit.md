---
name: GetCharacterRelationshipPointLimit
kind: native
category: PLAYER
status: experimental
confidence: strong
---

# GetCharacterRelationshipPointLimit

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Returns the calculated cap for individual relationship points. Returns zero outside state 2.

```lua
GetCharacterRelationshipPointLimit(): integer
```

## Returns

Returns the calculated cap for individual relationship points. Returns zero outside state 2.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
GetCharacterRelationshipPointLimit()
```
