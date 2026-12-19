---
name: PerformHttpRequestAwait
kind: function
category: MISC
status: stable
confidence: verified
---

# PerformHttpRequestAwait

The same as PerformHttpRequest, waiting for the answer in a thread.

```lua
PerformHttpRequestAwait(url: string, method: string = 'GET', data: string?, headers: table?, options: table?): (integer, string?, table, string?)
```

## Parameters

- `url` (string): The address, http:// or https://.
- `method` (string): 'GET', 'POST'...
- `data` (string?): The body, as text.
- `headers` (table?): The headers to send.
- `options` (table?): followLocation, timeout.

## Returns

The status, the body, the headers and the error, like the handler of PerformHttpRequest.

## Notes

Server only. Only in a thread or an event handler.

## Example

```lua
CreateThread(function()
    local status, body = PerformHttpRequestAwait('https://example.org/api/news')
    if status == 200 then print(json.decode(body).title) end
end)
```

See also: PerformHttpRequest
