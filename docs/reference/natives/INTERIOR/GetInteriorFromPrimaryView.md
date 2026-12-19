---
name: GetInteriorFromPrimaryView
kind: native
category: INTERIOR
status: stable
confidence: strong
---

# GetInteriorFromPrimaryView

Looks up the interior associated with the main view.

```lua
GetInteriorFromPrimaryView(): integer
```

## Returns

The interior number found by the lookup.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetInteriorFromPrimaryView())
```
