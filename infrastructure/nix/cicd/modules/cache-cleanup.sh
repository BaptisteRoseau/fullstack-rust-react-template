#!/usr/bin/env bash
set -euo pipefail

max_size_bytes=$((CACHE_MAX_SIZE_GIB * 1024 * 1024 * 1024))

echo "Removing cache files unread for more than $CACHE_MAX_AGE_DAYS days"
find "$CACHE_DIRECTORY" -type f -atime +"$CACHE_MAX_AGE_DAYS" -print -delete

total_size_bytes=$(find "$CACHE_DIRECTORY" -type f -printf '%s\n' | awk '{ total += $1 } END { print total + 0 }')
echo "Cache size: $total_size_bytes bytes, limit: $max_size_bytes bytes"

if ((total_size_bytes > max_size_bytes)); then
    find "$CACHE_DIRECTORY" -type f -printf '%A@ %s %p\0' |
        sort --zero-terminated --numeric-sort |
        while IFS=' ' read -r -d '' _ file_size_bytes file_path; do
            if ((total_size_bytes <= max_size_bytes)); then
                break
            fi
            echo "Removing $file_path"
            rm --force -- "$file_path"
            total_size_bytes=$((total_size_bytes - file_size_bytes))
        done
fi

find "$CACHE_DIRECTORY" -mindepth 2 -type d -empty -delete
