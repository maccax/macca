---
name: ClearGpsMultiRoute
kind: function
category: HUD
status: stable
confidence: verified
---

# ClearGpsMultiRoute

Removes the route of this resource and forgets its points.

```lua
ClearGpsMultiRoute(): void
```

## Returns

Nothing.

## Notes

Client only. The route of another resource stays.

## Example

```lua
ClearGpsMultiRoute()
```

See also: StartGpsMultiRoute, SetGpsMultiRouteRender
