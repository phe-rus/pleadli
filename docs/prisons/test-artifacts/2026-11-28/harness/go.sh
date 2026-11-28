#!/bin/bash
# SPA navigation inside the real window: go.sh /legal
cd "$(dirname "$0")"
bun wd.ts js "history.pushState({}, '', '$1'); window.dispatchEvent(new PopStateEvent('popstate')); return location.pathname" >/dev/null
bun wd.ts wait ${2:-3}
