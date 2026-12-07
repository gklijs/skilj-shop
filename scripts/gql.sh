#!/usr/bin/env bash
# Send a checked-in GraphQL operation to the running demo as one role.
#
# Usage: scripts/gql.sh TOKEN QUERY_FILE [ORDER_ID]
#
# Paste the exports printed at demo startup first. ORDER_ID defaults to
# order-1001 and is passed as the operation's $order variable.
set -euo pipefail

usage() {
  echo "usage: ${0##*/} TOKEN QUERY_FILE [ORDER_ID]" >&2
  echo "example: ${0##*/} \"\$SELLER_TOKEN\" queries/seller.graphql order-1001" >&2
  exit 2
}

[[ $# -eq 2 || $# -eq 3 ]] || usage
token=$1
query_file=$2
order=${3:-order-1001}

if [[ -z ${GRAPHQL_URL:-} || -z $token ]]; then
  echo "error: GRAPHQL_URL or the token is empty; paste the exports printed at demo startup" >&2
  exit 2
fi
if [[ ! -r $query_file ]]; then
  echo "error: cannot read query file: $query_file" >&2
  exit 2
fi

jq -n --rawfile query "$query_file" --arg order "$order" \
  '{query: $query, variables: {order: $order}}' |
  curl --silent --show-error "$GRAPHQL_URL" \
    -H "Authorization: Bearer $token" -H 'Content-Type: application/json' \
    --data-binary @- | jq
