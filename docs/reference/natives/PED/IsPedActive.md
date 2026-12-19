---
name: IsPedActive
kind: native
category: PED
status: stable
confidence: strong
---

# IsPedActive

Tests whether the ped is active under the selected set of activity checks.

```lua
IsPedActive(ped: Ped, activityFlags: uint32): boolean
```

## Parameters

- `ped` (Ped): Character whose state or task is being inspected or changed.
- `activityFlags` (uint32): Mask selecting activity checks. Bits 0, 1, 2 and 10 affect the predicate. One known mask is 1026.

## Returns

True when the requested ped activity filters pass.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsPedActive(PlayerPedId(), 0))
```
