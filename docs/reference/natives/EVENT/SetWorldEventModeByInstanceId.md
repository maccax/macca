---
name: SetWorldEventModeByInstanceId
kind: native
category: EVENT
status: stable
confidence: strong
---

# SetWorldEventModeByInstanceId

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

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetWorldEventModeByInstanceId(0, 0)
```
