---
name: SetScriptGroupEnabled
kind: native
category: SCRIPT
status: stable
confidence: strong
---

# SetScriptGroupEnabled

Selects the enable or disable path for a group record in the current script context.

```lua
SetScriptGroupEnabled(recordCode: uint32, enabled: boolean): void
```

## Parameters

- `recordCode` (uint32): Code identifying the requested record.
- `enabled` (boolean): Switch passed to the operation.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetScriptGroupEnabled(0, true)
```
