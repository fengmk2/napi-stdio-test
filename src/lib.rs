#![deny(clippy::all)]

use napi_derive::napi;
// use napi::{bindgen_prelude::*, threadsafe_function::ThreadsafeFunction};

mod run;

#[napi]
pub fn plus_100(input: u32) -> u32 {
  input + 100
}

#[napi]
pub async fn run(args: Vec<String>) -> napi::Result<i32> {
  run::run(args).await.map_err(|e| napi::Error::from_reason(e.to_string()))
}
