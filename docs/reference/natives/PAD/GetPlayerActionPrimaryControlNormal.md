---
name: GetPlayerActionPrimaryControlNormal
kind: native
category: PAD
status: stable
confidence: strong
---

# GetPlayerActionPrimaryControlNormal

Reads the normalized input of the action's own control. Returns zero if unavailable.

```lua
GetPlayerActionPrimaryControlNormal(actionId: integer): number
```

## Parameters

- `actionId` (integer): Player action ID in the current context.

## Returns

The normalized input value of the action's own control, or 0 if unavailable.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetPlayerActionPrimaryControlNormal(0))
```
