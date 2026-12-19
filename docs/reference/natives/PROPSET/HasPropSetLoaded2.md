---
name: HasPropSetLoaded2
kind: native
category: PROPSET
status: stable
confidence: strong
---

# HasPropSetLoaded2

Tests whether the requested prop-set definition has loaded.

```lua
HasPropSetLoaded2(propSetKey: Hash): boolean
```

## Parameters

- `propSetKey` (Hash): 32-bit identifier of a prop-set definition.

## Returns

True if the requested prop-set definition has loaded.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(HasPropSetLoaded2(propSetKey))
```

See also: RequestPropSet2
