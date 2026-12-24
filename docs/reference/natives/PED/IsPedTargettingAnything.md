---
name: IsPedTargettingAnything
kind: native
category: PED
status: experimental
confidence: strong
---

# IsPedTargettingAnything

Checks if the ped has an active target.

```lua
IsPedTargettingAnything(ped: Ped): boolean
```

## Parameters

- `ped` (Ped): Current ped handle.

## Returns

Checks if the ped has an active target.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
print(IsPedTargettingAnything(PlayerPedId()))
```
