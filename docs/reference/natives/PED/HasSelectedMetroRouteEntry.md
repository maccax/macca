---
name: HasSelectedMetroRouteEntry
kind: native
category: PED
status: stable
confidence: verified
---

# HasSelectedMetroRouteEntry

Checks whether the selected metro entry exists. The train may still be missing from the world.

```lua
HasSelectedMetroRouteEntry(): boolean
```

## Returns

Checks whether the selected metro entry exists. The train may still be missing from the world.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(HasSelectedMetroRouteEntry())
```
