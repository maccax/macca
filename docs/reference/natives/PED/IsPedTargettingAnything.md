---
name: IsPedTargettingAnything
kind: native
category: PED
status: experimental
confidence: strong
---

# IsPedTargettingAnything

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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
