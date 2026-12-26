---
name: RemoveVegModifierSphere
kind: native
category: GRAPHICS
status: experimental
confidence: verified
---

# RemoveVegModifierSphere

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Removes a vegetation modifier and invalidates its handle if accepted.

```lua
RemoveVegModifierSphere(modifier: Entity, deferred: boolean = true): void
```

## Parameters

- `modifier` (Entity): Handle of the vegetation modifier. The removal path writes -1 back to the caller.
- `deferred` (boolean): True queues removal. False takes the immediate removal path.

## Returns

No return value.

## Notes

Client only.

See also: AddVegModifierZone, AddVegModifierSphere
