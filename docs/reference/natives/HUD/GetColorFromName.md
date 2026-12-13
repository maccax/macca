---
name: GetColorFromName
kind: native
category: HUD
status: experimental
confidence: guess
---

# GetColorFromName

Looks up a named colour and writes its four RGBA channels.

```lua
GetColorFromName(colorHash: Hash, red: int32*, green: int32*, blue: int32*, alphaByte: int32*): void
```

## Parameters

- `colorHash` (Hash): 32-bit identifier of the named colour.
- `red` (int32*): Red intensity in byte units, 0 to 255.
- `green` (int32*): Green intensity in byte units, 0 to 255.
- `blue` (int32*): Blue intensity in byte units, 0 to 255.
- `alphaByte` (int32*): Opacity in byte units, 0 transparent and 255 opaque.

## Returns

No return value.

## Notes

The current Lua interface cannot marshal the required native storage.

## Example

```lua
-- The current Lua interface cannot marshal the required native storage.
```

See also: DrawRectRt, SetLightsColorForEntity
