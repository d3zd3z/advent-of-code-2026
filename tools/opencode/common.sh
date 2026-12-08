# Shared settings for running solver models under opencode. Source this.
ROOT=$(cd "$(dirname "$0")/../.." && pwd)
# Workspaces live outside the repo: opencode treats a whole git repo as one
# project, so a workspace inside it could see the other models' work.
OC_BASE=${OC_BASE:-$(dirname "$ROOT")/2026-opencode}
OC_TOOLS=$ROOT/tools/opencode
OC_LOGS=$OC_BASE/logs

oc_env() {
    # Isolated config (no global plugins, MCP servers or permissions), no
    # Claude Code compatibility (which would load ~/.claude/CLAUDE.md).
    env XDG_CONFIG_HOME="$OC_BASE/config" OPENCODE_DISABLE_CLAUDE_CODE=1 \
        OPENCODE_DISABLE_AUTOUPDATE=1 "$@"
}

oc_config() {  # write the isolated config for provider/model $1
    mkdir -p "$OC_BASE/config/opencode"
    sed "s|@MODEL@|$1|g" "$OC_TOOLS/opencode.json" > "$OC_BASE/config/opencode/opencode.json"
    cp "$OC_TOOLS/sandbox.sb" "$OC_BASE/sandbox.sb"
}

oc_sync() {  # copy a workspace's own files into the repo copy
    m=$1
    mkdir -p "$ROOT/$m/src"
    cp "$OC_BASE/$m/Cargo.toml" "$OC_BASE/$m/AGENTS.md" "$OC_BASE/$m/answers.md" "$ROOT/$m/"
    [ -f "$OC_BASE/$m/Cargo.lock" ] && cp "$OC_BASE/$m/Cargo.lock" "$ROOT/$m/"
    rsync -a --delete "$OC_BASE/$m/src/" "$ROOT/$m/src/"
}
