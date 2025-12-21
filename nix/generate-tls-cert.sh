#!/usr/bin/env bash
set -euo pipefail

if [ "$#" -lt 1 ]; then
  echo "Usage: generate-tls-cert <name> [hosts...]"
  exit 1
fi

NAME="$1"
shift

# Default hosts if none provided
HOSTS=("$@")
if [ "${#HOSTS[@]}" -eq 0 ]; then
  HOSTS=("localhost" "127.0.0.1")
fi

ROOT_DIR="$(git rev-parse --show-toplevel 2>/dev/null || pwd)";
CERT_DIR="${ROOT_DIR}/.devenv/state/certs/${NAME}"
CERT_FILE="${CERT_DIR}/${NAME}.pem"
KEY_FILE="${CERT_DIR}/${NAME}-key.pem"

mkdir -p "${CERT_DIR}"

if [ -f "${CERT_FILE}" ] && [ -f "${KEY_FILE}" ]; then
  echo "TLS cert already exists for '${NAME}', skipping"
  exit 0
fi

echo "Generating TLS cert for '${NAME}'"
echo "  Hosts: ${HOSTS[*]}"

mkcert -install

mkcert \
  -cert-file "${CERT_FILE}" \
  -key-file "${KEY_FILE}" \
  "${HOSTS[@]}"

echo "Generated:"
echo "  ${CERT_FILE}"
echo "  ${KEY_FILE}"
