---
name: ReleaseUiResource
kind: native
category: DATABINDING
status: experimental
confidence: probable
---

# ReleaseUiResource

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Requests release of an interface resource.

```lua
ReleaseUiResource(resourceKey: integer): void
```

## Parameters

- `resourceKey` (integer): Previously requested key.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- resourceKey: previously requested key
ReleaseUiResource(resourceKey)
```
