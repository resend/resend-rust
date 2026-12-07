#!/usr/bin/env nu

const SCRIPT_DIR = (path self .)
const REPO_ROOT = ($SCRIPT_DIR | path join ".." | path expand)
const UPSTREAM = "https://github.com/resend/resend-openapi.git"
const RAW_BASE = "https://raw.githubusercontent.com/resend/resend-openapi"

def main [
    commit?: string # Optional 40-character upstream commit to pin; defaults to main
] {
    let spec_path = ($REPO_ROOT | path join "spec" "resend.yaml")
    let commit_path = ($REPO_ROOT | path join "spec" "UPSTREAM_COMMIT")

    let sha = if ($commit | is-empty) {
        let remote = (^git ls-remote $UPSTREAM refs/heads/main | lines | first)
        if ($remote | is-empty) {
            error make { msg: "Could not resolve resend-openapi main" }
        }
        $remote | split row "\t" | first
    } else {
        $commit
    }

    if not ($sha =~ '^[0-9a-f]{40}$') {
        error make { msg: $"Not a full commit SHA: ($sha)" }
    }

    let old_sha = if ($commit_path | path exists) {
        open $commit_path | str trim
    } else {
        "none"
    }

    let url = $"($RAW_BASE)/($sha)/resend.yaml"
    let spec = (http get --raw $url)
    if not ($spec | str contains "openapi:") {
        error make { msg: $"Downloaded file does not look like OpenAPI: ($url)" }
    }

    let tmp_spec = $"($spec_path).tmp"
    let tmp_commit = $"($commit_path).tmp"

    $spec | save --force $tmp_spec
    $sha | save --force $tmp_commit

    mv --force $tmp_spec $spec_path
    mv --force $tmp_commit $commit_path

    print $"Updated spec/resend.yaml"
    print $"  ($old_sha) -> ($sha)"
    print "Review `git diff -- spec/` before committing."
}
