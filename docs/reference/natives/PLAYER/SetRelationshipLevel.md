---
name: SetRelationshipLevel
kind: native
category: PLAYER
status: stable
confidence: strong
---

# SetRelationshipLevel

Sets the protagonists' relationship score within its active floor and ceiling, up to 100 points. The score can be locked by story state.

```lua
SetRelationshipLevel(bondPoints: integer, reasonHash: Hash): void
```

## Parameters

- `bondPoints` (integer): Requested relationship points. The active bounds normally start at 0 and 100.
- `reasonHash` (Hash): Reason attached to the change. Zero selects the default reason, 0xC401B1A5.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetRelationshipLevel(0, reasonHash)
```

See also: FlowFlag, GetRelationshipStatInt, SetRelationshipState, Breakdown, GetRelationshipState, GetRelationshipValue, ClearRelationshipLowerBound, ClearRelationshipUpperBound, SetRelationshipLowerBound, SetRelationshipUpperBound
