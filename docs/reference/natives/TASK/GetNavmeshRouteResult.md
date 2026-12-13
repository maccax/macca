---
name: GetNavmeshRouteResult
kind: native
category: TASK
status: experimental
confidence: strong
---

# GetNavmeshRouteResult

Returns the result code of the ped’s navigation route request.

```lua
GetNavmeshRouteResult(ped: Ped): uint32
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.

## Returns

The result code of the ped’s navigation route request.

## Notes

Client only. A ped without a matching route can return 0. Another branch returns 3. The remaining codes need behavioural confirmation.
