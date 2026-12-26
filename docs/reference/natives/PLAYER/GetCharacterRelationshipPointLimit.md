---
name: GetCharacterRelationshipPointLimit
kind: native
category: PLAYER
status: stable
confidence: strong
---

# GetCharacterRelationshipPointLimit

Returns the calculated cap for individual relationship points. Returns zero outside state 2.

```lua
GetCharacterRelationshipPointLimit(): integer
```

## Returns

The calculated individual relationship point cap, or 0 outside state 2.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetCharacterRelationshipPointLimit())
```
