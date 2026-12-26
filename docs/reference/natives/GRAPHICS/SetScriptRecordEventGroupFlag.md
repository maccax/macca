---
name: SetScriptRecordEventGroupFlag
kind: native
category: GRAPHICS
status: stable
confidence: strong
---

# SetScriptRecordEventGroupFlag

Sets a record flag and forwards supported selectors to the associated event group.

```lua
SetScriptRecordEventGroupFlag(recordId: uint32, selector: uint32, enabled: boolean): void
```

## Parameters

- `recordId` (uint32): Identifier of an existing script record.
- `selector` (uint32): Selector from 1 to 5 forwarded to the group.
- `enabled` (boolean): True to enable, false to disable.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetScriptRecordEventGroupFlag(0, 0, true)
```
