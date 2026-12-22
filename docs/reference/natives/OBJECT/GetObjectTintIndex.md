---
name: GetObjectTintIndex
kind: native
category: OBJECT
status: stable
confidence: verified
---

# GetObjectTintIndex

Returns the object's tint index. Zero can also mean an invalid object.

```lua
GetObjectTintIndex(object: Entity): integer
```

## Parameters

- `object` (Entity): World object to check.

## Returns

Returns the object's tint index. Zero can also mean an invalid object.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetObjectTintIndex(PlayerPedId()))
```
