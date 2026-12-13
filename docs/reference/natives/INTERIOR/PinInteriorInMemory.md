---
name: PinInteriorInMemory
kind: native
category: INTERIOR
status: experimental
confidence: strong
---

# PinInteriorInMemory

Requests that the interior remain resident until the script releases its pin.

```lua
PinInteriorInMemory(interior: integer): void
```

## Parameters

- `interior` (integer): Identifier returned by an interior lookup.

## Returns

No direct return value.

## Notes

Client only.

See also: UnpinInterior
