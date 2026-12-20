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

Client only. The function of the previous game, done with the natives of the game. Built from natives that work in game; not tried on its own.

## Example

```lua
AddTextComponentFloat(3.14159, 2)
```

See also: AddTextComponentInteger
