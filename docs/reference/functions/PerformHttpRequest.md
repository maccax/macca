---
name: PerformHttpRequest
kind: function
category: MISC
status: stable
confidence: verified
---

# PerformHttpRequest

Asks a web address something, or sends it something, without stopping the server.

```lua
PerformHttpRequest(url: string, handler: function, method: string = 'GET', data: string?, headers: table?, options: table?): integer
```

## Parameters

- `url` (string): The address, http:// or https://.
- `handler` (function): handler(status, body, headers, error).
- `method` (string): 'GET', 'POST', 'PUT', 'PATCH', 'DELETE'...
- `data` (string?): The body, as text: json.encode(...) for JSON.
- `headers` (table?): { ['Content-Type'] = 'application/json' }.
- `options` (table?): followLocation (false keeps a redirect as the answer), timeout (milliseconds, 30000 by default).

## Returns

The number of the request.

## Notes

Server only. status is 0 when there was no answer, and error says why; any other status, even 404 or 500, is an answer. Header names are lowercase; a header sent several times is a list. At most 8 requests run at once, 256 wait, and an answer is at most 16 MiB. Keep keys and webhook addresses in server files: a client script is readable by the players. Never build the address from what a player sends; set http_localAddresses 0 refuses this machine and its local network.

## Example

```lua
PerformHttpRequest('https://example.org/api/hook', function(status, body)
    print(status, body)
end, 'POST', json.encode({ player = 'Lucia' }), { ['Content-Type'] = 'application/json' })
```

See also: PerformHttpRequestAwait
