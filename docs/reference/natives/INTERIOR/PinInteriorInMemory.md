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

Client only.

See also: UnpinInterior
