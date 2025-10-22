use napi::Result;

pub async fn run(args: Vec<String>) -> Result<i32> {
    let result = tokio::process::Command::new("pnpm")
        .args(args.iter().map(|s| s.as_str()))
        // .envs(envs)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::inherit())
        .stderr(std::process::Stdio::inherit())
        .status()
        .await?;
    // FIXME: should pass through the stdio to the parent process, but not here.
    println!("pnpm exit status: {:?}", result);

    let result = tokio::process::Command::new("pnpm")
        .args(args.iter().map(|s| s.as_str()))
        // .envs(envs)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::inherit())
        .stderr(std::process::Stdio::inherit())
        .output()
        .await?;
    println!("pnpm with output exit status: {:?}", result);
    Ok(result.status.code().unwrap_or(1))
}
