#!/usr/bin/env bash

set -e
shopt -s globstar

dirty_modules_file=$(mktemp "${TMPDIR:-/tmp}/list-dirty-modules.XXXXXX")
trap 'rm -f -- "$dirty_modules_file"' EXIT

git status --porcelain=v1 \
    | grep '\.rs$' \
    | sed -E -e 's/^(..) (.*) -> (.*)$/\1 \2\n\1 \3/' \
    | sed -E 's/^.. //' \
    | sed -E -e 's@^src/@crate/@' -e 's@/@::@g' -e 's/\.rs$//' -e 's/::mod$//' \
    > "${dirty_modules_file}"

for file in src/**/*.rs; do
    if cat "${file}" \
        | perl -ne 'sub normalize { ($_) = @_; if (m/^\s*crate::(.*)\{([^\}]*)\}(.*)$/) { foreach my $p (split(/, */, $2)) { normalize("crate::$1$p$3") } } else { print "$_\n" } }; if (m/^\s*use\s*(crate::.*?)[\s;]*$/) { normalize($1) }' \
        | grep -q -Ff "${dirty_modules_file}";
    then
        echo "${file}" | sed -E -e 's@^src/@@' -e 's@/@::@g' -e 's/\.rs$//' -e 's/::mod$//'
    fi
done

cat "${dirty_modules_file}" | sed -E 's/^crate:://'
