# slugify

A blazing-fast, Rust-powered string-to-slug converter for Node.js.

## Why slugify?

- **Native performance** — Written in Rust, runs at machine speed
- **Zero dependencies** — No external runtime requirements
- **Async support** — Non-blocking operation for heavy workloads
- **Batch processing** — Slugify thousands of strings in one call

## Install

```bash
npm install slugify
# or
yarn add slugify
# or
pnpm add slugify
```

## Usage

```js
import { slugify, slugifyAsync, slugifyMany } from 'slugify'
```

### Basic Usage

```js
slugify('Hello World!')
// → 'hello-world'

slugify('Rust ❤ Node')
// → 'rust-node'

slugify('  Multiple   Spaces  ')
```

### Batch Processing

```js
slugifyMany(['Hello World', 'Rust ❤ Node', '  Spaces  '])
// → ['hello-world', 'rust-node', 'spaces']
```

### Async

```js
const slug = await slugifyAsync('Async is powerful')
// → 'async-is-powerful'
```

## API

### `slugify(input: string): string`

Converts a string to a URL-friendly slug.

- Converts to lowercase
- Keeps only alphanumeric characters
- Replaces non-alphanumeric chars with spaces
- Joins words with hyphens

### `slugifyAsync(input: string): Promise<string>`

Async version — does not block the event loop.

### `slugifyMany(inputs: string[]): string[]`

Batch process multiple strings at once.

## Requirements

- Node.js 18.17+, 20.3+, or 21.1+

## Platform Support

Pre-built binaries for:

- Windows (x64, arm64, ia32)
- macOS (x64, arm64, universal)
- Linux (x64, arm64, arm, loong64, riscv64, ppc64, s390x)
- FreeBSD (x64, arm64)
- Android (arm64, arm)
- OpenHarmony (arm64, arm, x64)

## License

MIT