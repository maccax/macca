---
name: Wait
kind: function
category: SCRIPT
status: stable
confidence: verified
---

# Wait

Suspends the current resource coroutine for a delay. Zero yields until the next scheduling pass.

```lua
Wait(milliseconds: number = 0): void
```

## Parameters

- `milliseconds` (number): Delay in milliseconds. Zero yields or schedules at the next opportunity. Default is 0.

## Returns

No return value.

## Notes

Client and server. The top level of a resource file cannot yield. Use CreateThread for code that waits.

## Example

```lua
CreateThread(function()
    Wait(100)
    print(GetGameTimer())
end)
```

See also: CreateThread, SetTimeout, ClearTimeout
