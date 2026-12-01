# varoon

A fast CLI tool for detecting reflected query parameters and unfiltered special characters in URLs, inspired by [Kxss](https://github.com/Emoe/kxss) and rewritten in Rust from Python.

## Features

- Reads URLs from `stdin` and scans them concurrently (up to 50 concurrent requests).
- Follows HTTP redirects and inspects the final HTML response while flagging unreachable or `5xx` links.
- Verifies parameter reflection and tests for 12 unfiltered characters: `"`, `<`, `>`, `$`, `|`, `(`, `)`, `` ` ``, `:`, `;`, `{`, `}`.

## Installation

### Pre-built Binaries

Download the latest archive for Linux, macOS, or Windows from [GitHub Releases](https://github.com/R0X4R/varoon/releases), extract it, and place the `varoon` binary on your `PATH`.

### From Source

```bash
git clone https://github.com/R0X4R/varoon.git && cd varoon && cargo install --path .
```

Or build the release binary directly:

```bash
cargo build --release
```

## Usage

Pipe a list of URLs with query parameters into `varoon` via `stdin`:

```bash
echo "www.target.website" | waybackurls | parshu -x | bhedak "hello" | uro | varoon
```

Or from a file:

```bash
cat urls.txt | varoon
```

### Sample Output

```text
$ echo "www.target.website" | waybackurls | parshu -x | bhedak "hello" | uro | varoon

URL: http://www.target.website/Search.asp?q=hello PARAM: [ q ] UNFILTERED: [ " < > $ | ( ) ` : ; { } ]
URL: http://www.target.website/id?account=hello PARAM: [ account ] UNFILTERED: [ " < > $ | ( ) ` : ; { } ]
```

## Contributing

Contributions are welcome! Please open an issue or submit a pull request.

## License

This project is licensed under the MIT License. See [LICENSE](LICENSE) for details.
