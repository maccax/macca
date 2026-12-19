---
name: RequestPropSet2
kind: native
category: PROPSET
status: stable
confidence: strong
---

# RequestPropSet2

Requests streaming of a prop-set definition.

```lua
RequestPropSet2(propSetKey: Hash): boolean
```

## Parameters

- `propSetKey` (Hash): 32-bit identifier of a prop-set definition.

## Returns

Boolean request result. Use HasPropSetLoaded2 to check readiness.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(RequestPropSet2(propSetKey))
```

See also: HasPropSetLoaded2
