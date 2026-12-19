---
name: UnpinInterior
kind: native
category: INTERIOR
status: stable
confidence: strong
---

# UnpinInterior

Releases a script's interior streaming pin.

```lua
UnpinInterior(interior: integer): void
```

## Parameters

- `interior` (integer): Identifier returned by an interior lookup.

## Returns

No direct return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
UnpinInterior(0)
```

See also: PinInteriorInMemory
