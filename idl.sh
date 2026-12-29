#!/bin/bash
# IDL of every test program that builds, as the CLI of the same tree makes it
set -u; A=$(pwd)/anchor; mkdir -p out/idl; cargo build --release --manifest-path $A/cli/Cargo.toml --bin anchor 2>&1 | tail -2
B=$(find $A/target $A/cli/target -name anchor -type f -path '*release/anchor' 2>/dev/null | head -1); $B --version
export ENV_ID_ADDRESS=EnvProgram111111111111111111111111111111111
for d in tests/idl/programs/idl tests/idl/programs/docs tests/idl/programs/generics tests/idl/programs/external tests/idl/programs/env-id tests/idl/programs/relations-derivation tests/misc/programs/misc-optional tests/misc/programs/misc tests/declare-program/programs/external; do
  n=$(echo $d | tr / _); (cd $A/$d && $B idl build -o $OLDPWD/out/idl/$n.json > $OLDPWD/out/$n.log 2>&1); echo "$n exit $?"; done
