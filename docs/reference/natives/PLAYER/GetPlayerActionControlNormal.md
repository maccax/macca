---
name: GetPlayerActionControlNormal
kind: native
category: PLAYER
status: stable
confidence: verified
---

# GetPlayerActionControlNormal

Reads the normalized control value for an action. Returns zero when the control is missing.

```lua
GetPlayerActionControlNormal(actionId: integer, actionControl: Hash): number
```

## Parameters

- `actionId` (integer): Player action ID.
- `actionControl` (Hash): Nonzero control key to look up in the action.

## Returns

Reads the normalized control value for an action. Returns zero when the control is missing.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetPlayerActionControlNormal(0, actionControl))
```
