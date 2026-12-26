---
name: SetEventGroupEntryPositionOverride
kind: native
category: SCRIPT
status: experimental
confidence: strong
---

# SetEventGroupEntryPositionOverride

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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

Client only. Read in the game, not tried yet.

## Example

```lua
-- packedId: group identifier in the low 32 bits and entry index in the high 32 bits
SetEventGroupEntryPositionOverride(packedId, GetEntityCoords(PlayerPedId()))
```
