---
name: IsPedBoneSphereVisible
kind: native
category: PED
status: stable
confidence: strong
---

# IsPedBoneSphereVisible

Checks a sphere centered on a ped bone for visibility. A missing bone returns false.

```lua
IsPedBoneSphereVisible(ped: Ped, boneId: integer, size: number): boolean
```

## Parameters

- `ped` (Ped): Current ped handle.
- `boneId` (integer): ID of a bone present on the skeleton.
- `size` (number): Positive size multiplied by 0.1 to get the test radius.

## Returns

True if the bone exists and the sphere centered on it is visible.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsPedBoneSphereVisible(PlayerPedId(), 0, 1.0))
```
