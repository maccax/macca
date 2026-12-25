---
name: GetPedHealthState
kind: native
category: PED
status: experimental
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

Returns the health severity level from 0 to 6. A missing ped also returns 6.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
print(GetPedHealthState(PlayerPedId()))
```
