#!/usr/bin/env bash
set -e

GIT_ROOT=$(git rev-parse --show-toplevel)
cd "$GIT_ROOT"

# Verifies the layer rules of app_core functions that a grep can see.
# Usage: .claude/skills/backend-add-core-function/scripts/check_core_function.sh

failures=0

report() {
    echo "  ✗ $1"
    failures=$((failures + 1))
}

echo "Database rows outside app_core models:"
while read -r hit; do
    [ -z "$hit" ] && continue
    report "$hit names database::models; take and return app_core::models instead"
done < <(grep -rn 'database::models' --include='*.rs' backend/app_core/src backend/api/src backend/mcp/src \
    | grep -v '^backend/app_core/src/models/' || true)

echo "Query builders outside database:"
while read -r hit; do
    [ -z "$hit" ] && continue
    report "$hit builds a query; pass a <Struct>Patch to a WriteTransaction instead"
done < <(grep -rnE 'build_patch|\.patch\(\)|database::crud' --include='*.rs' \
    backend/app_core/src backend/api/src backend/mcp/src || true)

echo "Concrete backends in app_core:"
while read -r hit; do
    [ -z "$hit" ] && continue
    report "$hit names a concrete backend; take &Arc<dyn DatabasePool> or &Arc<dyn Trait> instead"
done < <(grep -rn '::backends::' --include='*.rs' backend/app_core/src || true)

echo "Services wrapped in a lock:"
while read -r hit; do
    [ -z "$hit" ] && continue
    report "$hit wraps a service in a lock; share it as Arc<dyn Trait>, its methods take &self"
done < <(grep -rnE 'RwLock<dyn|Mutex<dyn' --include='*.rs' backend || true)

echo "Boxed app_core errors:"
while read -r hit; do
    [ -z "$hit" ] && continue
    report "$hit returns Box<AppCoreError>; return AppCoreError"
done < <(grep -rn 'Box<AppCoreError>' --include='*.rs' backend/app_core/src || true)

if [ "$failures" -ne 0 ]; then
    echo "$failures app_core layer problem(s) found."
    exit 1
fi

echo "app_core functions respect the layer rules."
