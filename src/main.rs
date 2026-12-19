// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    std::process::exit(sigmaos_list_unreleased::run(&args));
}
