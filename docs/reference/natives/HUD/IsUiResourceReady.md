---
name: IsUiResourceReady
kind: native
category: HUD
status: stable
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

True if the requested interface resource is ready.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsUiResourceReady(0))
```
