---
name: SetEventGroupEntryPositionOverride
kind: native
category: SCRIPT
status: stable
confidence: strong
---

# SetEventGroupEntryPositionOverride

Overrides the position of an event group entry. A zero vector restores its original position.

```lua
SetEventGroupEntryPositionOverride(packedId: int64, position: vector3): void
```

## Parameters

- `packedId` (int64): Group identifier in the low 32 bits and entry index in the high 32 bits.
- `position` (vector3): World position along the three axes.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetEventGroupEntryPositionOverride(0, GetEntityCoords(PlayerPedId()))
```
