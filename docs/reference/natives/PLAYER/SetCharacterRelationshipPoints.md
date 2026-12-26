---
name: SetCharacterRelationshipPoints
kind: native
category: PLAYER
status: stable
confidence: strong
---

# SetCharacterRelationshipPoints

Sets individual points for Jason or Lucia without directly changing the shared score. Ignores other keys.

```lua
SetCharacterRelationshipPoints(partnerHash: Hash, bondPoints: integer): void
```

## Parameters

- `partnerHash` (Hash): Hash of the character whose relationship points should change.
- `bondPoints` (integer): Requested points, limited to the range from zero to the calculated cap.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetCharacterRelationshipPoints(partnerHash, 0)
```
