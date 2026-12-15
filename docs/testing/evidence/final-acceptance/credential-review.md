# Repository credential review

Date: 15 December 2026  
Requirement: NFR-04 (TC-025)  
Acceptance criterion: FIN-AC-11

## Scope

I reviewed the locally available Git history after fetching remote refs
and tags. I used Gitleaks to search for committed secrets, followed by
a check for tracked files commonly associated with credentials or
runtime databases.

The scan covered all locally available refs, including development
history and fetched tags.

## History scan

I fetched the repository refs and used the Gitleaks container image to
avoid adding another tool to the project dependencies.

```bash
git fetch --all --tags

docker pull ghcr.io/gitleaks/gitleaks:latest

docker run --rm ghcr.io/gitleaks/gitleaks:latest version

docker run --rm \
    -v "$PWD:/repo:ro" \
    -e GIT_CONFIG_COUNT=1 \
    -e GIT_CONFIG_KEY_0=safe.directory \
    -e GIT_CONFIG_VALUE_0=/repo \
    ghcr.io/gitleaks/gitleaks:latest \
    git --redact=100 --no-banner --log-opts="--all" /repo
```

| Item | Observed value |
|---|---|
| Gitleaks version | v8.30.1 |
| Image digest | `sha256:c00b6bd0aeb3071cbcb79009cb16a60dd9e0a7c60e2be9ab65d25e6bc8abbb7f` |
| Commits scanned | 79 |
| Data scanned | Approximately 813,572 bytes |
| Findings | None reported |

The repository was mounted read-only and findings were configured to be
fully redacted.

## Tracked-file inspection

I checked for tracked environment files, private-key file extensions
and database files:

```bash
git ls-files | grep -Ei \
'(^|/)(\.env($|\.)|.*\.(pem|key|p12|db|sqlite|sqlite3)$)'
```

The only match was `.env.example`. This is the intended configuration
template. The demo username, password and public origin are empty in
that tracked template. Actual deployment credentials are configured
outside the repository.

The repository's `.gitignore` excludes local environment files and
runtime database files while retaining `.env.example`.

## Conclusion

FIN-AC-11 passed within the scope of the review. Gitleaks reported no
leaks in the 79 scanned commits, and the tracked-file check identified
only the expected environment template.

This result does not guarantee that every possible secret is absent:
automated detection depends on its rules and the history available to
the scanner. Untracked files, external services, deleted or unfetched
refs and secrets not recognized by the rules are not covered by this
result. No actual credentials are included in this evidence.
