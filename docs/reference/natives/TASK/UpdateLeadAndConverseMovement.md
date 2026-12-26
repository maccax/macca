---
name: UpdateLeadAndConverseMovement
kind: native
category: TASK
status: experimental
confidence: strong
---

# UpdateLeadAndConverseMovement

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Updates movement and target settings for an active lead and converse task.

```lua
UpdateLeadAndConverseMovement(ped: Ped, leadData: bytes[128], enabled: boolean): void
```

## Parameters

- `ped` (Ped): Current ped handle.
- `leadData` (bytes[128]): Movement descriptor copied by value. A sixteen-byte entity handle starts at byte 68. Layout only partly known.
- `enabled` (boolean): True to enable, false to disable.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
UpdateLeadAndConverseMovement(ped, leadData, enabled)
```
