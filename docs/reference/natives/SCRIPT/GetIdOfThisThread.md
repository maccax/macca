---
name: GetIdOfThisThread
kind: native
category: SCRIPT
status: stable
confidence: verified
---

# GetIdOfThisThread

Returns the calling game script thread ID, or 0 without a current thread.

```lua
GetIdOfThisThread(): integer
```

## Returns

The calling game script thread ID, or 0 without a current thread.

## Notes

Client only.

## Example

```lua
print(GetIdOfThisThread())
```

See also: GetHashOfThread, TerminateThread
