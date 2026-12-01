#!/bin/bash
# Every command in bin/ is executable bash with a summary line read by the help.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/../lib.sh"

count=0
while IFS= read -r file; do
  [[ -f $ROOT/$file ]] || continue
  [[ -x $ROOT/$file ]] || fail "$file is not executable"
  [[ $(head -n1 "$ROOT/$file") == "#!/bin/bash" ]] || fail "$file must start with #!/bin/bash"
  head -n 20 "$ROOT/$file" | grep -qE '^# summary: .+' || fail "$file lacks '# summary: ...' in its first 20 lines"
  count=$((count + 1))
done < <(repo_files 'bin/*')
pass "commands: $count checked"
