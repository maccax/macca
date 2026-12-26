---
name: GetPedHealthState
kind: native
category: PED
status: stable
confidence: strong
---

# GetPedHealthState

Returns the health severity level from 0 to 6. A missing ped also returns 6.

```lua
GetPedHealthState(ped: Ped): integer
```

## Parameters

- `ped` (Ped): Ped in the world.

## Returns

The health severity level from 0 to 6, with 6 also indicating a missing ped.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetPedHealthState(PlayerPedId()))
```
