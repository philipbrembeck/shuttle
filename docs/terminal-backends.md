# Terminal Backends

Shuttle remains compatible with existing `.shuttle.json` files. If no `backend` is set, legacy `terminal`, `iTerm_version`, and `open_in` values are used.

Backend precedence:

1. Per-host `backend` / `strategy`
2. Top-level `backend` / `strategy`
3. Legacy `terminal`, `iTerm_version`, and `open_in`
4. Defaults (`Terminal.app`, `tab`)

Supported backend values planned for the Rust port:

- `terminal-app`
- `iterm-stable`
- `iterm-nightly`
- `ghostty-open`
- `ghostty-applescript`
- `cmux-cli`
- `cmux-socket`
- `herdr`
- `screen`

Supported strategy values:

- `default`
- `workspace`
- `socket`
- `applescript`

Use `ghostty-applescript` for normal Ghostty launches; it can send commands to an already-running Ghostty instance. Use `ghostty-open` only for simple first-launch new-window cases that can be expressed as `open -a Ghostty.app --args ...`.

Herdr can be selected with `"backend": "herdr"` or legacy `"terminal": "Herdr"`. Start Herdr and finish its setup before launching: its control CLI connects to an existing app socket and does not start the app. Shuttle discovers `/Applications/Herdr.app/Contents/MacOS/Herdr`, then `~/.local/bin/herdr-app`, then `herdr-app` on `PATH`. The app and Shuttle must use the same `HERDR_APP_HOME` when customized.

Herdr `new` creates a space; `tab` opens a terminal tab in the selected space. `current` is unsupported and is rejected; `virtual` uses the existing screen backend. The title names the space or terminal; themes and strategy hints are ignored. Commands run as `/bin/sh -c` without an interactive login shell. Herdr may reject a tab if no space is selected. Errors are written to Shuttle's stderr; Shuttle does not retry, because a failed or lost response may follow a successful launch.

For cmux socket access, enable external local access in cmux when required, for example with `CMUX_SOCKET_MODE=allowAll`, and set `CMUX_SOCKET_PATH` if your socket is not `/tmp/cmux.sock`.

Example per-host override:

```json
{
  "terminal": "Terminal.app",
  "open_in": "new",
  "hosts": [
    {
      "cmd": "ssh prod",
      "name": "Prod",
      "backend": "ghostty-open"
    },
    {
      "cmd": "ssh pair",
      "name": "Pairing",
      "backend": "cmux-cli",
      "strategy": "workspace"
    }
  ]
}
```
