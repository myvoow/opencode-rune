# Modal Shared Endpoints in Rune

Rune uses the provider catalog, credentials and session runtime of the connected OpenCode server. Use a server that exposes the `modal` integration in `/api/integration`. Rune's dev package ships an OpenCode CLI that provides this integration.

1. Create a [Modal proxy token](https://modal.com/docs/guide/endpoint-integrations) with access to the Shared Endpoints you intend to use.
2. Open **Settings → Providers → Connect** or the **+** in the model picker. Search for **Modal** and select its API-key method.
3. Enter the combined token `wk-<id>.ws-<secret>` in the masked field. **Test connection** reads `GET https://inference.us-west.modal.direct/v1/models` with Bearer authentication. **Continue** verifies the token and saves it through the active OpenCode server's credential API.
4. Choose the endpoint by hostname, for example `my-endpoint.us-west.modal.direct`. Rune saves the model choice with the current session or draft. **Refresh models** reads the latest catalog from the active server. After a change in Modal, allow the server's discovery cycle to update its catalog.

For CI, a headless client, or a remotely managed server, set `MODAL_PROXY_TOKEN` in the **OpenCode server process** environment using its secret manager. The variable takes the combined token. Restart the server after changing the environment. The desktop field checks the public Shared Endpoint gateway from the desktop's network. Remote servers need their own network access to the gateway. A server with a private or overridden base URL can use its own environment configuration.

Rune stores the selected model ID with session preferences. The server owns credential storage. The ability to call tools and expose reasoning depends on the selected endpoint and the capabilities advertised by its model.

Run the local HTTP contract check with `cargo run --locked -p opencode-kit --example modal-contract`. It uses a loopback server and a synthetic token. Run `cargo run --locked -p session-view --example modal-selection` to check model mapping and selection round-trips for a draft.

# Build macOS Intel on GitHub Actions

Run the **OpenCode (Rune) macOS Intel** workflow. A push to `build/macos-intel` also starts it. The job builds the Rune desktop application in the release-thin profile for `x86_64-apple-darwin` on a native Intel runner. It checks the Mach-O architectures of both executables and runs the repository startup smoke test before uploading the application.

## Install on an Intel Mac

1. Download the **opencode-rune-macos-x64** artifact from the workflow run and open the downloaded archive.
2. In the directory containing the ZIP and manifest, run `shasum -a 256 -c SHA256SUMS`.
3. Extract the application with `ditto -x -k OpenCode-Rune-macos-x64.zip .`, move **OpenCode (Rune).app** into **Applications**, and open it. This is an ad-hoc signed development build. macOS may require approval through **Privacy & Security → Open Anyway**.

The workflow retains the verified archive if a later Rust check fails. A failed check still fails the job.
