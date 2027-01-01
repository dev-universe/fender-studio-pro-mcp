"""Compare MCP tool definitions over stdio, using an isolated data directory."""

import argparse
import json
from pathlib import Path
from tempfile import TemporaryDirectory

from mcp_client import McpClient


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("binary", type=Path)
    parser.add_argument("--encoding", help="Optional tiktoken encoding, for example o200k_base")
    options = parser.parse_args()
    encoder = None
    if options.encoding:
        import tiktoken
        encoder = tiktoken.get_encoding(options.encoding)

    with TemporaryDirectory() as home:
        for profile in ("full", "named", "plugin-inspect"):
            client = McpClient([
                str(options.binary.resolve()), "--data-dir", home,
                "serve", "--tool-profile", profile,
            ])
            try:
                tools = client.request("tools/list")["tools"]
                if profile == "full":
                    definitions = {tool["name"]: tool for tool in tools}
                elif any(definitions.get(tool["name"]) != tool for tool in tools):
                    raise ValueError(f"{profile} changed a tool definition")
                if client.request("tools/list")["tools"] != tools:
                    raise ValueError(f"{profile} returned an unstable tool list")
                payload = json.dumps(tools, ensure_ascii=False, separators=(",", ":"))
                row = {"profile": profile, "tools": len(tools), "bytes": len(payload.encode())}
                if encoder:
                    row[options.encoding] = len(encoder.encode_ordinary(payload))
                print(json.dumps(row))
            finally:
                client.close()


if __name__ == "__main__":
    main()
