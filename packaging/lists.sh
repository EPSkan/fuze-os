# The entries of package and service lists, without comments and blank lines. Sourced.
read_list() { grep -hvE '^\s*(#|$)' "$@"; }
# The fingerprint of the key in an armored file: what pacman trusts and gpg signs with.
key_fingerprint() { gpg --show-keys --with-colons "$1" | awk -F: '$1 == "fpr" { print $10; exit }'; }
