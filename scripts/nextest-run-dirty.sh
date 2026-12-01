#!/usr/bin/env bash

./scripts/list-dirty-modules.sh | xargs cargo nextest run "$@"
