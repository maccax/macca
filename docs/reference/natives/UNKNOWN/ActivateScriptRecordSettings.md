---
name: ActivateScriptRecordSettings
kind: native
category: UNKNOWN
status: experimental
confidence: strong
---

# ActivateScriptRecordSettings

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Activates settings for an existing record. No new notification is sent if they are already active.

```lua
ActivateScriptRecordSettings(recordId: uint32): void
```

## Parameters

- `recordId` (uint32): Identifier of an existing script record.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- recordId: identifier of an existing script record
ActivateScriptRecordSettings(recordId)
```
