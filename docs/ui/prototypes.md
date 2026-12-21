# Web prototypes

This document tells how to serve, drive, and measure the web prototypes of `prototypes/`. It also tells where their screenshots go.

`prototypes/` holds web prototypes that run in a browser, for example the 3D library, `prototypes/library-3d/` (`docs/library/3d.md`). The prototypes do not touch the Rust code. `prototypes/library-3d/README.md` tells how the 3D library prototype works and gives its URL options, its checks, and its known traps.

## Serve a prototype

Serve a prototype with its own script, for example `prototypes/library-3d/serve [PORT]`. The script gives its default port and its address. Do not use `python3 -m http.server`: it has a listen backlog of 5, so it resets some of many parallel module requests, and the browser caches the modules that it serves.

## Drive and measure a prototype

Drive and measure a prototype with `chrome-devtools-axi` in headless Chrome with the GPU:

```bash
CHROME_DEVTOOLS_AXI_CHROME_ARGS="--enable-gpu --ignore-gpu-blocklist --use-angle=metal --window-size=1440,987"
```

- Give each job its own `CHROME_DEVTOOLS_AXI_SESSION`.
- Headless Chrome with `--screenshot` captures animations partway. Open the page, wait for the ready flag of the page (`window.__ready` in the 3D library prototype), then take the screenshot.
- `chrome-devtools-axi eval` takes one expression. Statements separated by `;` fail. Wrap them in `(() => { ... })()`.
- `chrome-devtools-axi perf-start` reloads the page and stops the trace by itself. To trace a run that the page starts later, use `perf-start --no-reload --no-auto-stop`, and give `perf-stop --file` an absolute path.

## Screenshots

If a screenshot of a prototype shows the owner's books or covers, write it to the ignored `.design-cache/`. Never put such a screenshot into the repository.
