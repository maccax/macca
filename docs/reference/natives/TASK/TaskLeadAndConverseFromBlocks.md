---
name: TaskLeadAndConverseFromBlocks
kind: native
category: TASK
status: experimental
confidence: verified
---

# TaskLeadAndConverseFromBlocks

Starts a lead and converse task from two parameter blocks.

```lua
TaskLeadAndConverseFromBlocks(ped: Ped, targetPed: Ped, leadData: bytes[128], talkData: bytes[24]): void
```

## Parameters

- `ped` (Ped): Current ped handle.
- `targetPed` (Ped): A different live target ped.
- `leadData` (bytes[128]): Movement descriptor copied by value. A sixteen-byte entity handle starts at byte 68. Layout only partly known.
- `talkData` (bytes[24]): Five floats followed by an option at byte 20. Conversation settings are not confirmed yet.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
TaskLeadAndConverseFromBlocks(ped, targetPed, leadData, talkData)
```
