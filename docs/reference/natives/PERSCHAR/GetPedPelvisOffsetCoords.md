---
name: GetPedPelvisOffsetCoords
kind: native
category: PERSCHAR
status: stable
confidence: strong
---

# GetPedPelvisOffsetCoords

Returns a point offset horizontally from the pelvis. Zero offset gives its position when the bone exists.

```lua
GetPedPelvisOffsetCoords(ped: Ped, pelvisOffset: number): vector3
```

## Parameters

- `ped` (Ped): Current ped handle.
- `pelvisOffset` (number): Signed horizontal offset along the projected local pelvis axis.

## Returns

Returns a point offset horizontally from the pelvis. Zero offset gives its position when the bone exists.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetPedPelvisOffsetCoords(PlayerPedId(), 1.0))
```
