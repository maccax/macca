---
name: UpdateLeadAndConverseSettings
kind: native
category: TASK
status: experimental
confidence: verified
---

# UpdateLeadAndConverseSettings

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Updates five lead and converse settings. Negative values leave the corresponding settings unchanged.

```lua
UpdateLeadAndConverseSettings(ped: Ped, leadFirst: number, leadSecond: number, leadThird: number, leadFourth: number, leadFifth: number): void
```

## Parameters

- `ped` (Ped): Current ped handle.
- `leadFirst` (number): First setting. A negative value keeps the current setting.
- `leadSecond` (number): Second setting, applied to two linked parameters. Negative values are ignored.
- `leadThird` (number): Third setting accepted from zero through pi. Angular use not confirmed yet.
- `leadFourth` (number): Fourth setting. Negative values are ignored.
- `leadFifth` (number): Fifth setting. Negative values are ignored.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
UpdateLeadAndConverseSettings(ped, leadFirst, leadSecond, leadThird, leadFourth, leadFifth)
```
