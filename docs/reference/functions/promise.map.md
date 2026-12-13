---
name: promise.map
kind: function
category: SCRIPT
status: stable
confidence: verified
---

# promise.map

Applies the function to one array element at a time and awaits each returned promise.

```lua
promise.map(items: table, handler: function): Promise
```

## Parameters

- `items` (table): Array of elements to process in input order.
- `handler` (function): Function receiving one element and returning a promise.

## Returns

Promise of the result array, or a rejection if an element's promise rejects.

## Notes

Client and server.

## Example

```lua
local result = promise.map({2, 3}, function(n)
    return promise.new(function(p) p:resolve(n * n) end)
end)
print(Macca.Await(result)[2])
```

See also: promise.new, Macca.Await
