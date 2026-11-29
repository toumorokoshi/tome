#!/usr/bin/env bash
# This script runs an end-to-end test to ensure that tome
# works for the shell and operating system used.
#
# Although bash is mentioned, this is designed to work with
# multiple shells.
#
# requirements:
# - ran from the root of the tome repository
set -e # add -x to get verbose output
SHELL="$1"
export SHELL

cargo build --release
# init the tome in question
# $SHELL doesn't work in this context, albeit preferable,
# as it's not available during GitHub workf>low runs.
eval "$(./target/release/tome init e ./example "$SHELL")"

test_failures=0

# regular script example
GOT=$(e file_example)
WANT="hello"
if [ "${GOT}" != "${WANT}" ]; then
    echo "regular script failed; Got '${GOT}', want '${WANT}'"
    (( test_failures += 1 ))
fi

pushd .
# test source example
WANT="production"
unset DEV_ENVIRONMENT
e source_example
if [ "${DEV_ENVIRONMENT}" != "${WANT}" ]; then
    echo "e source_example failed to set DEV_ENVIRONMENT variable. Got '${DEV_ENVIRONMENT}', want '${WANT}'."
    (( test_failures += 1 ))
fi
popd

# regular nested script example
GOT=$(e dir_example bar)
WANT="bar"
if [ "${GOT}" != "${WANT}" ]; then
    echo "regular nested script failed; Got '${GOT}', want '${WANT}'"
    (( test_failures += 1 ))
fi

# test `TOME_SCRIPTS_ROOT`.
GOT=$(e read-from-root)
WANT="data"
if [ "${GOT}" != "${WANT}" ]; then
    echo "read-from-root failed; Got '${GOT}', want '${WANT}'"
    (( test_failures += 1 ))
fi

# ignore script with leading .'s example
if e help | grep -E '^ \.foo'; then
    echo ".script is ignored failed, found .foo; Got '$(e help)'"
    (( test_failures += 1 ))
fi

# test test-examples bootstrap script
GOT=$(./scripts/test-examples dir_example bar)
WANT="bar"
if [ "${GOT}" != "${WANT}" ]; then
    echo "test-examples failed; Got '${GOT}', want '${WANT}'"
    (( test_failures += 1 ))
fi

# test single quote handling
GOT=$(e quote 13 "I'm the developer")
WANT="You said: (13) I'm the developer"
if [ "${GOT}" != "${WANT}" ]; then
    echo "single quote test failed; Got '${GOT}', want '${WANT}'"
    (( test_failures += 1 ))
fi

# test multi-line help with bare '#' blank line
HELP_TMPDIR=$(mktemp -d)
cat > "${HELP_TMPDIR}/demo" <<'EOF'
#!/bin/sh
# SUMMARY: demo
# START HELP
# Usage: demo <arg>
#
# Options:
#   --flag   does a thing
# END HELP
echo run
EOF
chmod +x "${HELP_TMPDIR}/demo"
eval "$(./target/release/tome init e_help "${HELP_TMPDIR}" "$SHELL")"
GOT=$(e_help help demo)
WANT=$'demo: demo\nUsage: demo <arg>\n\nOptions:\n --flag does a thing'
rm -rf "${HELP_TMPDIR}"
if [ "${GOT}" != "${WANT}" ]; then
    echo "multi-line help test failed; Got '${GOT}', want '${WANT}'"
    (( test_failures += 1 ))
fi

if (( test_failures > 0 )); then
    echo "Encountered ${test_failures} test failure(s)"
    exit 1
fi
echo Pass
