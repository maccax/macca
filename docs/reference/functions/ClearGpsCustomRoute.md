---
name: ClearGpsCustomRoute
kind: function
category: HUD
status: stable
confidence: verified
---

# ClearGpsCustomRoute

Removes the line of this resource and forgets its points.

```lua
ClearGpsCustomRoute(): void
```

## Returns

Nothing.

## Notes

Client only. The route of another resource stays.

## Example

```lua
ClearGpsCustomRoute()
```

See also: StartGpsCustomRoute, SetGpsCustomRouteRender
