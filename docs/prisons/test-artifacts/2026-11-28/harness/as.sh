#!/bin/bash
# as.sh <badge>: sign out and sign in as another officer through the real sign-in screen (PIN 000000)
cd "$(dirname "$0")"
bun wd.ts js "localStorage.removeItem('x'); return 1" >/dev/null
bun wd.ts js "(async()=>{ const t=Object.keys(localStorage); return t })()" >/dev/null
bun wd.ts click 'button[aria-label*="Sign out" i]' 2>/dev/null || bun wd.ts clicktext "Sign out"
bun wd.ts wait 2
bun wd.ts clicktext "$1"
bun wd.ts wait 1
bun wd.ts type input 000000
bun wd.ts wait 3
bun wd.ts js "location.href=location.origin+\"/\"; return 1" >/dev/null
bun wd.ts wait 5
