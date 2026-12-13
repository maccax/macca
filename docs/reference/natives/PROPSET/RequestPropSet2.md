---
name: RequestPropSet2
kind: native
category: PROPSET
status: experimental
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

Client only.

See also: HasPropSetLoaded2
