---
name: BreakAllObjectFragmentBones
kind: native
category: OBJECT
status: stable
confidence: strong
---

# BreakAllObjectFragmentBones

Requests breakage of every fragment bone of a destructible object.

```lua
BreakAllObjectFragmentBones(object: Object): void
```

## Parameters

- `object` (Object): Handle of the world object. Fragment operations require a destructible object.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- everything that can break off, breaks off
local function smash(object)
    BreakAllObjectFragmentBones(object)
end
```
