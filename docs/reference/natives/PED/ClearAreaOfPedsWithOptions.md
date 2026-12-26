---
name: ClearAreaOfPedsWithOptions
kind: native
category: PED
status: stable
confidence: strong
---

# ClearAreaOfPedsWithOptions

Requests cleanup of eligible peds near a point using three options.

```lua
ClearAreaOfPedsWithOptions(position: vector3, radius: number, optionA: boolean, optionB: boolean, optionC: boolean): void
```

## Parameters

- `position` (vector3): Reference position in world coordinates.
- `radius` (number): Positive cleanup radius.
- `optionA` (boolean): First selection option, true observed. Exact effect unknown.
- `optionB` (boolean): Second filter, false observed.
- `optionC` (boolean): Last filter, false observed.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ClearAreaOfPedsWithOptions(GetEntityCoords(PlayerPedId()), 1.0, true, true, true)
```
