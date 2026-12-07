#!/usr/bin/env bash
set -euo pipefail

retention_seconds=$((IMAGE_RETENTION_DAYS * 86400))
now=$(date +%s)

echo "Removing stopped containers"
docker container prune --force --filter "until=1h"

echo "Removing unused volumes"
docker volume prune --all --force

echo "Removing unused networks"
docker network prune --force --filter "until=1h"

echo "Removing dangling images"
docker image prune --force

echo "Removing build cache older than a day"
docker builder prune --force --filter "until=24h"

echo "Removing images unused for more than $IMAGE_RETENTION_DAYS days"
for image_id in $(docker image ls --quiet --no-trunc | sort -u); do
    usage_file="$IMAGE_USAGE_DIRECTORY/${image_id#sha256:}"

    if [[ ! -e $usage_file ]]; then
        touch "$usage_file"
        continue
    fi

    last_used=$(stat --format %Y "$usage_file")
    if ((now - last_used < retention_seconds)); then
        continue
    fi

    if ! docker image rm --force "$image_id"; then
        echo "Could not remove $image_id, keeping it" >&2
        continue
    fi
    rm --force "$usage_file"
done

echo "Forgetting images that no longer exist"
find "$IMAGE_USAGE_DIRECTORY" -type f -printf '%f\n' | while read -r image_hash; do
    if ! docker image inspect "sha256:$image_hash" >/dev/null 2>&1; then
        rm --force "$IMAGE_USAGE_DIRECTORY/$image_hash"
    fi
done

docker system df
