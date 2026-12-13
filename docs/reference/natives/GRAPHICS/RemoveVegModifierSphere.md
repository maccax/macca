---
name: RemoveVegModifierSphere
kind: native
category: GRAPHICS
status: experimental
confidence: guess
---

# RemoveVegModifierSphere

Removes a vegetation modifier and invalidates its stored handle.

```lua
RemoveVegModifierSphere(modifier: int32*, deferred: boolean): void
```

## Parameters

- `modifier` (int32*): Writable handle of the vegetation modifier. The removal path writes −1 back to the caller.
- `deferred` (boolean): True queues removal. False takes the immediate removal path.

## Returns

No return value.

## Notes

The current Lua interface cannot marshal the required native storage.

## Example

```lua
-- The current Lua interface cannot marshal the required native storage.
```

See also: AddVegModifierZone, AddVegModifierSphere
