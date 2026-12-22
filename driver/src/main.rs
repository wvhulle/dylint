#![feature(rustc_private)]

use anyhow::Result;
use std::env;

fn main() -> Result<()> {
    env_logger::init();

    let driver_arguments: Vec<_> = env::args_os().collect();

    dylint_driver::dylint_driver(&driver_arguments)
}
