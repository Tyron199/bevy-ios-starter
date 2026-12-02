#!/usr/bin/env bash
# Sets this app's display name and bundle ID everywhere they're used.
#
#   scripts/configure.sh "My Game" com.tyron199.mygame
#
# Updates app.env, project.yml (display name + bundle ID) and codemagic.yaml
# (signing bundle ID). Safe to run again later to rename. Works on macOS and Linux.
set -euo pipefail

if [ $# -ne 2 ]; then
  echo "usage: $0 \"App Name\" com.yourname.appid" >&2
  exit 1
fi

NAME="$1"
BUNDLE="$2"

if ! [[ "$BUNDLE" =~ ^[A-Za-z][A-Za-z0-9-]*(\.[A-Za-z0-9-]+)+$ ]]; then
  echo "error: '$BUNDLE' isn't a valid bundle ID (letters, digits, hyphens, dots; e.g. com.you.game)" >&2
  exit 1
fi
if [ ${#NAME} -gt 30 ]; then
  echo "error: App Store names are limited to 30 characters" >&2
  exit 1
fi

cd "$(dirname "$0")/.."

# Escape for a double-quoted YAML / shell string.
NAME_ESCAPED=$(printf '%s' "$NAME" | sed -e 's/\\/\\\\/g' -e 's/"/\\"/g')
export NAME_ESCAPED BUNDLE

perl -pi -e 's/^(\s*PRODUCT_BUNDLE_IDENTIFIER:).*/$1 $ENV{BUNDLE}/; s/^(\s*CFBundleDisplayName:).*/$1 "$ENV{NAME_ESCAPED}"/' project.yml
perl -pi -e 's/^(\s*bundle_identifier:).*/$1 $ENV{BUNDLE}/' codemagic.yaml
perl -pi -e 's/^APP_NAME=.*/APP_NAME="$ENV{NAME_ESCAPED}"/; s/^BUNDLE_ID=.*/BUNDLE_ID="$ENV{BUNDLE}"/' app.env

echo "Configured: \"$NAME\" ($BUNDLE)"
grep -nE "PRODUCT_BUNDLE_IDENTIFIER|CFBundleDisplayName" project.yml
grep -n "bundle_identifier" codemagic.yaml
