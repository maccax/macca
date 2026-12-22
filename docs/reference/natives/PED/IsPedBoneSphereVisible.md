---
name: IsPedBoneSphereVisible
kind: native
category: PED
status: experimental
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

Checks a sphere centered on a ped bone for visibility. A missing bone returns false.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
IsPedBoneSphereVisible(ped, boneId, size)
```
