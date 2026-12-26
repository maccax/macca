---
name: SetScriptRecordEventGroupFlag
kind: native
category: GRAPHICS
status: experimental
confidence: strong
---

# SetScriptRecordEventGroupFlag

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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

Client only. Read in the game, not tried yet.

## Example

```lua
-- recordId: identifier of an existing script record
-- selector: selector from 1 to 5 forwarded to the group
SetScriptRecordEventGroupFlag(recordId, selector, true)
```
