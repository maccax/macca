---
name: AddTextComponentFloat
kind: function
category: HUD
status: stable
confidence: strong
---

# AddTextComponentFloat

Adds a number to the text being made.

```lua
AddTextComponentFloat(number: number, decimals?: integer): void
```

## Parameters

- `number` (number): A number.
- `decimals` (integer): Digits after the point, 2 by default.

## Returns

No return value.

## Notes

Client only. From macca-compat.dll, for converted scripts: the game has nothing for it. Built from natives that work in game; not tried on its own.

## Example

```lua
AddTextComponentFloat(3.14159, 2)
```

See also: AddTextComponentInteger
