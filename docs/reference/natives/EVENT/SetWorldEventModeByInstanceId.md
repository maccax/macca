---
name: SetWorldEventModeByInstanceId
kind: native
category: EVENT
status: experimental
confidence: strong
---

# SetWorldEventModeByInstanceId

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Applies a mode to a world event using its instance ID.

```lua
SetWorldEventModeByInstanceId(instanceId: integer, mode: integer): void
```

## Parameters

- `instanceId` (integer): Compact ID of the live instance.
- `mode` (integer): Mode accepted by this event, including observed value 13.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- instanceId: compact ID of the live instance
-- mode: mode accepted by this event, including observed value 13
SetWorldEventModeByInstanceId(instanceId, mode)
```
