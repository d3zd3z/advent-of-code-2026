# Shared settings for running solver models under opencode. Source this.
ROOT=$(cd "$(dirname "$0")/../.." && pwd)
# Workspaces live outside the repo: opencode treats a whole git repo as one
# project, so a workspace inside it could see the other models' work.
OC_BASE=${OC_BASE:-$(dirname "$ROOT")/2026-opencode}
OC_TOOLS=$ROOT/tools/opencode
OC_LOGS=$OC_BASE/logs

oc_env() {  # oc_env NAME COMMAND...
    # Isolated config (no global plugins, MCP servers or permissions), no
    # Claude Code compatibility (which would load ~/.claude/CLAUDE.md). Each
    # model has its own config, so several can run at once.
    n=$1; shift
    env XDG_CONFIG_HOME="$OC_BASE/config-$n" OPENCODE_DISABLE_CLAUDE_CODE=1 \
        OPENCODE_DISABLE_AUTOUPDATE=1 "$@"
}

oc_config() {  # oc_config NAME PROVIDER/MODEL: write its config and sandbox
    mkdir -p "$OC_BASE/config-$1/opencode"
    sed "s|@MODEL@|$2|g" "$OC_TOOLS/opencode.json" > "$OC_BASE/config-$1/opencode/opencode.json"
    # The sandbox also denies everything else under OC_BASE: the other
    # models' workspaces and configs, and the logs.
    { cat "$OC_TOOLS/sandbox.sb"
      printf ';; Generated for %s: the rest of %s.\n(deny file-read* file-write*\n' "$1" "$OC_BASE"
      for e in "$OC_BASE"/*; do
          case $e in "$OC_BASE/$1"|"$OC_BASE/config-$1"|"$OC_BASE"/sandbox*.sb) continue ;; esac
          printf '  (subpath "%s")\n' "$e"
      done
      printf ')\n'; } > "$OC_BASE/sandbox-$1.sb"
}

oc_sync() {  # copy a workspace's own files into the repo copy
    m=$1
    mkdir -p "$ROOT/$m/src"
    cp "$OC_BASE/$m/Cargo.toml" "$OC_BASE/$m/AGENTS.md" "$OC_BASE/$m/answers.md" "$ROOT/$m/"
    [ -f "$OC_BASE/$m/Cargo.lock" ] && cp "$OC_BASE/$m/Cargo.lock" "$ROOT/$m/"
    rsync -a --delete "$OC_BASE/$m/src/" "$ROOT/$m/src/"
}
