#!/usr/bin/env python3
"""Minimal SSH helper for the Arch QA VM (QEMU, host-forwarded ssh on 2222).

Usage:
    python qa/v01/vmssh.py "uname -a"            # run one shell command on the guest
    python qa/v01/vmssh.py - < script.sh         # run a command read from stdin
    python qa/v01/vmssh.py --put local guest      # copy a file to the guest
    python qa/v01/vmssh.py --get guest local      # copy a file back

Connection settings come from the environment so another VM needs no code edit:
    HES_VM_HOST (127.0.0.1), HES_VM_PORT (2222), HES_VM_USER (arch), HES_VM_PASSWORD (arch)
"""
from __future__ import annotations

import argparse
import os
import sys

import paramiko

HOST = os.environ.get("HES_VM_HOST", "127.0.0.1")
PORT = int(os.environ.get("HES_VM_PORT", "2222"))
USER = os.environ.get("HES_VM_USER", "arch")
PASSWORD = os.environ.get("HES_VM_PASSWORD", "arch")


def connect() -> paramiko.SSHClient:
    client = paramiko.SSHClient()
    client.set_missing_host_key_policy(paramiko.AutoAddPolicy())
    client.connect(
        HOST,
        port=PORT,
        username=USER,
        password=PASSWORD,
        timeout=15,
        allow_agent=False,
        look_for_keys=False,
    )
    return client


def run(client: paramiko.SSHClient, command: str, timeout: int = 120) -> tuple[int, str, str]:
    """Run a shell command on the guest; returns (exit_code, stdout, stderr)."""
    stdin, stdout, stderr = client.exec_command(command, timeout=timeout)
    out = stdout.read().decode("utf-8", "replace")
    err = stderr.read().decode("utf-8", "replace")
    code = stdout.channel.recv_exit_status()
    return code, out, err


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("command", nargs="?", help="shell command to run on the guest")
    ap.add_argument("--put", nargs=2, metavar=("LOCAL", "REMOTE"))
    ap.add_argument("--get", nargs=2, metavar=("REMOTE", "LOCAL"))
    ap.add_argument("--timeout", type=int, default=120)
    args = ap.parse_args()

    client = connect()
    try:
        if args.put:
            sftp = client.open_sftp()
            sftp.put(args.put[0], args.put[1])
            sftp.close()
            print(f"put {args.put[0]} -> {args.put[1]}")
            return 0
        if args.get:
            sftp = client.open_sftp()
            sftp.get(args.get[0], args.get[1])
            sftp.close()
            print(f"get {args.get[0]} -> {args.get[1]}")
            return 0
        if not args.command:
            ap.error("give a command, or --put/--get")
        command = sys.stdin.read() if args.command == "-" else args.command
        code, out, err = run(client, command, timeout=args.timeout)
        sys.stdout.write(out)
        sys.stderr.write(err)
        return code
    finally:
        client.close()


if __name__ == "__main__":
    raise SystemExit(main())
