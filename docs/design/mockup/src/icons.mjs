// Collects the used Lucide icons (ISC license) into icons.json. Usage: node icons.mjs <path to lucide-static/icons>
import fs from 'node:fs'
const names = 'minus square x layout-dashboard brush-cleaning copy chart-bar-stacked trash-2 history settings circle-check eye lock pause chevron-right chevron-left info triangle-alert circle-x folder file search undo-2 folder-open shield-check hard-drive zap layers play check plus arrow-up external-link image download sparkles loader circle'.split(' ')
const out = {}
for (const n of names) out[n] = fs.readFileSync(`${process.argv[2]}/${n}.svg`, 'utf8').replace(/<!--[\s\S]*?-->/g, '').replace(/^[\s\S]*?<svg[^>]*>|<\/svg>\s*$/g, '').replace(/\s*\n\s*/g, '').replace(/<(\w+)([^>]*?)\s*\/>/g, '<$1$2></$1>')
fs.writeFileSync(new URL('./icons.json', import.meta.url), JSON.stringify(out, null, 1))
