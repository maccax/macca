---
name: SetCharacterRelationshipPoints
kind: native
category: PLAYER
status: experimental
confidence: strong
---

# SetCharacterRelationshipPoints

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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

Client only. Read in the game, not tried yet.

## Example

```lua
SetCharacterRelationshipPoints(partnerHash, bondPoints)
```
