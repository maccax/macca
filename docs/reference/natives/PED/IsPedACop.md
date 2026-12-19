---
name: IsPedACop
kind: native
category: PED
status: stable
confidence: strong
---

# IsPedACop

Checks whether the ped is classified as a police officer.

```lua
IsPedACop(ped: Ped): boolean
```

## Parameters

- `ped` (Ped): Character whose state or task is being inspected or changed.

## Returns

True for a ped classified as a police officer.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsPedACop(PlayerPedId()))
```
