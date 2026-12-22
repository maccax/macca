---
name: ResetPedBrawlingStyle
kind: native
category: PED
status: stable
confidence: verified
---

# ResetPedBrawlingStyle

Restores the ped's default brawling style.

```lua
ResetPedBrawlingStyle(ped: Ped): void
```

## Parameters

- `ped` (Ped): Current ped handle.

## Returns

No return value.

## Notes

Client only. Checked in game on 21/12/2026: the brawling style goes back to what it was before SetPedBrawlingStyle.

## Example

```lua
ResetPedBrawlingStyle(PlayerPedId())
```
