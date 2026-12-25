---
name: RequestUiResource
kind: native
category: UIEVENTS
status: experimental
confidence: probable
---

# RequestUiResource

Requests an interface resource and reports whether the request was accepted.

```lua
RequestUiResource(resourceKey: integer): boolean
```

## Parameters

- `resourceKey` (integer): Resource key supplied by the interface.

## Returns

Requests an interface resource and reports whether the request was accepted.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- resourceKey: resource key supplied by the interface
print(RequestUiResource(resourceKey))
```
