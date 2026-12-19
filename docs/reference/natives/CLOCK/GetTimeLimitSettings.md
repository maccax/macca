---
name: GetTimeLimitSettings
kind: native
category: CLOCK
status: experimental
confidence: strong
---

# GetTimeLimitSettings

Copies twenty-four bytes of time limit settings to the output and returns true. Their units are unknown.

```lua
GetTimeLimitSettings(): (boolean, bytes[24])
```

## Returns

- `result` (boolean): result
- `result` (bytes[24]): result

## Notes

Experimental client call.
