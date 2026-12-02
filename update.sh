#!/bin/bash
# Regenerates src/common.rs, src/lpc54616/ and device-lpc54616.x from svd/LPC54616.xml + svd/LPC54616.yaml.
set -euxo pipefail
cd "$(dirname "$0")"

if ! command -v chiptool &> /dev/null; then
    echo "chiptool not found. Install with:"
    echo "    cargo install --git https://github.com/embassy-rs/chiptool --locked"
    exit 1
fi

if ! command -v form &> /dev/null; then
    echo "form not found. Install with:"
    echo "    cargo install form"
    exit 1
fi

mkdir -p target

# Shared common module (Reg wrapper, access traits)
chiptool gen-common --output src/common.rs

rm -rf src/lpc54616

chip=lpc54616
chiptool generate --debug-ir-output ./target/ir_$chip.yaml --svd svd/LPC54616.xml --transform svd/LPC54616.yaml --common-module crate::common
rustfmt --edition 2021 lib.rs
sed -i '/#!\[no_std\]/d' lib.rs
form -i lib.rs -o src/$chip
mv src/$chip/lib.rs src/$chip/mod.rs
rm lib.rs
mv device.x device-$chip.x

cargo fmt
cargo check
cargo check --no-default-features
cargo check --target thumbv7em-none-eabihf --all-features
