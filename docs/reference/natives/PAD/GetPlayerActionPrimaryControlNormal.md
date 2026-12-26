---
name: GetPlayerActionPrimaryControlNormal
kind: native
category: PAD
status: experimental
confidence: strong
---

# GetPlayerActionPrimaryControlNormal

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Reads the normalized input of the action's own control. Returns zero if unavailable.

```lua
GetPlayerActionPrimaryControlNormal(actionId: integer): number
```

## Parameters

- `actionId` (integer): Player action ID in the current context.

## Returns

Reads the normalized input of the action's own control. Returns zero if unavailable.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- actionId: player action ID in the current context
print(GetPlayerActionPrimaryControlNormal(actionId))
```
