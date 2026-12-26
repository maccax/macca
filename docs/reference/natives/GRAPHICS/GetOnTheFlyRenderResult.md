---
name: GetOnTheFlyRenderResult
kind: native
category: GRAPHICS
status: experimental
confidence: probable
---

# GetOnTheFlyRenderResult

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Reads the render result reference for a key. Returns zero when no result is available.

```lua
GetOnTheFlyRenderResult(renderKey: Hash): int64
```

## Parameters

- `renderKey` (Hash): Render key associated with the request.

## Returns

Reads the render result reference for a key. Returns zero when no result is available.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- renderKey: render key associated with the request
print(GetOnTheFlyRenderResult(renderKey))
```
