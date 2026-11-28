#!/bin/bash
# fill.sh "<label text>" "<value>": sets the input or textarea inside the label containing that text (React-safe)
cd "$(dirname "$0")"
bun wd.ts js "const L=[...document.querySelectorAll('[role=dialog] label, label')].find(l=>l.innerText.includes($(printf '%s' "$1" | bun -e 'console.log(JSON.stringify(await Bun.stdin.text()))'))); if(!L) return 'no label'; const i=L.querySelector('input:not([type=checkbox]),textarea'); const set=Object.getOwnPropertyDescriptor(i.tagName==='TEXTAREA'?HTMLTextAreaElement.prototype:HTMLInputElement.prototype,'value').set; set.call(i,$(printf '%s' "$2" | bun -e 'console.log(JSON.stringify(await Bun.stdin.text()))')); i.dispatchEvent(new Event('input',{bubbles:true})); return 'ok'"
