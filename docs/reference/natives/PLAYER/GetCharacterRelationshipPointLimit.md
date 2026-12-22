---
name: GetCharacterRelationshipPointLimit
kind: native
category: PLAYER
status: experimental
confidence: strong
---

# GetCharacterRelationshipPointLimit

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
