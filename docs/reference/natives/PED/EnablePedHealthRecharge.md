---
name: EnablePedHealthRecharge
kind: native
category: PED
status: stable
confidence: strong
---

# EnablePedHealthRecharge

Enables health recovery for the ped.

```lua
EnablePedHealthRecharge(ped: Ped): void
```

## Parameters

- `ped` (Ped): Current ped handle.

## Returns

No return value.

## Notes

Client only. Checked in game on 21/12/2026: the player's health comes back again (52 to 65 in 9 s).

## Example

```lua
EnablePedHealthRecharge(PlayerPedId())
```
