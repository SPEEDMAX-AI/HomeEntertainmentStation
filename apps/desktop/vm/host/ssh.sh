#!/bin/sh
exec ssh -o StrictHostKeyChecking=no -o UserKnownHostsFile=/dev/null -p 2222 arch@127.0.0.1 "$@"
