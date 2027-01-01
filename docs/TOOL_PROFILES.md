# Tool profiles and token costs

Choose a tool profile when launching the Rust server. A profile applies to one
server process. Restart the client connection after changing the profile so its
cached catalog matches the server. The CLI option takes precedence over
`FSP_TOOL_PROFILE`.

| Task | MCP client arguments | Tools | JSON bytes | Estimated tokens | Reduction |
| --- | --- | ---: | ---: | ---: | ---: |
| All tools and generic operations | `["serve"]` | 75 | 151,522 | 35,623 | baseline |
| Work through individual tools | `["serve", "--tool-profile", "named"]` | 73 | 94,088 | 21,455 | 39.8% |
| Inspect plugins and their parameters | `["serve", "--tool-profile", "plugin-inspect"]` | 6 | 9,184 | 2,027 | 94.3% |

The default is `full`. Use it for operations available only through
`operation_run`. The `named` profile omits that tool and `operations_list`.
The inspection profile exposes `host_status`, `plugins_list`, `plugin_catalog`,
`plugin_inspect`, `plugin_parameters` and `plugin_parameter_digest`.
For edits, connect with the appropriate editing profile and obtain fresh
document and instance identifiers.

The server builds a catalog once per process. Listing, lookup and dispatch all
read that catalog. A direct call to a hidden tool returns an unknown-tool error.
Profiles control this MCP connection. They do not grant access to the DAW or
replace the server's operation validation.

## Reproduce the measurements

Run the following from the repository root with the usual MCP owner stopped.
The script starts each profile in sequence with a temporary data directory.
It checks repeated tool listings and compares each selected definition with
the full catalog. The optional token counter requires
the Python package `tiktoken`. Omit the encoding flag for byte counts alone.

```sh
cargo build --locked --release
python3 scripts/measure_tool_profiles.py target/release/fender-studio-pro-mcp --encoding o200k_base
```

The table measures compact UTF-8 JSON for the returned `tools` array with
`o200k_base`. Model-specific serialization, client-side tool search, prompt
caching and the number of calls determine billed usage. For a session-level
comparison, record the client's input, cached input, output and request count
for the same task on the same song and model.

## Keep plugin reads small

1. Call `host_status` and use `plugin_catalog` to resolve the class.
2. Inspect the exact instance. Request the names of interest with
   `plugin_parameters`. Follow the returned offsets when enumerating pages.
3. Compare `plugin_parameter_digest` for the same document, instance and source
   before fetching another large page. Reinspect whenever those bindings change.
4. Inspect the complete outcome of a write before deciding whether to recover.
   Read back any unknown result before issuing another mutation.

## Further reductions and client integration

On the 75-tool baseline the generic `operation_run` schema alone occupies
14,122 estimated tokens. One `operations_list` result occupies 30,321
when serialized with both structured content and its text representation.
The MCP compatibility guidance recommends that text representation.
Clients that consume structured data can forward a single representation
to the model. [MCP structured content](https://modelcontextprotocol.io/specification/2025-11-25/server/tools#structured-content)

| Implementation | Where to apply it | Evidence to collect |
| --- | --- | --- |
| Load definitions on demand | Enable OpenAI tool search with deferred MCP loading on compatible clients. For an OpenAI API integration with fixed scope, supply the required tool names through `allowed_tools`. | Count submitted schemas on cold start and each discovery call. [OpenAI tool search](https://developers.openai.com/api/docs/guides/tools-tool-search) · [MCP filtering](https://developers.openai.com/api/docs/guides/tools-connectors-mcp) |
| Keep catalogs stable | Retain the same profile across a task and order definitions deterministically. Keep transient song and plugin identifiers in tool results. Cache static descriptions on the client. | Compare cold input, cache reads and elapsed time separately. [MCP tool ordering](https://modelcontextprotocol.io/specification/2026-07-28/server/tools) · [Prompt caching](https://platform.claude.com/docs/en/build-with-claude/prompt-caching) |
| Discover tools by domain | Start with a small profile and load a full schema only for selected operations. Prototype a Rust index over the tool registry with a bounded name search. | Compare initial definitions plus all subsequent lookups against the named profile. [GitHub toolsets](https://docs.github.com/en/copilot/how-tos/copilot-in-your-ide/customize-copilot/extend-copilot-with-tools-and-context/configure-toolsets) · [Docker Dynamic MCP](https://docs.docker.com/ai/mcp-catalog-and-toolkit/dynamic-mcp) |
| Filter before returning | Add a typed read request for parameter IDs and fields. Use the existing native digest and instance checks. Return a bounded list of changed rows, counts, truncation and continuation metadata. | Compare reconstructed pages with a full snapshot, including missing parameters, stale instances and zero matches. [Code execution with MCP](https://www.anthropic.com/research/code-execution-with-mcp) |
| Combine related reads | Prototype a Rust read plan with an allowlist of typed operations, bounded item and byte budgets, and a single serialized DAW owner. Return selected values and a per-step outcome. | Compare tool round trips and total input for inspecting multiple inserts. Check document changes, stale targets, deadlines and partial observations. [Cloudflare Code Mode](https://blog.cloudflare.com/code-mode-mcp/) |
| Use a provider execution environment | An Anthropic API adapter can expose eligible client-defined reads to a provider sandbox. Anthropic excludes MCP connector tools from programmatic calls. A local Rust plan works with stdio clients. | Measure final results, code-generation overhead and end-to-end latency. Keep document mutations on the guarded dispatcher. [Programmatic tool calling](https://platform.claude.com/docs/en/agents-and-tools/tool-use/programmatic-tool-calling) |

For a Rust read plan, deserialize an enum with a closed set of reads. Validate
every item and the total budget before dispatch. Execute on the existing owner
queue, check the document and expected instance for each observation, and stop
on stale bindings. Treat mixed-time reads as sequential observations.
For state-changing tasks preserve the preconditions, complete receipts,
verification details and unknown-outcome handling in the existing operation
path. Evaluate an isolated Wasm runtime only if measured workflows require
expressions beyond the typed plan.

Measure a plugin catalog lookup, a two-page parameter scan, a repeated digest
check and a single guarded change with readback. Compare the same operations
where each profile permits them. Track success and verification quality as
well as total tokens, cache hits, bridge requests and latency. A client that
already loads definitions on demand can have a smaller gain than the table.
