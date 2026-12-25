use crate::garden::vegetables::Stem;
use std::fmt::Result;
use std::io::Result as IoResult;

// use std::{fmt::Result, io::Result as IoResult} // one line imports
// use std::io{self, Write} // importing the package, and a child of the package.
// std::collections::* // glob operator, wildcard in other languages, essentially import everyting.

pub mod garden;

fn main() {
  let asparagus = Stem::Asparagus;
  println!("Hello, world!");
  println!("Our stem vegetable of the day is {asparagus:?}");
}

fn function1 () Result {}
fn function12 () -> IoResult<()> {}