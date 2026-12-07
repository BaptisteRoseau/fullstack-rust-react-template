#!/usr/bin/env bash
set -euo pipefail

docker events \
    --filter type=container \
    --filter event=create \
    --format '{{.Actor.Attributes.image}}' |
    while read -r image_reference; do
        if ! image_id=$(docker image inspect --format '{{.Id}}' "$image_reference"); then
            echo "Could not resolve $image_reference, its use is not recorded" >&2
            continue
        fi
        touch "$IMAGE_USAGE_DIRECTORY/${image_id#sha256:}"
    done
