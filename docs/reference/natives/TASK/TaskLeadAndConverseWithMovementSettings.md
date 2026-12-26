---
name: TaskLeadAndConverseWithMovementSettings
kind: native
category: TASK
status: experimental
confidence: strong
---

# TaskLeadAndConverseWithMovementSettings

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Asks the ped to lead a partner in conversation with optional movement settings.

```lua
TaskLeadAndConverseWithMovementSettings(ped: Ped, targetPed: Ped, leadData: bytes[128], talkData: bytes[24], motionSettings: int64): void
```

## Parameters

- `ped` (Ped): Current ped handle.
- `targetPed` (Ped): A different live target ped.
- `leadData` (bytes[128]): Movement descriptor copied by value. A sixteen-byte entity handle starts at byte 68. Layout only partly known.
- `talkData` (bytes[24]): Five floats followed by an option at byte 20. Conversation settings are not confirmed yet.
- `motionSettings` (int64): Optional managed movement object. Value, mode and selector start at byte 8.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
TaskLeadAndConverseWithMovementSettings(ped, targetPed, leadData, talkData, motionSettings)
```
