#!/bin/bash

cargo build --release
strip -s target/release/ipcalcr
cargo generate-rpm

cargo deb
