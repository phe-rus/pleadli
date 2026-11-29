#!/bin/bash
# rev.sh: start a Two-Stage review, mark everything favouring and passed
cd "$(dirname "$0")"
bun wd.ts js "[...document.querySelectorAll('button')].find(b=>b.innerText.includes('Start a Two-Stage')).click(); return 1" >/dev/null; bun wd.ts wait 2
for i in 1 2; do
bun wd.ts js "[...document.querySelectorAll('button,[role=radio]')].filter(x=>x.innerText.trim()==='Favours charging').forEach(x=>x.click()); return 1" >/dev/null; bun wd.ts wait 1
bun wd.ts js "[...document.querySelectorAll('button,[role=radio]')].filter(x=>x.innerText.trim()==='Passed').forEach(x=>x.click()); return 1" >/dev/null; bun wd.ts wait 1
done
