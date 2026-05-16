import { slugify, slugifyMany, slugifyAsync } from './index.js'
// Sync
console.log(slugify('Hello World! 2026'))
// → 'hello-world-2026'

// Batch
console.log(slugifyMany(['Rust ❤ Node', '  Spaces  Galore  ']))
// → [ 'rust-node', 'spaces-galore' ]

// Async (runs without blocking event loop)
const slug = await slugifyAsync('Async is cool')
console.log(slug)
// → 'async-is-cool'
