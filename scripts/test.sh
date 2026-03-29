#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")/.."

readonly DEFAULT_MOCK_URL="http://127.0.0.1:4010"
readonly MOCK_HEALTH_URL="${DEFAULT_MOCK_URL}/_x-steady/health"

steady_is_running() {
  curl --silent --fail --show-error "$MOCK_HEALTH_URL" >/dev/null 2>&1
}

wait_for_mock() {
  local attempts=50
  local i

  for ((i = 0; i < attempts; i++)); do
    if steady_is_running; then
      return 0
    fi
    sleep 0.2
  done

  return 1
}

cleanup_mock() {
  if [[ -n "${MOCK_PID:-}" ]] && kill -0 "$MOCK_PID" >/dev/null 2>&1; then
    kill "$MOCK_PID" >/dev/null 2>&1 || true
    wait "$MOCK_PID" 2>/dev/null || true
  fi
}

if [[ -n "${TEST_API_BASE_URL:-}" ]]; then
  echo "==> Running tests against TEST_API_BASE_URL=${TEST_API_BASE_URL}"
  cargo test --all-features "$@"
  exit $?
fi

if steady_is_running; then
  echo "==> Reusing existing mock server at ${DEFAULT_MOCK_URL}"
else
  echo "==> Starting mock server at ${DEFAULT_MOCK_URL}"
  npx @stdy/cli@0.19.3 &
  MOCK_PID=$!
  trap cleanup_mock EXIT

  if ! wait_for_mock; then
    echo "ERROR: mock server did not become healthy at ${MOCK_HEALTH_URL}" >&2
    exit 1
  fi
fi

echo "==> Running tests"
TEST_API_BASE_URL="${DEFAULT_MOCK_URL}" cargo test --all-features "$@"
