WASM_TARGET="wasm32v1-none"

resolve_wasm_artifact() {
    local manifest_path=$1
    local metadata

    if ! metadata=$(cargo metadata --format-version 1 --no-deps --manifest-path "$manifest_path"); then
        echo "Unable to read Cargo metadata for $manifest_path" >&2
        return 1
    fi

    python3 -c '
import json
import os
import sys

metadata = json.load(sys.stdin)
manifest_path = os.path.realpath(sys.argv[1])
package = next(
    (package for package in metadata["packages"]
     if os.path.realpath(package["manifest_path"]) == manifest_path),
    None,
)
if package is None:
    raise SystemExit(f"No Cargo package found for {manifest_path}")

targets = [target for target in package["targets"] if "cdylib" in target["crate_types"]]
if len(targets) != 1:
    raise SystemExit("Expected one cdylib target in package " + package["name"])

print(os.path.join(
    metadata["target_directory"],
    sys.argv[2],
    "release",
    package["name"].replace("-", "_") + ".wasm",
))
' "$manifest_path" "$WASM_TARGET" <<< "$metadata"
}
