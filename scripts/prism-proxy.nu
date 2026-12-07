#!/usr/bin/env nu

const SCRIPT_DIR = (path self .)

def main [
    --spec (-s): path = ""
    --port (-p): int = 4010
    --upstream (-u): string = "https://api.resend.com"
] {
    let spec = if ($spec | is-empty) {
        $SCRIPT_DIR | path join ".." "spec" "resend.yaml" | path expand
    } else {
        $spec | path expand
    }

    if not ($spec | path exists) {
        error make { msg: $"Spec not found: ($spec)" }
    }

    if (which prism | is-empty) {
        error make { msg: "Prism is not installed. Requires Node.js >= 18.20.1; install it with: npm install -g @stoplight/prism-cli" }
    }

    print $"Prism proxy: http://127.0.0.1:($port) -> ($upstream)"
    print $"Spec: ($spec)"
    print ""
    print "In another terminal, run:"
    print $"  $env.RESEND_BASE_URL = 'http://127.0.0.1:($port)'"
    print "  cargo test"
    print ""
    print "Prism forwards traffic and logs contract violations; it may add diagnostic headers."
    print "Press Ctrl+C to stop Prism."

    ^prism proxy $spec $upstream -p $port
}
