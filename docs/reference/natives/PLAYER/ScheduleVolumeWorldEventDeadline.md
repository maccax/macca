---
name: ScheduleVolumeWorldEventDeadline
kind: native
category: PLAYER
status: experimental
confidence: verified
---

# ScheduleVolumeWorldEventDeadline

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Records a deadline for an event volume. A volume delay takes precedence over the definition and then the rule.

```lua
ScheduleVolumeWorldEventDeadline(volumeId: integer, delayRule: uint32): void
```

## Parameters

- `volumeId` (integer): Existing volume ID.
- `delayRule` (uint32): Rule key used if the volume and definition delays are zero.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
ScheduleVolumeWorldEventDeadline(volumeId, delayRule)
```
