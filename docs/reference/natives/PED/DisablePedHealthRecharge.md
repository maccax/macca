---
name: DisablePedHealthRecharge
kind: native
category: PED
status: stable
confidence: strong
---

# DisablePedHealthRecharge

Disables health recovery for the ped.

```lua
DisablePedHealthRecharge(ped: Ped): void
```

## Parameters

- `ped` (Ped): Current ped handle.

## Returns

No return value.

## Notes

Client only. Checked in game on 21/12/2026: the player's health no longer comes back (52 after 9 s, as before).

## Example

```lua
DisablePedHealthRecharge(PlayerPedId())
```
