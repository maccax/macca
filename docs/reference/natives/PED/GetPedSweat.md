---
name: GetPedSweat
kind: native
category: PED
status: stable
confidence: strong
---

# GetPedSweat

Reads the stored sweat value, or zero if unavailable.

```lua
GetPedSweat(ped: Ped): number
```

## Parameters

- `ped` (Ped): Current ped handle.

## Returns

Reads the stored sweat value, or zero if unavailable.

## Notes

Client only. Checked in game on 21/12/2026: 60 after SetPedSweat(ped, 60.0). A player at rest reads between 0.1 and 0.4.

## Example

```lua
print(GetPedSweat(PlayerPedId()))
```
