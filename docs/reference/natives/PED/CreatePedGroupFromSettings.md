---
name: CreatePedGroupFromSettings
kind: native
category: PED
status: experimental
confidence: probable
---

# CreatePedGroupFromSettings

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Creates a ped group from structured settings and returns its handle.

```lua
CreatePedGroupFromSettings(settings: bytes[16]): Entity
```

## Parameters

- `settings` (bytes[16]): Two setting words followed by a switch and padding.

## Returns

Creates a ped group from structured settings and returns its handle.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- settings: two setting words followed by a switch and padding
print(CreatePedGroupFromSettings(settings))
```
