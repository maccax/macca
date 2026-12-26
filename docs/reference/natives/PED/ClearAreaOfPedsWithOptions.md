---
name: ClearAreaOfPedsWithOptions
kind: native
category: PED
status: experimental
confidence: strong
---

# ClearAreaOfPedsWithOptions

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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

Client only. Read in the game, not tried yet.

## Example

```lua
ClearAreaOfPedsWithOptions(GetEntityCoords(PlayerPedId()), 1.0, true, true, true)
```
