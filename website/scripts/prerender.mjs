import { readFileSync, rmSync, writeFileSync } from 'node:fs'
import { resolve } from 'node:path'
import { pathToFileURL } from 'node:url'

const root = process.cwd()
const ssrDir = resolve(root, 'dist-ssr')
const htmlPath = resolve(root, 'dist/index.html')

try {
  const entryUrl = pathToFileURL(resolve(ssrDir, 'entry-server.js')).href
  const { render } = await import(entryUrl)
  const appHtml = render()
  const html = readFileSync(htmlPath, 'utf8')
  const marker = '<div id="root"></div>'
  if (!html.includes(marker)) {
    throw new Error('Prerender marker <div id="root"></div> not found in dist/index.html')
  }
  writeFileSync(htmlPath, html.replace(marker, `<div id="root">${appHtml}</div>`), 'utf8')
  console.log(`Prerendered Hero shell into dist/index.html (${appHtml.length} chars)`)
} finally {
  rmSync(ssrDir, { recursive: true, force: true })
}
