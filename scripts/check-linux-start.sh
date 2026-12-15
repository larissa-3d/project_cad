#!/usr/bin/env bash
# Starts the Linux application on a virtual screen, as a machine with no GPU
# would run it: under Xvfb, on Mesa's software drivers. It passes when the
# application is still running after a while and printed no panic, and leaves
# a screenshot of the screen for a human to look at. Vulkan (lavapipe) is tried
# first, then OpenGL (llvmpipe).
#
# Usage: scripts/check-linux-start.sh <screenshot-directory> <command> [argument...]
set -euo pipefail

if [ -z "${DISPLAY:-}" ]; then
    exec xvfb-run -a -s "-screen 0 1280x800x24" "$0" "$@"
fi

shots=$1
shift
mkdir -p "$shots"
wait_for=12

for backend in vulkan gl; do
    log="$shots/$backend.log"
    echo "::group::WGPU_BACKEND=$backend $*"
    WGPU_BACKEND=$backend "$@" > "$log" 2>&1 &
    app=$!
    sleep "$wait_for"
    import -window root "$shots/$backend.png" || echo "no screenshot taken"

    if kill -0 "$app" 2> /dev/null; then
        kill "$app"
        wait "$app" || true
        cat "$log"
        echo "::endgroup::"
        if grep -q "panicked" "$log"; then
            echo "::error::with WGPU_BACKEND=$backend the application kept running but panicked"
            exit 1
        fi
        echo "Still running after ${wait_for} s with WGPU_BACKEND=$backend: $shots/$backend.png"
        exit 0
    fi

    status=0
    wait "$app" || status=$?
    cat "$log"
    echo "::endgroup::"
    echo "::warning::with WGPU_BACKEND=$backend the application ended within ${wait_for} s, status $status"
done

echo "::error::the application did not start, neither on Vulkan nor on OpenGL"
exit 1
