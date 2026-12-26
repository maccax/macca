---
name: UpdateLeadAndConverseSettings
kind: native
category: TASK
status: stable
confidence: verified
---

# UpdateLeadAndConverseSettings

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

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
UpdateLeadAndConverseSettings(PlayerPedId(), 1.0, 1.0, 1.0, 1.0, 1.0)
```
