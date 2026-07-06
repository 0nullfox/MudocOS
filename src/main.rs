#![no_std]
#![no_main]

use uefi::prelude::*;
use uefi::println;

#[entry]
fn main() -> Status {
    uefi::helpers::init().unwrap();

    println!("MudocOS 0.0.1");
    println!("UEFI boot successful!");

    Status::SUCCESS
}