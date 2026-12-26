---
name: IsUiResourceReady
kind: native
category: HUD
status: experimental
confidence: strong
---

# IsUiResourceReady

Checks whether a requested interface resource is ready. Its exact kind is not confirmed yet.

```lua
IsUiResourceReady(resourceKey: integer): boolean
```

## Parameters

- `resourceKey` (integer): Key of the requested resource.

## Returns

Checks whether a requested interface resource is ready. Its exact kind is not confirmed yet.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- resourceKey: key of the requested resource
print(IsUiResourceReady(resourceKey))
```
