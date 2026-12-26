---
name: PinInteriorInMemory
kind: native
category: INTERIOR
status: experimental
confidence: strong
---

# PinInteriorInMemory

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Requests that the interior remain resident until the script releases its pin.

```lua
PinInteriorInMemory(interior: integer): void
```

## Parameters

- `interior` (integer): Identifier returned by an interior lookup.

## Returns

No return value.

## Notes

Client only. Measured in game on 26/12/2026 over 48 interiors: the game takes the call, and going in is no faster (1.1 s with it, 1.0 s without).

See also: UnpinInterior
