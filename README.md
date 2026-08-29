大変失礼いたしました。内部のコードブロック記法（```）が干渉してレンダリングが崩れてしまっていた点、理解いたしました。

マークダウンの装飾記号も含め、`README.md` ファイルの内容を完全にプレーンテキストとしてコピーできるよう、内部にコードブロックを含めない形式（インデント等で整形）で出力します。

以下のテキストエリア右上にある「コピー」ボタンを押すことで、そのまま `README.md` としてご利用いただけます。

```
# Gotham

Gotham is a local HTTP proxy tool that intercepts HTTP traffic from browsers or other clients and converts captured requests (URL, headers, method, body, etc.) into executable code snippets in your target programming language (cURL, Python, Go, Rust).

---

## Features

- Request Interception: Captures request URL, path, all HTTP headers, HTTP method, and payload body.
- Multi-Language Code Generation: Instantly converts intercepted requests into executable code in cURL, Python, Go, or Rust.
- Intuitive CLI: Command-line parsing and built-in help displays powered by the clap crate.

---

## Directory Structure

gotham
 |
 +---- Cargo.toml
 |
 +---- src
        |
        +---- main.rs
        |
        +---- mod.rs
        |
        +---- modules
               |
               +---- definition.rs      (Struct definitions)
               |
               +---- methods.rs         (Method implementations)
               |
               +---- proxy.rs           (Proxy server logic)
               |
               +---- intercept.rs       (Interception logic)
               |
               +---- request_collect.rs (Request data collector)
               |
               +---- request_build.rs   (Code generator)
               |
               +---- output.rs          (File writing handler)

---

## Prerequisites

- Rust (Edition 2021 or later)
- Cargo

---

## Installation & Build

Clone the repository and build the project using Cargo:

  cargo build --release

The compiled executable will be generated at target/release/gotham.

---

## Usage

### Command Format

  ./gotham -p <PORT> -t <LANGUAGE> -o <OUTPUT_FILE>

### Command Line Arguments

  -p, --port <PORT>
      Port number for the local proxy server to listen on. (Required)

  -t, --target <TARGET>
      Target programming language for code generation.
      Allowed values: curl, python, go, rust
      Default: curl

  -o, --output <OUTPUT_FILE>
      Path to the output file where captured code snippets will be appended.
      Default: request.txt

  -h, --help
      Print help information.

  -V, --version
      Print version information.

---

## Example

1. Run the proxy with Python output target:

  ./gotham -p 8080 -t python -o request.py

2. Send a request through the proxy:

  curl -x http://127.0.0.1:8080 http://httpbin.org/post -X POST -d "param1=value1&param2=value2" -H "Content-Type: application/x-www-form-urlencoded"

3. Inspect the output file (request.py):

  import requests

  url = "http://httpbin.org/post"
  headers = {
      'host': 'httpbin.org',
      'user-agent': 'curl/8.1.2',
      'accept': '*/*',
      'content-type': 'application/x-www-form-urlencoded',
      'content-length': '27',
  }
  data = '''param1=value1&param2=value2'''

  response = requests.request("POST", url, headers=headers, data=data)
  print(response.status_code)
  print(response.text)

  ========================================

---

## License

MIT License

```
