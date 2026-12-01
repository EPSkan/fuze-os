# The entries of package and service lists, without comments and blank lines. Sourced.
read_list() { grep -hvE '^\s*(#|$)' "$@"; }
