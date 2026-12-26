---
name: ActivateScriptRecordSettings
kind: native
category: UNKNOWN
status: stable
confidence: strong
---

# ActivateScriptRecordSettings

Activates settings for an existing record. No new notification is sent if they are already active.

```lua
ActivateScriptRecordSettings(recordId: uint32): void
```

## Parameters

- `recordId` (uint32): Identifier of an existing script record.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ActivateScriptRecordSettings(0)
```
